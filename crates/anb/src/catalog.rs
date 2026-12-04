//! Every sentence the format 2 command line prints.
//!
//! The Core returns typed values and never words them. This module is the
//! one place that does: [`text`] matches every [`Message`] once, so a
//! message cannot exist without its sentence. [`report`](crate::report)
//! lays the words out.

use crate::settings;
use anb_core::binding::BadBinding;
use anb_core::check::{Change, Repair};
use anb_core::config::{self, ConfigProblem, SettingsFile, Value};
use anb_core::history::Commit;
use anb_core::message::{Changes, Form, Location, Message, Renamed};
use anb_core::notebook::Reference;
use anb_core::record::{BUILT_IN_FIELDS, Name, Type};

pub const ABOUT: &str =
    "agent-notebook: a project's working memory as typed records in plain files";
pub const CHECK_ABOUT: &str = "Check every record and binding of the notebook against the code";
pub const FIX_HELP: &str = "Apply every repair that needs no judgment, then report what is left";
pub const OUTPUT_FORMAT_HELP: &str = "The encoding of the report";
pub const OUTPUT_FILE_HELP: &str =
    "Write the report to this file, and the concise report to standard output";

/// Where a report goes when no file is named.
pub const STANDARD_OUTPUT: &str = "standard output";

/// The note that stands where a commit would be named, when the repository
/// has no history to ask: no git, or a shallow clone.
pub const NO_HISTORY: &str = "history is not available here, so the commit is not named";

/// The words of one diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Text {
    /// What is wrong, in one lowercase clause.
    pub headline: String,
    /// What is true of exactly the underlined part.
    pub label: Option<String>,
    /// What is true of the further places a diagnostic underlines.
    pub also: Option<String>,
    pub notes: Vec<String>,
    pub helps: Vec<String>,
    /// The headline of the concise form, where the label belongs in it.
    pub concise: Option<String>,
}

impl Text {
    fn new(headline: impl Into<String>) -> Self {
        Text {
            headline: headline.into(),
            ..Text::default()
        }
    }

    fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    fn help(mut self, help: impl Into<String>) -> Self {
        self.helps.push(help.into());
        self
    }

    fn concise(mut self, headline: impl Into<String>) -> Self {
        self.concise = Some(headline.into());
        self
    }
}

/// A reply line: a word in the status column, what it applies to, and the
/// facts under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub word: &'static str,
    pub subject: String,
    pub facts: Vec<String>,
}

/// The words of `message`.
#[must_use]
pub fn text(message: &Message) -> Text {
    match message {
        Message::BadConfig { file, problem } => bad_config(file, problem),
        Message::NewerFormat { format } => Text::new(format!(
            "this notebook is format {format}; this anb writes format {}",
            config::FORMAT
        ))
        .help("install a newer anb"),
        Message::OlderFormat => Text::new("this notebook is format 1")
            .help("`anb migrate --dry-run` shows what migration changes"),
        Message::NoNotebook { directory } => Text::new("no notebook here")
            .note(format!(
                "looked for .agent-notebook in {directory} and above"
            ))
            .help("`anb setup` creates one"),
        Message::Unreadable { path, detail } => Text::new(format!("{path} cannot be read"))
            .note(detail.clone())
            .help("make the file readable, then run the command again"),
        Message::Unwritable { path, detail } => Text::new(format!("{path} cannot be written"))
            .note(detail.clone())
            .help("name a file in a directory that exists and can be written"),
        Message::NoFrontmatter { file, .. } => no_frontmatter(file),
        Message::BadFrontmatter { form, .. } => bad_frontmatter(*form),
        Message::BadName { file } => bad_name(file),
        Message::DuplicateName { name, files } => duplicate_name(name, files),
        Message::MissingField { field, .. } => Text::new(format!("the record has no {field}"))
            .help("add the field; `anb add` writes it"),
        Message::BadValue {
            field,
            value,
            form,
            values,
            ..
        } => bad_value(field, value, *form, values),
        Message::UnknownField { field, near, .. } => unknown_field(field, near.as_deref()),
        Message::MisplacedField {
            field,
            record_type,
            declared_on,
            ..
        } => misplaced_field(field, *record_type, declared_on.as_deref()),
        Message::MissingRecord { target, .. } => Text::new(format!("no record is named {target}"))
            .help("correct the name, or remove the reference"),
        Message::MissingMention { target, .. } => missing_mention(target),
        Message::MissingLink { .. } => {
            Text::new("the linked path does not exist").help("correct the path, or remove the link")
        }
        Message::LocalReference { target, .. } => local_reference(target),
        Message::Cycle {
            reference, names, ..
        } => cycle(*reference, names),
        Message::Superseded { by, .. } => superseded(by),
        Message::SupersededTwice { target, also, .. } => superseded_twice(target, also.len() + 1),
        Message::BadBinding { problem, .. } => bad_binding(problem),
        Message::RuleWithLines { .. } => Text::new("a rule is bound to lines")
            .label("a rule's paths are patterns")
            .help("bind the rule to the file, or write the statement as a decision"),
        Message::NoChecksum { .. } => Text::new("the binding has no checksum")
            .label("lines without a checksum")
            .help("`anb check --fix` computes it and writes `path` and `checksum`"),
        Message::Moved {
            record,
            record_type,
            from,
            places,
            more,
            renamed,
            ..
        } => moved(record, *record_type, from, places, *more, renamed.as_ref()),
        Message::Modified {
            record,
            record_type,
            path,
            renamed,
            changes,
            ..
        } => modified(
            record,
            *record_type,
            path,
            renamed.as_ref(),
            changes.as_ref(),
        ),
        Message::Deleted {
            record_type,
            pattern,
            removed_in,
            ..
        } => deleted(*record_type, *pattern, removed_in.as_ref()),
        Message::RulesOverLimit {
            size, limit, rules, ..
        } => rules_over_limit(*size, *limit, *rules),
        Message::SharedBranch {
            record,
            other,
            branch,
            ..
        } => shared_branch(record, other, branch),
    }
}

/// The summary of a check: its counts, and how many errors `--fix` repairs.
#[must_use]
pub fn summary(
    records: usize,
    bindings: usize,
    errors: usize,
    warnings: usize,
    fixable: usize,
) -> Status {
    let found = if errors == 0 && warnings == 0 {
        "no errors".to_owned()
    } else {
        format!(
            "{}, {}",
            count(errors, "error", "errors"),
            count(warnings, "warning", "warnings")
        )
    };
    let mut facts = Vec::new();
    if fixable > 0 {
        facts.push(format!(
            "{} can be fixed with `anb check --fix`",
            count(fixable, "error", "errors")
        ));
    }
    Status {
        word: "Summary",
        subject: format!(
            "{}, {}: {found}",
            count(records, "record", "records"),
            count(bindings, "binding", "bindings")
        ),
        facts,
    }
}

/// The reply line of one repair `--fix` made.
#[must_use]
pub fn fixed(change: &Change) -> Status {
    let fact = match &change.repair {
        Repair::Rewritten { old, new } => format!("{old} -> {new}"),
        Repair::Checksum { checksum, .. } => format!("checksum: {checksum}"),
        Repair::Archived { by } => format!("archived: superseded by {by}"),
    };
    Status {
        word: "Fixed",
        subject: change.record.to_string(),
        facts: vec![fact],
    }
}

fn bad_config(file: &SettingsFile, problem: &ConfigProblem) -> Text {
    let path = settings::path(file);
    match problem {
        ConfigProblem::BadValue {
            key,
            value,
            form,
            applies,
        } => {
            let expected = format!("expected {}", setting_form(*form));
            Text::new(format!("{key} cannot be \"{}\"", value_words(value)))
                .note(match applies {
                    Some(applies) => format!("{expected}; {} applies", value_words(applies)),
                    None => expected,
                })
                .help("correct the setting")
        }
        ConfigProblem::NotASetting { key } => {
            Text::new(format!("{key} is not a setting")).help("correct the setting")
        }
        ConfigProblem::Ignored { key } if *file == SettingsFile::Local => Text::new(format!(
            "{key} is set by the team and is ignored in local/config.toml"
        ))
        .help("set it in .agent-notebook/config.toml"),
        ConfigProblem::Ignored { key } => {
            Text::new(format!("{key} is ignored in an extended file"))
                .help("set it in .agent-notebook/config.toml")
        }
        ConfigProblem::Redeclared { field, first } => Text::new(format!(
            "{path} declares {field} differently from {first}"
        ))
        .note(format!("the declaration in {path} applies"))
        .help(
            "declare the field the same way in both files, or once in .agent-notebook/config.toml",
        ),
        ConfigProblem::Missing => Text::new(format!("{path} is not found"))
            .note("extends in .agent-notebook/config.toml names it")
            .help("correct the path in extends, or add the file"),
        ConfigProblem::Malformed { line } => Text::new(format!("{path} is not valid TOML"))
            .note(format!(
                "reading stopped at line {line}; no setting of this file applies"
            ))
            .help("correct the file"),
        ConfigProblem::Unreadable => Text::new(format!("{path} cannot be read"))
            .help("make the file readable, then run the command again"),
    }
}

fn no_frontmatter(file: &str) -> Text {
    Text::new(format!("{file} does not begin with a frontmatter block")).help(
        "a record begins with a line of three hyphens, its fields, and a second line of three hyphens",
    )
}

fn bad_frontmatter(form: Form) -> Text {
    Text::new("the frontmatter is not a list of fields")
        .label(format!("expected {}", form_words(form)))
        .help(frontmatter_help(form))
}

fn bad_name(file: &str) -> Text {
    Text::new(format!("{file} is not named <word>.<slug>.md"))
        .help("rename the file; a name is lowercase letters, digits and hyphens after one dot")
}

fn duplicate_name(name: &Name, files: &[String]) -> Text {
    let mut text = Text::new(format!("{} are named {name}", records(files.len())))
        .help("rename one; a name is unique across the working set, the archive and local");
    text.notes = listed(files.iter().cloned(), files.len(), "files");
    text
}

fn unknown_field(field: &str, near: Option<&str>) -> Text {
    let text = Text::new(format!("`{field}` is not a field"))
        .label("neither built in nor declared in config.toml");
    match near {
        Some(near) if BUILT_IN_FIELDS.contains(&near) => {
            text.help(format!("a built-in field has a similar name: `{near}`"))
        }
        Some(near) => text.help(format!("a declared field has a similar name: `{near}`")),
        None => text.help(format!(
            "declare it under [fields.{field}] in .agent-notebook/config.toml"
        )),
    }
}

fn misplaced_field(field: &str, record_type: Type, declared_on: Option<&[String]>) -> Text {
    let text = Text::new(format!("a {} has no {field} field", record_type.word()));
    match declared_on {
        Some(types) => text
            .note(format!("{field} is declared for {}", joined(types)))
            .help("remove it, or declare it for this type in config.toml"),
        None => text.help("remove it"),
    }
}

fn missing_mention(target: &Name) -> Text {
    Text::new(format!(
        "the body mentions {target}, and no record has that name"
    ))
    .help("correct the name, or put it in backticks if it is a quotation")
}

fn local_reference(target: &str) -> Text {
    Text::new(format!(
        "a committed record refers to {target}, which exists only under local/"
    ))
    .help("add the target to the shared notebook, or remove the reference")
}

fn cycle(reference: Reference, names: &[Name]) -> Text {
    let names: Vec<String> = names.iter().map(ToString::to_string).collect();
    Text::new(format!("{} forms a cycle", field_of(reference)))
        .note(names.join(" -> "))
        .help("remove one of these references")
}

fn superseded(by: &Name) -> Text {
    Text::new(format!(
        "the record is superseded by {by} and is still in the working set"
    ))
    .help("`anb check --fix` archives it")
}

fn superseded_twice(target: &Name, superseders: usize) -> Text {
    let mut text = Text::new(format!(
        "{target} is superseded by {}",
        records(superseders)
    ))
    .help("decide between them, then write one decision that supersedes both, or archive one");
    text.also = Some("superseded here as well".to_owned());
    text
}

fn rules_over_limit(size: usize, limit: usize, rules: usize) -> Text {
    let note = if rules == 1 {
        "1 rule has no paths, so every session lists it".to_owned()
    } else {
        format!(
            "{} rules have no paths, so every session lists all of them",
            number(rules)
        )
    };
    Text::new(format!(
        "the titles of the rules without paths total {} characters; the limit is {}",
        number(size),
        number(limit)
    ))
    .note(note)
    .help(
        "bind a rule to the paths it concerns, archive a rule that no longer applies, or raise limits.rules in .agent-notebook/config.toml",
    )
}

fn shared_branch(record: &Name, other: &Name, branch: &str) -> Text {
    Text::new(format!(
        "{record} and {other} both name the branch {branch}"
    ))
    .help("a session on this branch cannot tell which task is current; remove the branch from one")
}

fn bad_value(field: &str, value: &str, form: Form, values: &[String]) -> Text {
    let text = Text::new(format!("{field} cannot be \"{value}\""));
    if form == Form::OneOf {
        return text
            .label(format!("expected one of {}", joined(values)))
            .help(format!(
                "use one of these values, or add this one to the values of [fields.{field}] in .agent-notebook/config.toml"
            ));
    }
    text.label(format!("expected {}", form_words(form)))
        .help("correct the value")
}

fn bad_binding(problem: &BadBinding) -> Text {
    match problem {
        BadBinding::NotABinding => Text::new("this is not a binding")
            .label("expected a path or a pattern, or a mapping with `path` and `checksum`")
            .help("`anb bind` writes a binding"),
        BadBinding::TrailingSlash { pattern } => Text::new("the pattern ends in a slash")
            .label(format!("a directory is written {pattern}"))
            .help("`anb check --fix` rewrites it"),
        BadBinding::Url => Text::new("a URL is not a binding")
            .label("a URL belongs in links")
            .help("move it to links"),
    }
}

fn moved(
    record: &Name,
    record_type: Type,
    from: &str,
    places: &[Location],
    more: usize,
    renamed: Option<&Renamed>,
) -> Text {
    let kind = record_type.word();
    if let Some(renamed) = renamed {
        let what = if renamed.to.ends_with("/**") {
            "directory"
        } else {
            "file"
        };
        return Text::new(format!("the bound {what} was renamed"))
            .label(format!("now {}", renamed.to))
            .note(format!(
                "renamed in {}, {}% similar",
                commit(&renamed.commit),
                renamed.similarity
            ))
            .help(format!(
                "`anb check --fix` rewrites the path; read the {kind} first if the rename changed what it covers"
            ))
            .concise(format!("the bound {what} was renamed to {}", renamed.to));
    }
    if let ([place], 0) = (places, more) {
        let now = place.path_with_lines();
        return Text::new("the bound lines are in another file")
            .label(format!("now {now}"))
            .help("`anb check --fix` rewrites the binding")
            .concise(format!("the bound lines are in {now}"));
    }
    let mut text = Text::new(format!(
        "the bound lines are in {} files",
        number(places.len() + more)
    ));
    text.notes = listed(
        places.iter().map(Location::path_with_lines),
        places.len() + more,
        "places",
    );
    text.help(format!(
        "`anb bind {record} '<file>#L<first>-L<last>' --replace {from}` names the right one"
    ))
}

fn modified(
    record: &Name,
    record_type: Type,
    path: &str,
    renamed: Option<&Renamed>,
    changes: Option<&Changes>,
) -> Text {
    let kind = record_type.word();
    let mut text = match renamed {
        None => Text::new("the bound lines have changed")
            .label("no lines in the repository have this checksum"),
        Some(renamed) => Text::new("the bound lines have changed, and their file was renamed")
            .label(format!(
                "now in {}; no lines have this checksum",
                renamed.to
            ))
            .note(format!("renamed in {}", renamed.commit.id)),
    };
    if let Some(changes) = changes {
        if changes.count > 0 {
            let commits = changes
                .commits
                .iter()
                .map(|commit| format!("{} {}", self::commit(commit), commit.subject));
            let listed = listed(commits, changes.count, "commits").join("; ");
            text = text.note(format!(
                "{path} changed in {} since the {kind} was written: {listed}",
                count(changes.count, "commit", "commits")
            ));
        }
        text = text.help(format!(
            "`git diff {} HEAD -- {path}` shows the change",
            changes.since
        ));
    }
    text.help(format!(
        "if the {kind} still holds, run `anb bind {record} '{path}#L<first>-L<last>'`; otherwise edit it, supersede it or archive it"
    ))
}

fn deleted(record_type: Type, pattern: bool, removed_in: Option<&Commit>) -> Text {
    let kind = record_type.word();
    if pattern {
        return Text::new("the pattern matches no file")
            .help(format!("correct the pattern, or archive the {kind}"));
    }
    let text = Text::new("the bound file no longer exists").help(format!(
        "bind the {kind} to the code that replaced the file, or archive the {kind}"
    ));
    match removed_in {
        Some(removed_in) => text.label(format!("deleted in {}", commit(removed_in))),
        None => text,
    }
}

/// A commit as a diagnostic names it: `5b1f3c8a2 (Maksim Yaromin, 2026-10-26)`.
fn commit(commit: &Commit) -> String {
    format!("{} ({}, {})", commit.id, commit.author, commit.date)
}

fn field_of(reference: Reference) -> &'static str {
    match reference {
        Reference::Task => "task",
        Reference::Supersedes => "supersedes",
        Reference::Link => "links",
        Reference::Mention => "the body",
    }
}

fn form_words(form: Form) -> &'static str {
    match form {
        Form::Field => {
            "a field as `name: value`, or a line of three hyphens that ends the frontmatter"
        }
        Form::OneLine => "a value on one line",
        Form::Text => "a value",
        Form::Quoted => "a value in double quotes",
        Form::List => "a list with one item on each line",
        Form::BareString => "a path, a name or a URL",
        Form::UniqueField => "each field once",
        Form::Date => "a date as YYYY-MM-DD",
        Form::Tags => "tags of lowercase letters, digits and hyphens, separated by commas",
        Form::Name => "a name as <word>.<slug>",
        Form::OneOf => "one of the declared values",
    }
}

fn frontmatter_help(form: Form) -> &'static str {
    match form {
        Form::Quoted => "write the value in double quotes",
        Form::OneLine => "write the value on one line",
        Form::List => "write each item on its own line, after two spaces and a hyphen",
        Form::BareString => "write the link as a path, a name or a URL",
        Form::UniqueField => "remove one of the two fields",
        _ => {
            "write each field as `name: value`, and end the frontmatter with a line of three hyphens"
        }
    }
}

fn setting_form(form: config::Form) -> String {
    match form {
        config::Form::Boolean => "true or false".to_owned(),
        config::Form::Count => "a whole number of 0 or more".to_owned(),
        config::Form::Format => "a whole number of 1 or more".to_owned(),
        config::Form::OneOf(words) => format!("one of {}", joined(words)),
        config::Form::Paths => "a list of paths inside the repository".to_owned(),
        config::Form::Warnings(codes) => format!("a list of warning codes: {}", joined(codes)),
        config::Form::FieldName => {
            "a name of lowercase letters, digits and hyphens that no built-in field has".to_owned()
        }
        config::Form::Declaration => "a table with `on` and, optionally, `values`".to_owned(),
        config::Form::Types(words) => format!("a list of record types: {}", joined(words)),
        config::Form::Values => "a list of one-line strings".to_owned(),
    }
}

/// A settings value as the file writes it.
fn value_words(value: &Value) -> String {
    match value {
        Value::Boolean(flag) => flag.to_string(),
        Value::Integer(number) => number.to_string(),
        Value::Float(number) => number.to_string(),
        Value::String(text) | Value::Datetime(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(value_words).collect::<Vec<_>>().join(", ")
        ),
        Value::Table(table) => format!(
            "{{ {} }}",
            table
                .iter()
                .map(|(key, value)| format!("{key} = {}", value_words(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Up to three items, then a count of the rest; `total` counts them all.
fn listed(items: impl Iterator<Item = String>, total: usize, noun: &str) -> Vec<String> {
    let mut lines: Vec<String> = items.take(SHOWN).collect();
    if total > lines.len() {
        lines.push(format!("and {} more {noun}", number(total - lines.len())));
    }
    lines
}

/// A list inside a message shows three items and counts the rest, as cargo
/// lists three candidate versions.
const SHOWN: usize = 3;

/// Items joined as a sentence lists them: three at most, then a count.
fn joined<T: AsRef<str>>(items: &[T]) -> String {
    let mut words: Vec<&str> = items.iter().take(SHOWN).map(AsRef::as_ref).collect();
    let rest = items.len().saturating_sub(SHOWN);
    let more = format!("{} more", number(rest));
    if rest > 0 {
        words.push(&more);
    }
    match words.split_last() {
        Some((last, [])) => (*last).to_owned(),
        Some((last, others)) => format!("{} and {last}", others.join(", ")),
        None => String::new(),
    }
}

fn records(count: usize) -> String {
    match count {
        2 => "two records".to_owned(),
        _ => format!("{} records", number(count)),
    }
}

/// A count with its noun in the right number.
fn count(count: usize, one: &str, many: &str) -> String {
    format!("{} {}", number(count), if count == 1 { one } else { many })
}

/// A number with a comma between each group of three digits: 19,526.
fn number(number: usize) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}
