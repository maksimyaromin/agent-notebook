//! The encodings of a check: rustc's layout for a person, one line per
//! diagnostic for a log, and the formats CI systems read.

use crate::catalog::{self, Status, Text};
use crate::settings;
use anb_core::check::Change;
use anb_core::message::{Level, Message, Span};
use annotate_snippets::{AnnotationKind, Element, Group, Origin, Renderer, Snippet};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::io::{self, Write};

/// The encodings of a report, by the names Ruff gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Full,
    Concise,
    Json,
    Sarif,
    Github,
    Gitlab,
}

/// A message at the level the settings give it.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub message: Message,
    pub level: Level,
}

/// What a check found and repaired, with what the layout needs to show it.
pub struct Report<'a> {
    pub diagnostics: Vec<Diagnostic>,
    pub changes: Vec<Change>,
    pub records: usize,
    pub bindings: usize,
    /// The errors `anb check --fix` repairs.
    pub fixable: usize,
    /// Whether the repository's history was asked: without it, no commit
    /// can be named.
    pub history: bool,
    /// Whether the level and status words are coloured.
    pub styled: bool,
    /// The text of a file a diagnostic points into, when it can be read.
    pub source: &'a dyn Fn(&str) -> Option<String>,
}

impl Report<'_> {
    #[must_use]
    pub fn errors(&self) -> usize {
        self.count(Level::Error)
    }

    fn count(&self, level: Level) -> usize {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.level == level)
            .count()
    }

    fn summary(&self) -> Status {
        catalog::summary(
            self.records,
            self.bindings,
            self.errors(),
            self.count(Level::Warning),
            self.fixable,
        )
    }

    /// The words of a diagnostic, with the note that stands for a commit
    /// that history could have named.
    fn text(&self, message: &Message) -> Text {
        let mut text = catalog::text(message);
        if !self.history && names_no_commit(message) {
            text.notes.push(catalog::NO_HISTORY.to_owned());
        }
        text
    }
}

/// Writes `report` to `out` in `format`.
///
/// # Errors
/// The first error of writing to `out`.
pub fn write(report: &Report, format: Format, out: &mut impl Write) -> io::Result<()> {
    match format {
        Format::Full => full(report, out),
        Format::Concise => concise(report, out),
        Format::Json => {
            for diagnostic in &report.diagnostics {
                writeln!(out, "{}", typed(diagnostic))?;
            }
            Ok(())
        }
        Format::Sarif => writeln!(out, "{:#}", sarif(report)),
        Format::Github => github(report, out),
        Format::Gitlab => writeln!(out, "{:#}", gitlab(report)),
    }
}

/// Writes one refusal: a diagnostic that ends the command before a report.
///
/// # Errors
/// The first error of writing to `out`.
pub fn refusal(message: &Message, styled: bool, out: &mut impl Write) -> io::Result<()> {
    let report = Report {
        diagnostics: Vec::new(),
        changes: Vec::new(),
        records: 0,
        bindings: 0,
        fixable: 0,
        history: true,
        styled,
        source: &|_| None,
    };
    let diagnostic = Diagnostic {
        message: message.clone(),
        level: Level::Error,
    };
    writeln!(out, "{}", drawn(&report, &diagnostic))
}

fn full(report: &Report, out: &mut impl Write) -> io::Result<()> {
    changes(report, out)?;
    for diagnostic in &report.diagnostics {
        writeln!(out, "{}\n", drawn(report, diagnostic))?;
    }
    status(&report.summary(), report.styled, out)
}

fn concise(report: &Report, out: &mut impl Write) -> io::Result<()> {
    changes(report, out)?;
    for diagnostic in &report.diagnostics {
        let text = report.text(&diagnostic.message);
        let line = text.concise.as_ref().unwrap_or(&text.headline);
        let headline = format!(
            "{}[{}] {line}",
            level_word(diagnostic.level),
            code(&diagnostic.message)
        );
        match place(&diagnostic.message).location() {
            Some(location) => writeln!(out, "{location}: {headline}")?,
            None => writeln!(out, "{headline}")?,
        }
    }
    status(&report.summary(), report.styled, out)
}

fn changes(report: &Report, out: &mut impl Write) -> io::Result<()> {
    for change in &report.changes {
        status(&catalog::fixed(change), report.styled, out)?;
    }
    Ok(())
}

/// A reply line: the word right-aligned in the twelve columns cargo gives
/// its status, then the facts indented past it.
fn status(status: &Status, styled: bool, out: &mut impl Write) -> io::Result<()> {
    let word = format!("{:>12}", status.word);
    if styled {
        writeln!(out, "\x1b[1;32m{word}\x1b[0m {}", status.subject)?;
    } else {
        writeln!(out, "{word} {}", status.subject)?;
    }
    for fact in &status.facts {
        writeln!(out, "{:13}{fact}", "")?;
    }
    Ok(())
}

/// A diagnostic in rustc's layout, drawn by the crate cargo draws its own
/// with.
fn drawn(report: &Report, diagnostic: &Diagnostic) -> String {
    let message = &diagnostic.message;
    let text = report.text(message);
    let place = place(message);
    let code = code(message);
    let title = annotation_level(diagnostic.level)
        .primary_title(text.headline.as_str())
        .id(code.as_str());
    let sources: Vec<(Span, Option<String>)> = place
        .spans()
        .map(|span| (span.clone(), (report.source)(&span.file)))
        .collect();
    let mut elements: Vec<Element> = Vec::new();
    for (index, (span, source)) in sources.iter().enumerate() {
        let label = if index == 0 { &text.label } else { &text.also };
        let kind = if index == 0 {
            AnnotationKind::Primary
        } else {
            AnnotationKind::Context
        };
        elements.push(match source {
            Some(source) => excerpt(
                source,
                span,
                kind,
                label.as_deref(),
                shows_line_above(message),
            ),
            None => Origin::path(span.file.as_str())
                .line(span.line)
                .char_column(span.column.saturating_sub(1))
                .into(),
        });
    }
    if sources.is_empty()
        && let Some(file) = &place.file
    {
        let mut origin = Origin::path(file.as_str());
        if let Some(line) = place.line {
            origin = origin.line(line);
        }
        elements.push(origin.into());
    }
    for note in &text.notes {
        elements.push(annotate_snippets::Level::NOTE.message(note.as_str()).into());
    }
    for help in &text.helps {
        elements.push(annotate_snippets::Level::HELP.message(help.as_str()).into());
    }
    let renderer = if report.styled {
        Renderer::styled()
    } else {
        Renderer::plain()
    };
    renderer.render(&[Group::with_title(title).elements(elements)])
}

/// The lines of `source` that show `span`, underlined.
fn excerpt<'a>(
    source: &'a str,
    span: &'a Span,
    kind: AnnotationKind,
    label: Option<&'a str>,
    line_above: bool,
) -> Element<'a> {
    let start = line_start(source, span.line);
    let line = &source[start..];
    let column = char_offset(line, span.column.saturating_sub(1));
    let length = char_offset(&line[column..], span.length);
    let range = start + column..start + column + length;
    let mut snippet = Snippet::source(source)
        .path(span.file.as_str())
        .annotation(kind.span(range).label(label));
    if line_above && span.line > 1 {
        let above = line_start(source, span.line - 1);
        snippet = snippet.annotation(AnnotationKind::Visible.span(above..start.saturating_sub(1)));
    }
    snippet.into()
}

/// The byte offset where line `number` (from 1) of `source` begins.
fn line_start(source: &str, number: usize) -> usize {
    source
        .match_indices('\n')
        .nth(number.saturating_sub(2))
        .map_or(0, |(offset, _)| if number > 1 { offset + 1 } else { 0 })
}

/// The byte offset of character `characters` of `text`.
fn char_offset(text: &str, characters: usize) -> usize {
    text.char_indices()
        .nth(characters)
        .map_or(text.len(), |(offset, _)| offset)
}

/// Whether the excerpt shows the line above the underlined one: the `path`
/// of a binding whose checksum is underlined.
fn shows_line_above(message: &Message) -> bool {
    matches!(message, Message::Modified { .. })
}

/// Whether `message` has a place for a commit that it leaves empty.
fn names_no_commit(message: &Message) -> bool {
    match message {
        Message::Modified { changes, .. } => changes.is_none(),
        Message::Deleted {
            pattern,
            removed_in,
            ..
        } => !pattern && removed_in.is_none(),
        _ => false,
    }
}

/// Where a message points: a span of a record's line and the further spans
/// it shows, or a file, with a line when it knows one.
struct Place {
    spans: Vec<Span>,
    file: Option<String>,
    line: Option<usize>,
}

impl Place {
    fn spans(&self) -> impl Iterator<Item = &Span> {
        self.spans.iter()
    }

    /// `file:line:column`, `file:line` or `file`.
    fn location(&self) -> Option<String> {
        if let Some(span) = self.spans.first() {
            return Some(format!("{}:{}:{}", span.file, span.line, span.column));
        }
        let file = self.file.as_ref()?;
        Some(match self.line {
            Some(line) => format!("{file}:{line}"),
            None => file.clone(),
        })
    }

    fn file(&self) -> Option<&str> {
        self.spans
            .first()
            .map(|span| span.file.as_str())
            .or(self.file.as_deref())
    }

    fn line(&self) -> Option<usize> {
        self.spans.first().map(|span| span.line).or(self.line)
    }
}

fn place(message: &Message) -> Place {
    let at = |span: &Span| Place {
        spans: vec![span.clone()],
        file: None,
        line: None,
    };
    let file = |file: &str| Place {
        spans: Vec::new(),
        file: Some(file.to_owned()),
        line: None,
    };
    match message {
        Message::BadFrontmatter { at: span, .. }
        | Message::BadValue { at: span, .. }
        | Message::UnknownField { at: span, .. }
        | Message::MisplacedField { at: span, .. }
        | Message::MissingRecord { at: span, .. }
        | Message::MissingMention { at: span, .. }
        | Message::MissingLink { at: span, .. }
        | Message::Cycle { at: span, .. }
        | Message::BadBinding { at: span, .. }
        | Message::RuleWithLines { at: span, .. }
        | Message::NoChecksum { at: span, .. }
        | Message::Moved { at: span, .. }
        | Message::Modified { at: span, .. }
        | Message::Deleted { at: span, .. }
        | Message::SharedBranch { at: span, .. } => at(span),
        Message::SupersededTwice { at: span, also, .. } => Place {
            spans: std::iter::once(span).chain(also).cloned().collect(),
            file: None,
            line: None,
        },
        Message::NoFrontmatter { file: path, .. }
        | Message::BadName { file: path }
        | Message::LocalReference { file: path, .. }
        | Message::MissingField { file: path, .. }
        | Message::Superseded { file: path, .. }
        | Message::Unreadable { path, .. }
        | Message::Unwritable { path, .. } => file(path),
        Message::DuplicateName { files, .. } => Place {
            spans: Vec::new(),
            file: files.first().cloned(),
            line: None,
        },
        Message::RulesOverLimit { directory, .. } => file(directory),
        Message::BadConfig {
            file: settings_file,
            problem,
        } => Place {
            spans: Vec::new(),
            file: Some(settings::path(settings_file)),
            line: match **problem {
                anb_core::config::ConfigProblem::Malformed { line } => Some(line),
                _ => None,
            },
        },
        Message::NewerFormat { .. } | Message::OlderFormat | Message::NoNotebook { .. } => Place {
            spans: Vec::new(),
            file: None,
            line: None,
        },
    }
}

/// The message as a program reads it, at the level the settings give it.
fn typed(diagnostic: &Diagnostic) -> Value {
    let mut value = serde_json::to_value(&diagnostic.message).unwrap_or_default();
    value["level"] = json!(diagnostic.level);
    value
}

/// The code a message serializes with.
fn code(message: &Message) -> String {
    serde_json::to_value(message)
        .ok()
        .and_then(|value| value["code"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn level_word(level: Level) -> &'static str {
    match level {
        Level::Error => "error",
        Level::Warning => "warning",
    }
}

fn annotation_level(level: Level) -> annotate_snippets::Level<'static> {
    match level {
        Level::Error => annotate_snippets::Level::ERROR,
        Level::Warning => annotate_snippets::Level::WARNING,
    }
}

/// SARIF 2.1.0, which GitHub code scanning reads.
fn sarif(report: &Report) -> Value {
    let mut rules: Vec<String> = report
        .diagnostics
        .iter()
        .map(|diagnostic| code(&diagnostic.message))
        .collect();
    rules.sort();
    rules.dedup();
    let results: Vec<Value> = report
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let place = place(&diagnostic.message);
            let locations: Vec<Value> = place
                .file()
                .map(|file| {
                    let mut physical = json!({"artifactLocation": {"uri": file}});
                    if let Some(span) = place.spans.first() {
                        physical["region"] = json!({
                            "startLine": span.line,
                            "startColumn": span.column,
                            "endColumn": span.column + span.length,
                        });
                    } else if let Some(line) = place.line {
                        physical["region"] = json!({"startLine": line});
                    }
                    json!({"physicalLocation": physical})
                })
                .into_iter()
                .collect();
            json!({
                "ruleId": code(&diagnostic.message),
                "level": level_word(diagnostic.level),
                "message": {"text": report.text(&diagnostic.message).headline},
                "locations": locations,
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {
                "name": "anb",
                "version": env!("CARGO_PKG_VERSION"),
                "rules": rules.iter().map(|id| json!({"id": id})).collect::<Vec<_>>(),
            }},
            "results": results,
        }],
    })
}

/// GitHub's workflow commands, which annotate the lines of a pull request.
fn github(report: &Report, out: &mut impl Write) -> io::Result<()> {
    for diagnostic in &report.diagnostics {
        let place = place(&diagnostic.message);
        let code = code(&diagnostic.message);
        let mut properties = Vec::new();
        if let Some(file) = place.file() {
            properties.push(format!("file={}", property(file)));
        }
        if let Some(span) = place.spans.first() {
            properties.push(format!("line={}", span.line));
            properties.push(format!("col={}", span.column));
            properties.push(format!("endColumn={}", span.column + span.length));
        } else if let Some(line) = place.line {
            properties.push(format!("line={line}"));
        }
        properties.push(format!("title={}", property(&format!("anb {code}"))));
        let text = report.text(&diagnostic.message);
        writeln!(
            out,
            "::{} {}::{}",
            level_word(diagnostic.level),
            properties.join(","),
            data(text.concise.as_ref().unwrap_or(&text.headline))
        )?;
    }
    Ok(())
}

/// The value of a workflow command's property, escaped as the runner reads it.
fn property(text: &str) -> String {
    data(text).replace(':', "%3A").replace(',', "%2C")
}

/// The message of a workflow command, escaped as the runner reads it.
fn data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn hexadecimal(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// A GitLab Code Quality report, which annotates a merge request.
fn gitlab(report: &Report) -> Value {
    let issues: Vec<Value> = report
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let place = place(&diagnostic.message);
            let code = code(&diagnostic.message);
            let description = report.text(&diagnostic.message).headline;
            let path = place
                .file()
                .unwrap_or(crate::fs_storage::NOTEBOOK_DIR)
                .to_owned();
            let line = place.line().unwrap_or(1);
            let fingerprint = Sha256::digest(format!("{code}\0{path}\0{line}\0{description}"));
            json!({
                "description": description,
                "check_name": code,
                "fingerprint": hexadecimal(&fingerprint),
                "severity": match diagnostic.level {
                    Level::Error => "major",
                    Level::Warning => "minor",
                },
                "location": {"path": path, "lines": {"begin": line}},
            })
        })
        .collect();
    Value::Array(issues)
}
