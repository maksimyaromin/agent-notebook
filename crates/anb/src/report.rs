//! The encodings of a check: rustc's layout for a person, one line per
//! diagnostic for a log, and the formats CI systems read.

use crate::catalog::{self, Status, Text};
use crate::settings;
use anb_core::binding::Item;
use anb_core::check::Change;
use anb_core::message::{Level, Location, Message, Span};
use anb_core::notebook::{self, RecordFile, Reference};
use anb_core::record::{Name, Type};
use anb_core::write::Reply;
use annotate_snippets::{AnnotationKind, Element, Group, Origin, Renderer, Snippet};
use serde::Serialize;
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

/// What the repository's history answered a check, which decides the note
/// that stands where a diagnostic names no commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryAnswer {
    Answered,
    /// No history to ask: no git, or a shallow clone.
    Absent,
    /// History was asked and a question failed.
    Failed,
}

/// What a check found and repaired, with what the layout needs to show it.
pub struct Report<'a> {
    pub diagnostics: Vec<Diagnostic>,
    pub changes: Vec<Change>,
    pub records: usize,
    pub bindings: usize,
    /// The errors `anb check --fix` repairs.
    pub fixable: usize,
    pub history: HistoryAnswer,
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
        let note = match self.history {
            HistoryAnswer::Answered => None,
            HistoryAnswer::Absent => Some(catalog::NO_HISTORY),
            HistoryAnswer::Failed => Some(catalog::HISTORY_FAILED),
        };
        if let Some(note) = note.filter(|_| names_no_commit(message)) {
            text.notes.push(note.to_owned());
        }
        text
    }
}

/// The summary of a check as `--json` prints it.
#[derive(Serialize)]
struct Summary {
    code: &'static str,
    records: usize,
    bindings: usize,
    errors: usize,
    warnings: usize,
    fixable: usize,
}

impl Summary {
    fn of(report: &Report) -> Self {
        Summary {
            code: "summary",
            records: report.records,
            bindings: report.bindings,
            errors: report.errors(),
            warnings: report.count(Level::Warning),
            fixable: report.fixable,
        }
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
            writeln!(out, "{}", json!(Summary::of(report)))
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
    writeln!(
        out,
        "{}",
        drawn_outside_report(message, Level::Error, styled)
    )
}

/// Writes one diagnostic at the level the message has by default, with no
/// excerpt of the file it points into.
///
/// # Errors
/// The first error of writing to `out`.
pub fn diagnostic(message: &Message, styled: bool, out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "{}",
        drawn_outside_report(message, message.level(), styled)
    )
}

/// `message` drawn at `level` outside a report.
fn drawn_outside_report(message: &Message, level: Level, styled: bool) -> String {
    let report = Report {
        diagnostics: Vec::new(),
        changes: Vec::new(),
        records: 0,
        bindings: 0,
        fixable: 0,
        history: HistoryAnswer::Answered,
        styled,
        source: &|_| None,
    };
    let diagnostic = Diagnostic {
        message: message.clone(),
        level,
    };
    drawn(&report, &diagnostic)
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

/// Writes what a command wrote: status lines, or with `json` one object
/// per reply.
///
/// # Errors
/// The first error of writing to `out`.
pub fn replies(
    replies: &[Reply],
    json: bool,
    styled: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    for reply in replies {
        if json {
            writeln!(out, "{}", serde_json::to_value(reply).unwrap_or_default())?;
            continue;
        }
        for line in catalog::reply(reply) {
            status(&line, styled, out)?;
        }
        if let Some(warning) = catalog::reply_warning(reply) {
            let word = level_word(Level::Warning);
            if styled {
                writeln!(out, "\x1b[1;33m{word}\x1b[0m: {warning}")?;
            } else {
                writeln!(out, "{word}: {warning}")?;
            }
        }
    }
    Ok(())
}

/// Writes one status line: a reply line, or the line of a wait.
///
/// # Errors
/// The first error of writing to `out`.
pub fn status_line(line: &Status, styled: bool, out: &mut impl Write) -> io::Result<()> {
    status(line, styled, out)
}

/// What `anb show` prints of a record: what its file cannot say about
/// itself, and the file.
#[derive(Debug, Clone, Serialize)]
pub struct View {
    pub name: Name,
    #[serde(rename = "type")]
    pub record_type: Type,
    pub place: notebook::Place,
    pub file: String,
    pub bindings: Vec<BindingStatus>,
    pub links_to: Vec<Link>,
    pub superseded_by: Vec<Referral>,
    pub named_by: Vec<Referral>,
    /// On a task: the records whose `task` names it.
    pub records: Vec<Referral>,
    /// On a task: its working files.
    pub files: Vec<WorkingFile>,
    pub text: String,
}

/// A binding with the code of its diagnostic, or `unchanged`, and the
/// places a moved or renamed binding is found at.
#[derive(Debug, Clone, Serialize)]
pub struct BindingStatus {
    pub path: String,
    pub status: String,
    pub to: Vec<String>,
}

impl BindingStatus {
    /// The status of the item `path` under its diagnostic.
    #[must_use]
    pub fn of(path: String, diagnostic: Option<&Message>) -> Self {
        let Some(message) = diagnostic else {
            return BindingStatus {
                path,
                status: "unchanged".to_owned(),
                to: Vec::new(),
            };
        };
        let to = match message {
            Message::Moved {
                places, renamed, ..
            } => match renamed {
                Some(renamed) => vec![renamed.to.clone()],
                None => places.iter().map(Location::path_with_lines).collect(),
            },
            Message::Modified {
                renamed: Some(renamed),
                ..
            } => vec![renamed.to.clone()],
            _ => Vec::new(),
        };
        BindingStatus {
            path,
            status: code(message),
            to,
        }
    }
}

/// A name a record refers to, and where the record of that name is filed;
/// `None` when no record has it.
#[derive(Debug, Clone, Serialize)]
pub struct Link {
    pub record: Name,
    pub place: Option<notebook::Place>,
}

/// A record that refers to the shown one, and how.
#[derive(Debug, Clone, Serialize)]
pub struct Referral {
    pub record: Name,
    pub place: notebook::Place,
    pub reference: Reference,
}

/// A file in a task's directory of working files, and its size in bytes.
#[derive(Debug, Clone, Serialize)]
pub struct WorkingFile {
    pub path: String,
    pub size: usize,
}

/// Writes the text of one moment of a session, or with `json` its facts
/// as one object.
///
/// # Errors
/// The first error of writing to `out`.
pub fn context(
    text: &[String],
    facts: &impl Serialize,
    json: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    if json {
        return writeln!(out, "{}", serde_json::to_value(facts).unwrap_or_default());
    }
    for line in text {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// Writes `view`: its name, its lines, a blank line and the file; with
/// `json`, one object.
///
/// # Errors
/// The first error of writing to `out`.
pub fn show(view: &View, json: bool, out: &mut impl Write) -> io::Result<()> {
    if json {
        return writeln!(out, "{}", serde_json::to_value(view).unwrap_or_default());
    }
    writeln!(out, "{}", view.name)?;
    for line in catalog::shown(view) {
        writeln!(out, "  {line}")?;
    }
    writeln!(out)?;
    write!(out, "{}", view.text)
}

/// Writes the records `anb list` selected, at most `limit`, and the count
/// line; with `json`, one object per record and no count.
///
/// # Errors
/// The first error of writing to `out`.
pub fn list(
    records: &[&RecordFile],
    limit: Option<usize>,
    record_type: Option<Type>,
    json: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    let printed = limit.map_or(records.len(), |limit| limit.min(records.len()));
    for file in &records[..printed] {
        if json {
            writeln!(out, "{}", record_json(file))?;
        } else {
            let record = &file.record;
            writeln!(
                out,
                "{}",
                catalog::listed_record(record.name(), record.title(), file.place)
            )?;
        }
    }
    if json {
        return Ok(());
    }
    writeln!(
        out,
        "{}",
        catalog::listed_count(printed, records.len() - printed, record_type)
    )
}

/// A record's typed fields as a program reads them.
fn record_json(file: &RecordFile) -> Value {
    let record = &file.record;
    let fields: serde_json::Map<String, Value> = record
        .declared_fields()
        .into_iter()
        .map(|(key, value)| (key.to_owned(), json!(value)))
        .collect();
    json!({
        "name": record.name(),
        "type": file.record_type,
        "place": file.place,
        "file": file.path,
        "title": record.title(),
        "author": record.author(),
        "agent": record.agent(),
        "created": record.created(),
        "tags": record.tags(),
        "task": record.task(),
        "supersedes": record.supersedes(),
        "assignee": record.assignee(),
        "branch": record.branch(),
        "paths": record.paths().iter().map(|(item, _)| item_text(item)).collect::<Vec<_>>(),
        "links": record.links().iter().map(|(link, _)| *link).collect::<Vec<_>>(),
        "fields": fields,
    })
}

/// What an item of `paths` names: the string, or the `path` of a mapping.
#[must_use]
pub fn item_text(item: &Item) -> String {
    match item {
        Item::String(text) => text.clone(),
        Item::Mapping(entries) => entries
            .iter()
            .find(|(key, _)| key == "path")
            .map(|(_, path)| path.clone())
            .unwrap_or_default(),
    }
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
        if let Some(source) = source {
            elements.push(excerpt(
                source,
                span,
                kind,
                label.as_deref(),
                shows_line_above(message),
            ));
        } else {
            elements.push(
                Origin::path(span.file.as_str())
                    .line(span.line)
                    .char_column(span.column)
                    .into(),
            );
            if let Some(label) = label {
                elements.push(
                    annotate_snippets::Level::NOTE
                        .message(label.as_str())
                        .into(),
                );
            }
        }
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

#[allow(clippy::too_many_lines)]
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
        | Message::SharedBranch { at: span, .. }
        | Message::LocalReference { at: span, .. } => at(span),
        Message::SupersededTwice { at: span, also, .. } => Place {
            spans: std::iter::once(span).chain(also).cloned().collect(),
            file: None,
            line: None,
        },
        Message::NoFrontmatter { file: path, .. }
        | Message::BadName { file: path }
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
        Message::UnsupportedUpdate {
            lockfile: Some(lockfile),
            ..
        } => file(lockfile),
        Message::VersionTooOld {
            file: settings_file,
            line,
            ..
        }
        | Message::CheckedByOlderVersion {
            file: settings_file,
            line,
            ..
        } => Place {
            spans: Vec::new(),
            file: Some(settings_file.clone()),
            line: Some(*line),
        },
        Message::BadConfig {
            file: settings_file,
            directory,
            problem,
        } => Place {
            spans: Vec::new(),
            file: Some(settings::path(settings_file, directory)),
            line: match **problem {
                anb_core::config::ConfigProblem::Malformed { line } => Some(line),
                _ => None,
            },
        },
        Message::NewerFormat { .. }
        | Message::ReadByOlderVersion { .. }
        | Message::OlderFormat
        | Message::GlobalOlderFormat
        | Message::CurrentFormat { .. }
        | Message::UncommittedChanges { .. }
        | Message::NoRepository { .. }
        | Message::GitFailedForMigration { .. }
        | Message::GitFailed { .. }
        | Message::GitFailedReading { .. }
        | Message::NoRepositoryForHook { .. }
        | Message::UnfinishedMigration { .. }
        | Message::CopyExists { .. }
        | Message::NoNotebook { .. }
        | Message::NoNotebookAt { .. }
        | Message::NotJson { .. }
        | Message::NotManaged { .. }
        | Message::SkillDiffers { .. }
        | Message::SkillNotManaged { .. }
        | Message::NoClaudeCode
        | Message::NotClaudeConfigDir { .. }
        | Message::NoLinks
        | Message::NoConsent
        | Message::UnknownInstall { .. }
        | Message::UnsupportedUpdate { lockfile: None, .. }
        | Message::UpdateFailed { .. }
        | Message::Shadowed { .. }
        | Message::SetupDiffers { .. }
        | Message::BadHooks { .. }
        | Message::UnclosedBlock { .. }
        | Message::NoAuthor
        | Message::NoRecord { .. }
        | Message::NameTaken { .. }
        | Message::Archived { .. }
        | Message::NotATask { .. }
        | Message::NoPaths
        | Message::UndeclaredField { .. }
        | Message::NoPath { .. }
        | Message::NoMatch { .. }
        | Message::Outside { .. }
        | Message::BadRange { .. }
        | Message::BlankRange { .. }
        | Message::AmbiguousLines { .. }
        | Message::NotText { .. }
        | Message::LinesOnRule { .. }
        | Message::AmbiguousBinding { .. }
        | Message::NoBinding { .. }
        | Message::NotABinding { .. }
        | Message::NotArchived { .. }
        | Message::BadTag { .. }
        | Message::NoOutcome
        | Message::NoTask
        | Message::TasksOnBranch { .. }
        | Message::AmbiguousTask { .. }
        | Message::ClosedTask { .. }
        | Message::NoSlug { .. }
        | Message::CommittedReferrers { .. }
        | Message::LocalTargets { .. }
        | Message::LocalPath { .. }
        | Message::BoundToPaths { .. }
        | Message::TargetsLeftBehind { .. }
        | Message::ReferrersLeftBehind { .. }
        | Message::NameInDestination { .. } => Place {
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

/// GitHub's workflow commands, which annotate the lines of a pull request,
/// in a group that folds them in the job log, then the full report, which
/// shows the diagnostics past the annotations a step may create.
fn github(report: &Report, out: &mut impl Write) -> io::Result<()> {
    if !report.diagnostics.is_empty() {
        writeln!(
            out,
            "::group::{}",
            data(&catalog::annotations(report.diagnostics.len()))
        )?;
        annotations(report, out)?;
        writeln!(out, "::endgroup::")?;
    }
    full(report, out)
}

/// One workflow command per diagnostic, its message the lines of the
/// diagnostic's text.
fn annotations(report: &Report, out: &mut impl Write) -> io::Result<()> {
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
        let first = text.concise.as_ref().unwrap_or(&text.headline);
        writeln!(
            out,
            "::{} {}::{}",
            level_word(diagnostic.level),
            properties.join(","),
            data(&lines(first, &text))
        )?;
    }
    Ok(())
}

/// `first`, then each note and each help of `text`, one per line.
fn lines(first: &str, text: &Text) -> String {
    std::iter::once(first)
        .chain(text.notes.iter().map(String::as_str))
        .chain(text.helps.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("\n")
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
            let text = report.text(&diagnostic.message);
            let path = place
                .file()
                .unwrap_or(crate::fs_storage::NOTEBOOK_DIR)
                .to_owned();
            let line = place.line().unwrap_or(1);
            // The notes name the commits that changed a bound file, so a
            // fingerprint that held them would change with every such commit,
            // and GitLab would show the finding as resolved and new again.
            let headline = &text.headline;
            let fingerprint = Sha256::digest(format!("{code}\0{path}\0{line}\0{headline}"));
            json!({
                "description": lines(headline, &text),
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
