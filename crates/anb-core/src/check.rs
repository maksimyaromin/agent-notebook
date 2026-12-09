//! The check of a notebook against the code it stands beside: every rule of
//! the format, and the status of every binding.
//!
//! The working set and `local/` are checked whole. The archive is checked
//! for the shape and the names of its files only: an archived binding is
//! frozen, and an archived reference may name what has gone since.

mod assessment;
mod repair;

pub use repair::{Change, FixError, Repair, fix};

use crate::config::Config;
use crate::context;
use crate::history::History;
use crate::message::{Form, Level, Message, Span};
use crate::notebook::mention::mentions;
use crate::notebook::{Notebook, Place, RecordFile, Reference, edit_distance, is_local_path};
use crate::record::{BUILT_IN_FIELDS, Name, Position, Type};
use crate::tree::{Kind, Tree, TreeError};
use assessment::{Finding, Status};
use semver::Version;
use serde::Serialize;
use std::collections::BTreeMap;

/// The code of a warning: the diagnostics a team may silence with
/// `check.allow` or raise to errors with `check.deny`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Warning {
    MissingMention,
    MissingLink,
    SharedBranch,
    BadConfig,
    VersionTooOld,
    GitFailedReading,
}

impl Warning {
    pub const ALL: [Warning; 6] = [
        Warning::MissingMention,
        Warning::MissingLink,
        Warning::SharedBranch,
        Warning::BadConfig,
        Warning::VersionTooOld,
        Warning::GitFailedReading,
    ];

    /// The code of each warning, in the order of [`Warning::ALL`].
    pub const CODES: [&'static str; 6] = [
        Warning::MissingMention.code(),
        Warning::MissingLink.code(),
        Warning::SharedBranch.code(),
        Warning::BadConfig.code(),
        Warning::VersionTooOld.code(),
        Warning::GitFailedReading.code(),
    ];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Warning::MissingMention => "missing-mention",
            Warning::MissingLink => "missing-link",
            Warning::SharedBranch => "shared-branch",
            Warning::BadConfig => "bad-config",
            Warning::VersionTooOld => "version-too-old",
            Warning::GitFailedReading => "git-failed-reading",
        }
    }

    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|warning| warning.code() == code)
    }
}

/// The level of `message` under the settings; `None` when they silence it.
/// A warning in both `check.allow` and `check.deny` is an error, and an
/// error cannot be silenced.
#[must_use]
pub fn level(message: &Message, config: &Config) -> Option<Level> {
    let Some(warning) = message.warning() else {
        return Some(message.level());
    };
    if config.check.deny.contains(&warning) {
        return Some(Level::Error);
    }
    if config.check.allow.contains(&warning) {
        return None;
    }
    Some(Level::Warning)
}

/// The warning that `running`, the version of the anb that checks, is
/// older than the notebook's `min-version`, at the line that sets it.
#[must_use]
pub fn required_version(config: &Config, running: &Version) -> Option<Message> {
    let required = config.unmet_min_version(running)?;
    Some(Message::CheckedByOlderVersion {
        file: config.team_file.clone(),
        line: required.line,
        required: required.version.clone(),
        version: running.clone(),
        command: None,
    })
}

/// Every diagnostic of the settings, the notebook's files, its records and
/// their bindings, then of the notebook as a whole. A warning the settings
/// silence is left out.
///
/// # Errors
/// The first [`TreeError`] of a listing, or of a read other than a file
/// that is missing.
pub fn check(
    notebook: &Notebook,
    tree: &impl Tree,
    history: &impl History,
    config: &Config,
) -> Result<Vec<Message>, TreeError> {
    let assessed = assessment::assess(notebook, live(notebook), tree, history)?;
    Ok(messages(notebook, tree, config, assessed))
}

/// The diagnostics of [`check`], and how many of their errors [`fix`]
/// repairs.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnosis {
    pub messages: Vec<Message>,
    pub fixable: usize,
}

/// What [`check`] returns, with the count of the errors [`fix`] repairs,
/// from one assessment of the bindings.
///
/// # Errors
/// The first [`TreeError`] of a listing, or of a read other than a file
/// that is missing.
pub fn diagnose(
    notebook: &Notebook,
    tree: &impl Tree,
    history: &impl History,
    config: &Config,
) -> Result<Diagnosis, TreeError> {
    let assessed = assessment::assess(notebook, live(notebook), tree, history)?;
    let fixable = repair::fixable(notebook, &assessed, tree)?;
    Ok(Diagnosis {
        messages: messages(notebook, tree, config, assessed),
        fixable,
    })
}

fn messages(
    notebook: &Notebook,
    tree: &impl Tree,
    config: &Config,
    assessed: Vec<assessment::Assessed>,
) -> Vec<Message> {
    let mut messages = config.problems.clone();
    messages.extend(notebook.messages().iter().cloned());
    let settings = notebook.settings_file();
    for file in live(notebook) {
        messages.extend(fields(file, config, &settings));
        messages.extend(references(notebook, tree, file));
    }
    for assessed in assessed {
        messages.extend(assessed.message(config.messages.max_items as usize));
    }
    messages.extend(cycles(notebook));
    messages.extend(superseded(notebook));
    messages.extend(rules_over_limit(notebook, config));
    messages.extend(shared_branches(notebook));
    messages.retain(|message| level(message, config).is_some());
    messages
}

/// The diagnostic of each item of the `paths` of `file`, in their order;
/// `None` for an item that passes. A diagnostic lists at most `max_items`
/// places or commits. The items of an archived record are not checked and
/// pass.
///
/// # Errors
/// The first [`TreeError`] of a listing, or of a read other than a file
/// that is missing.
pub fn bindings(
    notebook: &Notebook,
    tree: &impl Tree,
    history: &impl History,
    file: &RecordFile,
    max_items: usize,
) -> Result<Vec<Option<Message>>, TreeError> {
    let mut found = vec![None; file.record.paths().len()];
    for assessed in assessment::assess(notebook, std::iter::once(file), tree, history)? {
        let index = assessed.index;
        found[index] = assessed.message(max_items);
    }
    Ok(found)
}

/// The records outside the archive, in the order of the notebook.
fn live(notebook: &Notebook) -> impl Iterator<Item = &RecordFile> {
    notebook
        .records()
        .iter()
        .filter(|file| !file.place.is_archive())
}

fn span(file: &RecordFile, at: Position) -> Span {
    at.in_file(&file.path)
}

/// The fields of a record that its type may not carry, that nobody
/// declared, or whose value its declaration does not take. `settings` is
/// the notebook's settings file, where fields are declared.
fn fields(file: &RecordFile, config: &Config, settings: &str) -> Vec<Message> {
    let record = &file.record;
    let mut messages = Vec::new();
    for (key, at) in record.keys() {
        let misplaced = |declared_on| Message::MisplacedField {
            record: record.name().clone(),
            at: span(file, at),
            field: key.to_owned(),
            record_type: file.record_type,
            declared_on,
        };
        if let Some(types) = built_in_types(key) {
            if !types.contains(&file.record_type) {
                messages.push(misplaced(None));
            }
            continue;
        }
        let Some(declared) = config.fields.get(key) else {
            messages.push(Message::UnknownField {
                record: record.name().clone(),
                at: span(file, at),
                field: key.to_owned(),
                near: near(key, config),
                settings: Some(settings.to_owned()),
            });
            continue;
        };
        if !declared
            .on
            .iter()
            .any(|word| word == file.record_type.word())
        {
            messages.push(misplaced(Some(declared.on.clone())));
            continue;
        }
        let value = record
            .declared_fields()
            .into_iter()
            .find_map(|(declared_key, value)| (declared_key == key).then_some(value));
        if let (Some(values), Some(value), Some(value_at)) =
            (&declared.values, value, record.value_at(key))
            && !values.iter().any(|allowed| allowed == value)
        {
            messages.push(Message::BadValue {
                record: record.name().clone(),
                at: span(file, value_at),
                field: key.to_owned(),
                value: value.to_owned(),
                form: Form::OneOf,
                values: values.clone(),
                settings: Some(settings.to_owned()),
            });
        }
    }
    messages
}

/// The types a built-in field belongs on; `None` for a field that is not
/// built in.
fn built_in_types(key: &str) -> Option<&'static [Type]> {
    const STATEMENTS: &[Type] = &[Type::Rule, Type::Decision, Type::Note];
    const TASK: &[Type] = &[Type::Task];
    match key {
        "paths" | "supersedes" => Some(STATEMENTS),
        "assignee" | "branch" => Some(TASK),
        _ if BUILT_IN_FIELDS.contains(&key) => Some(&Type::ALL),
        _ => None,
    }
}

/// The built-in or declared field nearest `key`, when one is within the
/// edit distance rustc allows for a suggestion: a third of the name's
/// length, and at least one.
fn near(key: &str, config: &Config) -> Option<String> {
    let allowed = key.chars().count().max(3) / 3;
    BUILT_IN_FIELDS
        .iter()
        .copied()
        .chain(config.fields.keys().map(String::as_str))
        .map(|field| (edit_distance(key, field), field))
        .filter(|(distance, _)| *distance <= allowed)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, field)| field.to_owned())
}

/// The references of a record that resolve to nothing: a record named in
/// `task`, `supersedes` or a link, a name its body mentions, a path it
/// links to.
fn references(notebook: &Notebook, tree: &impl Tree, file: &RecordFile) -> Vec<Message> {
    let record = &file.record;
    let mut messages = Vec::new();
    let fields = [
        ("task", record.task(), Reference::Task),
        ("supersedes", record.supersedes(), Reference::Supersedes),
    ];
    for (key, target, reference) in fields {
        if let (Some(target), Some(at)) = (target, record.value_at(key))
            && !notebook.holds(&target)
        {
            messages.push(Message::MissingRecord {
                record: record.name().clone(),
                at: span(file, at),
                reference,
                target,
            });
        }
    }
    for (link, at) in record.links() {
        if link.contains("://") {
            continue;
        }
        if let Ok(target) = Name::parse(link) {
            if !notebook.holds(&target) {
                messages.push(Message::MissingRecord {
                    record: record.name().clone(),
                    at: span(file, at),
                    reference: Reference::Link,
                    target,
                });
            }
        } else if !(file.place == Place::Shared && is_local_path(notebook.directory(), link))
            && tree.kind(link.strip_prefix("./").unwrap_or(link)) == Kind::Missing
        {
            messages.push(Message::MissingLink {
                record: record.name().clone(),
                at: span(file, at),
                target: link.to_owned(),
            });
        }
    }
    for (target, offset) in mentions(record.body()) {
        if !notebook.holds(&target) {
            let at = record.body_position(offset, target.as_str().chars().count());
            messages.push(Message::MissingMention {
                record: record.name().clone(),
                at: span(file, at),
                target,
            });
        }
    }
    messages
}

/// The cycles of `task` parents and of `supersedes` edges among the
/// records outside the archive, each reported once, on its record with the
/// first name.
fn cycles(notebook: &Notebook) -> Vec<Message> {
    let mut messages = Vec::new();
    for (key, reference) in [
        ("task", Reference::Task),
        ("supersedes", Reference::Supersedes),
    ] {
        let target = |file: &RecordFile| match reference {
            Reference::Supersedes => file.record.supersedes(),
            _ => file.record.task(),
        };
        let edges: BTreeMap<&Name, (Name, &RecordFile)> = live(notebook)
            .filter_map(|file| target(file).map(|target| (file.record.name(), (target, file))))
            .collect();
        let mut reported: Vec<Name> = Vec::new();
        for start in edges.keys() {
            let mut path: Vec<Name> = vec![(*start).clone()];
            while let Some((next, _)) = edges.get(path.last().expect("a path has a start")) {
                if let Some(index) = path.iter().position(|name| name == next) {
                    let cycle = &path[index..];
                    if !cycle.iter().any(|name| reported.contains(name)) {
                        reported.extend(cycle.iter().cloned());
                        messages.extend(cycle_message(cycle, &edges, key, reference));
                    }
                    break;
                }
                path.push(next.clone());
            }
        }
    }
    messages
}

fn cycle_message(
    cycle: &[Name],
    edges: &BTreeMap<&Name, (Name, &RecordFile)>,
    key: &str,
    reference: Reference,
) -> Option<Message> {
    let first = cycle.iter().min()?;
    let start = cycle.iter().position(|name| name == first)?;
    let mut names: Vec<Name> = cycle[start..]
        .iter()
        .chain(&cycle[..start])
        .cloned()
        .collect();
    names.push(first.clone());
    let (_, file) = edges.get(first)?;
    Some(Message::Cycle {
        record: first.clone(),
        at: span(file, file.record.value_at(key)?),
        reference,
        names,
    })
}

/// The records of the working set that another record of the working set
/// supersedes, with the record that supersedes each.
fn superseded_records(notebook: &Notebook) -> Vec<(&RecordFile, Name)> {
    let mut found: Vec<(&RecordFile, Name)> = Vec::new();
    for file in working_set(notebook) {
        let Some(target) = file.record.supersedes() else {
            continue;
        };
        let replaced = working_set(notebook).find(|other| *other.record.name() == target);
        if let Some(replaced) = replaced
            && !found
                .iter()
                .any(|(known, _)| known.record.name() == &target)
        {
            found.push((replaced, file.record.name().clone()));
        }
    }
    found
}

fn working_set(notebook: &Notebook) -> impl Iterator<Item = &RecordFile> {
    notebook
        .records()
        .iter()
        .filter(|file| file.place == Place::Shared)
}

fn superseded(notebook: &Notebook) -> Vec<Message> {
    let mut messages: Vec<Message> = superseded_records(notebook)
        .into_iter()
        .map(|(file, by)| Message::Superseded {
            record: file.record.name().clone(),
            file: file.path.clone(),
            by,
        })
        .collect();
    let mut by_target: BTreeMap<Name, Vec<(&RecordFile, Span)>> = BTreeMap::new();
    for file in working_set(notebook) {
        if let (Some(target), Some(at)) =
            (file.record.supersedes(), file.record.value_at("supersedes"))
        {
            by_target
                .entry(target)
                .or_default()
                .push((file, span(file, at)));
        }
    }
    for (target, mut superseders) in by_target {
        if superseders.len() < 2 {
            continue;
        }
        let (first, at) = superseders.remove(0);
        messages.push(Message::SupersededTwice {
            record: first.record.name().clone(),
            at,
            target,
            also: superseders.into_iter().map(|(_, at)| at).collect(),
        });
    }
    messages
}

/// The title lines of the rules without paths, held to
/// `session-start.rules-max-characters`.
fn rules_over_limit(notebook: &Notebook, config: &Config) -> Option<Message> {
    let titles: Vec<&str> = context::rules_without_paths(notebook)
        .map(|file| file.record.title())
        .collect();
    let size = context::rule_lines_size(titles.iter().copied());
    let limit = config.session_start.rules_max_characters as usize;
    (size > limit).then(|| Message::RulesOverLimit {
        directory: format!("{}/rules/", notebook.directory()),
        settings: notebook.settings_file(),
        size,
        limit,
        rules: titles.len(),
    })
}

/// Open tasks that name the same branch: each after the first, paired with
/// the first.
fn shared_branches(notebook: &Notebook) -> Vec<Message> {
    let mut by_branch: BTreeMap<&str, Vec<&RecordFile>> = BTreeMap::new();
    for file in live(notebook).filter(|file| file.record_type == Type::Task) {
        if let Some(branch) = file.record.branch() {
            by_branch.entry(branch).or_default().push(file);
        }
    }
    let mut messages = Vec::new();
    for (branch, tasks) in by_branch {
        let Some((first, others)) = tasks.split_first() else {
            continue;
        };
        let Some(at) = first.record.value_at("branch") else {
            continue;
        };
        for other in others {
            messages.push(Message::SharedBranch {
                record: first.record.name().clone(),
                at: span(first, at),
                other: other.record.name().clone(),
                branch: branch.to_owned(),
            });
        }
    }
    messages
}

impl assessment::Assessed<'_> {
    /// The diagnostic of one item of `paths`, listing at most `max_items`
    /// places or commits; nothing when it passes.
    fn message(self, max_items: usize) -> Option<Message> {
        let record = self.file.record.name().clone();
        let record_type = self.file.record_type;
        // A diagnostic underlines the path of a mapping, and `modified` its
        // checksum, the one value no lines of the repository have.
        let value = |name| {
            let at = self
                .file
                .record
                .item_value_at("paths", self.index, name)
                .unwrap_or(self.at);
            span(self.file, at)
        };
        let at = value("path");
        let status = match self.finding {
            Finding::Bad(problem) => {
                return Some(Message::BadBinding {
                    record,
                    at,
                    problem,
                });
            }
            Finding::NoChecksum { path, lines } => {
                return Some(Message::NoChecksum {
                    record,
                    at,
                    path,
                    lines,
                });
            }
            Finding::RuleWithLines => return Some(Message::RuleWithLines { record, at }),
            Finding::Status(verdict) => verdict.status,
        };
        match status {
            Status::Unchanged { .. } => None,
            Status::Moved {
                mut places,
                renamed,
            } => {
                let more = places.len().saturating_sub(max_items);
                places.truncate(max_items);
                Some(Message::Moved {
                    record,
                    record_type,
                    at,
                    from: repair::binding_text(&self.item),
                    places,
                    more,
                    renamed,
                })
            }
            Status::Modified {
                path,
                renamed,
                changes,
            } => Some(Message::Modified {
                record,
                record_type,
                at: value("checksum"),
                path,
                renamed,
                changes: changes.map(|mut changes| {
                    changes.commits.truncate(max_items);
                    changes
                }),
            }),
            Status::Deleted {
                path,
                pattern,
                removed_in,
            } => Some(Message::Deleted {
                record,
                record_type,
                at,
                path,
                pattern,
                removed_in,
            }),
        }
    }
}
