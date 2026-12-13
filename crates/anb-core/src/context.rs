//! What a session should know, computed as data: the facts of the
//! session-start text, the records bound to a file the agent touches, and
//! the records a user's message names. The command line words them.

use crate::binding::{Binding, Pattern};
use crate::check;
use crate::config::Config;
use crate::history::NoHistory;
use crate::message::{Level, Message, Titled};
use crate::notebook::{Notebook, Place, RecordFile, covers};
use crate::record::{Entry, Name, Type};
use crate::tree::{Scope, Tree, TreeError};
use crate::write::{NextStep, next_step};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// The task the working tree and the session point at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrentTask {
    One(Name),
    None,
    /// More than one open task names the checked-out branch, and neither
    /// the session nor the working tree chose one.
    Several {
        branch: String,
        tasks: Vec<Name>,
    },
}

/// The facts of the session-start text. Every rule is in it; leaving the
/// rules out under `delivery.rules` is the caller's decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Session {
    pub task: SessionTask,
    /// The titles of the shared rules that name no path.
    pub rules: Vec<String>,
    /// The titles of the rules under `local/rules/` that name no path.
    pub local: Vec<String>,
    /// The titles of the global notebook's rules that name no path.
    pub global: Vec<String>,
    /// The global notebook, by its place, when it is still format 1, so
    /// that none of its rules is read. The Core reads no directory of its
    /// own, so the host fills it in.
    pub older_format: Vec<String>,
    /// The errors the check finds; `None` when `session-start.run-check`
    /// is off.
    pub errors: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "current", rename_all = "kebab-case")]
pub enum SessionTask {
    One(Box<Task>),
    None,
    Several { branch: String, tasks: Vec<Name> },
}

/// The current task as a session resumes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Task {
    pub name: Name,
    pub title: String,
    pub file: String,
    /// The assignee when it is someone other than the person who asks.
    pub assignee: Option<String>,
    pub next_step: Option<NextStep>,
    /// The last `session-start.log-entries` entries of the log, oldest
    /// first.
    pub log: Vec<Entry>,
}

/// The facts of the session-start text for `current`. `global` is the
/// global notebook, unless it is the notebook itself; `person` is who
/// asks, as a log entry names its author.
///
/// # Errors
/// The first [`TreeError`] of the check.
pub fn session(
    notebook: &Notebook,
    global: Option<&Notebook>,
    tree: &impl Tree,
    current: &CurrentTask,
    person: Option<&str>,
    config: &Config,
) -> Result<Session, TreeError> {
    let titles = |files: Vec<&RecordFile>| -> Vec<String> {
        files
            .into_iter()
            .map(|file| file.record.title().to_owned())
            .collect()
    };
    let (shared, local): (Vec<&RecordFile>, Vec<&RecordFile>) =
        rules_without_paths(notebook).partition(|file| file.place == Place::Shared);
    Ok(Session {
        task: session_task(notebook, current, person, config),
        rules: titles(shared),
        local: titles(local),
        global: titles(
            global.map_or_else(Vec::new, |global| rules_without_paths(global).collect()),
        ),
        older_format: Vec::new(),
        errors: errors(notebook, tree, config)?,
    })
}

fn session_task(
    notebook: &Notebook,
    current: &CurrentTask,
    person: Option<&str>,
    config: &Config,
) -> SessionTask {
    let name = match current {
        CurrentTask::One(name) => name,
        CurrentTask::None => return SessionTask::None,
        CurrentTask::Several { branch, tasks } => {
            return SessionTask::Several {
                branch: branch.clone(),
                tasks: tasks.clone(),
            };
        }
    };
    let Some(file) = notebook.find(name) else {
        return SessionTask::None;
    };
    let record = &file.record;
    let mut log = record.log();
    let kept = usize::try_from(config.session_start.log_entries).unwrap_or(usize::MAX);
    log.drain(..log.len().saturating_sub(kept));
    SessionTask::One(Box::new(Task {
        name: name.clone(),
        title: record.title().to_owned(),
        file: file.path.clone(),
        assignee: record
            .assignee()
            .filter(|assignee| person.is_some_and(|person| person != *assignee))
            .map(str::to_owned),
        next_step: next_step(record),
        log,
    }))
}

/// The errors of the check, which history cannot change in number: it
/// names commits and renames, and a failing binding is one error with or
/// without them.
fn errors(
    notebook: &Notebook,
    tree: &impl Tree,
    config: &Config,
) -> Result<Option<usize>, TreeError> {
    if !config.session_start.run_check {
        return Ok(None);
    }
    let messages = check::check(notebook, tree, &NoHistory, config)?;
    Ok(Some(
        messages
            .iter()
            .filter(|message| check::level(message, config) == Some(Level::Error))
            .count(),
    ))
}

/// The rules outside the archive that name no path: those every session
/// lists, in the order of the notebook.
pub(crate) fn rules_without_paths(notebook: &Notebook) -> impl Iterator<Item = &RecordFile> {
    notebook.records().iter().filter(|file| {
        !file.place.is_archive() && file.record_type == Type::Rule && file.record.paths().is_empty()
    })
}

/// What one rule's line adds to the session-start text besides its title:
/// two spaces before it and a line end after it.
const RULE_LINE_MARGIN: usize = 3;

/// The characters the lines of rules with these titles take in the
/// session-start text.
#[must_use]
pub fn rule_lines_size<'a>(titles: impl IntoIterator<Item = &'a str>) -> usize {
    titles
        .into_iter()
        .map(|title| title.chars().count() + RULE_LINE_MARGIN)
        .sum()
}

/// The records bound to a file, or to the files under a directory: rules
/// and decisions to read, and notes to count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Touch {
    pub path: String,
    /// Rules, then decisions; in each, the most specific binding first.
    pub records: Vec<BoundRecord>,
    pub notes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoundRecord {
    pub name: Name,
    pub title: String,
    #[serde(rename = "type")]
    pub record_type: Type,
    pub file: String,
    pub status: BindingStatus,
}

/// The status of the binding that brings a record to the touched file, as
/// the check would report it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BindingStatus {
    Unchanged,
    Moved,
    Modified,
    /// The bound file is gone, or the pattern matches no file. Only a
    /// decision arrives with it; such a rule is left out.
    Deleted,
}

/// The records bound to `path`, the path of a file or a directory from
/// the repository root, that `delivered` does not name. Their bindings are
/// checked now: a record arrives with the status of its binding, except a
/// rule whose binding names nothing that exists, which is left out.
///
/// # Errors
/// The first [`TreeError`] of the listing of a directory or of the check
/// of a binding.
pub fn touch(
    notebook: &Notebook,
    tree: &impl Tree,
    path: &str,
    delivered: &BTreeSet<Name>,
) -> Result<Touch, TreeError> {
    let scope = Scope::of(tree, path)?;
    let mut found: Vec<(Specificity, BoundRecord)> = Vec::new();
    let mut notes = 0;
    for file in notebook.bound_to(&scope) {
        if delivered.contains(file.record.name()) {
            continue;
        }
        match file.record_type {
            Type::Note => notes += 1,
            Type::Rule | Type::Decision => {
                if let Some((specificity, status)) = binding_to(notebook, tree, file, &scope)? {
                    found.push((specificity, bound_record(file, status)));
                }
            }
            Type::Task => {}
        }
    }
    found.sort_by_key(|(specificity, record)| {
        (
            record.record_type != Type::Rule,
            Reverse(*specificity),
            record.name.clone(),
        )
    });
    Ok(Touch {
        path: scope.path().to_owned(),
        records: found.into_iter().map(|(_, record)| record).collect(),
        notes,
    })
}

fn bound_record(file: &RecordFile, status: BindingStatus) -> BoundRecord {
    BoundRecord {
        name: file.record.name().clone(),
        title: file.record.title().to_owned(),
        record_type: file.record_type,
        file: file.path.clone(),
        status,
    }
}

/// How narrowly a binding names a file: lines of it, then its path, then a
/// pattern by the characters it fixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Specificity {
    Pattern(usize),
    Path,
    Lines,
}

fn specificity(binding: &Binding) -> Specificity {
    match binding {
        Binding::Lines { .. } => Specificity::Lines,
        Binding::Pattern(pattern) => {
            let fixed = fixed_characters(pattern);
            if fixed == pattern.as_str().trim_start_matches('/').chars().count() {
                Specificity::Path
            } else {
                Specificity::Pattern(fixed)
            }
        }
    }
}

fn fixed_characters(pattern: &Pattern) -> usize {
    pattern
        .as_str()
        .trim_start_matches('/')
        .chars()
        .filter(|character| !matches!(character, '*' | '?' | '[' | ']' | '{' | '}' | '\\'))
        .count()
}

/// How narrowly the bindings of `file` that cover `scope` name it, and
/// the status the record arrives with: the best among them. A rule's
/// binding that names nothing that exists does not count.
fn binding_to(
    notebook: &Notebook,
    tree: &impl Tree,
    file: &RecordFile,
    scope: &Scope,
) -> Result<Option<(Specificity, BindingStatus)>, TreeError> {
    let diagnostics = check::bindings(notebook, tree, &NoHistory, file, usize::MAX)?;
    let mut found: Option<(Specificity, BindingStatus)> = None;
    for ((item, _), diagnostic) in file.record.paths().iter().zip(diagnostics) {
        let Ok(binding) = Binding::parse(item) else {
            continue;
        };
        if !covers(&binding, scope) {
            continue;
        }
        let status = match diagnostic {
            None => BindingStatus::Unchanged,
            Some(Message::Moved { .. }) => BindingStatus::Moved,
            Some(Message::Modified { .. }) => BindingStatus::Modified,
            Some(_) if file.record_type == Type::Rule => continue,
            Some(_) => BindingStatus::Deleted,
        };
        let specificity = specificity(&binding);
        found = Some(match found {
            Some((best, held)) => (best.max(specificity), held.min(status)),
            None => (specificity, status),
        });
    }
    Ok(found)
}

/// The prompt rule's constants. They were chosen on task titles and
/// paragraphs standing in for messages; measured on messages people typed,
/// they show how often the rule names a record and nothing of whether the
/// line helps the agent.
mod matching {
    /// A word shorter than this many characters is dropped.
    pub(super) const SHORTEST_WORD: usize = 3;
    /// A word is common when more records than the larger of this floor
    /// and the notebook's records divided by [`COMMON_SHARE`] carry it.
    pub(super) const COMMON_FLOOR: usize = 3;
    pub(super) const COMMON_SHARE: usize = 30;
    /// A record matches when a message holds this many of its words that
    /// are not common.
    pub(super) const WORDS_TO_MATCH: usize = 2;
}

/// The records whose names and titles share words with `message`, at most
/// `prompt.max-records`, best first, `delivered` skipped.
#[must_use]
pub fn prompt(
    notebook: &Notebook,
    message: &str,
    delivered: &BTreeSet<Name>,
    config: &Config,
) -> Vec<Titled> {
    let limit = usize::try_from(config.prompt.max_records).unwrap_or(usize::MAX);
    Vocabulary::of(notebook)
        .matches(message)
        .into_iter()
        .filter(|found| {
            found.shared >= matching::WORDS_TO_MATCH && !delivered.contains(&found.record.name)
        })
        .take(limit)
        .map(|found| found.record)
        .collect()
}

/// The words of a notebook's names and titles, and how many records carry
/// each. A word is a run of letters and digits, lowercased; the notebook's
/// own vocabulary decides which words are too common to tell records apart.
pub struct Vocabulary<'a> {
    records: Vec<(&'a RecordFile, BTreeSet<String>)>,
    carriers: BTreeMap<String, usize>,
    common: usize,
}

/// A record that shares a word with a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub record: Titled,
    /// The record's words the message holds, common words left out.
    pub shared: usize,
    /// The record's words, common words left out.
    pub words: usize,
}

impl<'a> Vocabulary<'a> {
    #[must_use]
    pub fn of(notebook: &'a Notebook) -> Self {
        let records: Vec<(&RecordFile, BTreeSet<String>)> = notebook
            .records()
            .iter()
            .map(|file| (file, record_words(file)))
            .collect();
        let mut carriers: BTreeMap<String, usize> = BTreeMap::new();
        for word in records.iter().flat_map(|(_, words)| words) {
            *carriers.entry(word.clone()).or_default() += 1;
        }
        let common = matching::COMMON_FLOOR.max(records.len() / matching::COMMON_SHARE);
        Self {
            records,
            carriers,
            common,
        }
    }

    /// Every candidate record that shares at least one word with
    /// `message`, best first: more shared words, then rarer ones, then
    /// newer, then by name.
    #[must_use]
    pub fn matches(&self, message: &str) -> Vec<Match> {
        let asked = words(message);
        let mut ranked: Vec<Ranked> = self
            .records
            .iter()
            .filter(|(file, _)| is_candidate(file))
            .filter_map(|(file, words)| {
                let uncommon: Vec<&String> = words
                    .iter()
                    .filter(|word| self.carriers[*word] <= self.common)
                    .collect();
                let shared: Vec<&String> = uncommon
                    .iter()
                    .copied()
                    .filter(|word| asked.contains(*word))
                    .collect();
                (!shared.is_empty()).then(|| Ranked {
                    file,
                    carriers: shared.iter().map(|word| self.carriers[*word]).sum(),
                    found: Match {
                        record: Titled {
                            name: file.record.name().clone(),
                            title: file.record.title().to_owned(),
                        },
                        shared: shared.len(),
                        words: uncommon.len(),
                    },
                })
            })
            .collect();
        ranked.sort_by(|a, b| {
            b.found
                .shared
                .cmp(&a.found.shared)
                .then(a.carriers.cmp(&b.carriers))
                .then_with(|| b.file.record.created().cmp(a.file.record.created()))
                .then_with(|| a.file.record.name().cmp(b.file.record.name()))
        });
        ranked.into_iter().map(|ranked| ranked.found).collect()
    }
}

/// A match with what orders it: how many records carry its shared words in
/// all, fewer for rarer words.
struct Ranked<'a> {
    file: &'a RecordFile,
    carriers: usize,
    found: Match,
}

/// A record the prompt rule may return: a decision, a note or a rule that
/// names a path, outside the archive. A rule without paths is in the
/// session already, and a task is found with `anb start`.
fn is_candidate(file: &RecordFile) -> bool {
    !file.place.is_archive()
        && match file.record_type {
            Type::Decision | Type::Note => true,
            Type::Rule => !file.record.paths().is_empty(),
            Type::Task => false,
        }
}

fn record_words(file: &RecordFile) -> BTreeSet<String> {
    let mut found = words(file.record.name().as_str());
    found.extend(words(file.record.title()));
    found
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| word.chars().count() >= matching::SHORTEST_WORD)
        .map(str::to_lowercase)
        .collect()
}
