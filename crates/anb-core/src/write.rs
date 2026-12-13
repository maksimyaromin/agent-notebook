//! The commands that write a notebook's records over a [`Storage`].
//!
//! A command refuses before it writes: every rule of a binding is checked
//! against the tree first, so that every binding it writes can be checked
//! later.

use crate::binding::{
    BadBinding, Binding, Checksum, GLOB, Item, Lines, Pattern, checksum, escape, locate,
};
use crate::check;
use crate::config::{CloseRecords, Config};
use crate::history::History;
use crate::message::{ConfigDirFailure, Message, Referrer, Titled};
use crate::notebook::{Notebook, Place, Query, RecordFile, Reference};
use crate::record::{Entry, Name, Record, Type, is_tag};
use crate::tree::{Kind, Tree, TreeError, is_text};
use crate::{Storage, StorageError};
use serde::Serialize;
use std::collections::HashSet;
use std::fmt::Write as _;

/// What a command wrote, as a program reads it and the catalog words it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "kebab-case")]
pub enum Reply {
    Added {
        record: Name,
        #[serde(rename = "type")]
        record_type: Type,
        file: String,
        author: String,
        author_from: AuthorSource,
        task: Option<Name>,
        bindings: Vec<Written>,
        /// The record the new one supersedes, now in the archive.
        archived: Option<Name>,
        /// The record was written without a body.
        empty_body: bool,
    },
    Bound {
        record: Name,
        #[serde(flatten)]
        binding: Written,
        replaced: Option<Replaced>,
    },
    Removed {
        record: Name,
        binding: String,
    },
    Logged {
        record: Name,
        entry: Entry,
    },
    Archived {
        record: Name,
        file: String,
        /// The records outside the archive that refer to it.
        referrers: Vec<Name>,
    },
    Restored {
        record: Name,
        file: String,
    },
    Closed {
        record: Name,
        /// The task's file in the archive.
        file: String,
        /// The records that name the task and stay in the working set.
        kept: Vec<Name>,
        /// The records that name the task and moved to the archive with it.
        archived: Vec<Name>,
        /// The task's working files, which the command line measures.
        files: Option<WorkingFiles>,
        /// How many steps of the task are unchecked.
        unchecked: usize,
    },
    Started {
        record: Name,
        file: String,
        assignee: Option<String>,
        /// The branch the task names after the start.
        branch: Option<String>,
        /// Whether the start wrote `branch` into the task.
        branch_written: bool,
        next_step: Option<NextStep>,
    },
    Moved {
        record: Name,
        from: String,
        to: String,
        git: GitChange,
    },
    /// `anb skill` wrote the reference skill into `directory`.
    Wrote {
        directory: String,
    },
    /// `anb update` installed `version`, and the anb that `PATH` finds
    /// first is at `path`. `next` is the refused command to run again,
    /// where the install followed a refused write.
    Installed {
        version: semver::Version,
        path: String,
        next: Option<Vec<String>>,
    },
    /// `anb update` installed nothing: this anb, `version`, meets
    /// `required`, the notebook's `min-version`, or the notebook names
    /// none.
    Unchanged {
        version: semver::Version,
        required: Option<semver::Version>,
    },
    /// `anb setup`: what it found and took, and each file it wrote,
    /// removed or left as it was.
    SetUp {
        /// What it found in the repository and took, each as it was found:
        /// `.claude/`, `.github/workflows/`.
        found: Vec<String>,
        /// It found nothing to install into and was named nothing.
        found_nothing: bool,
        files: Vec<SetupFile>,
        /// `--check`: what it would do, written nowhere.
        check: bool,
    },
    Migrated {
        /// The notebook's directory.
        notebook: String,
        /// The copy of a notebook that is in no git repository, made
        /// before the migration writes.
        copy: Option<String>,
        records: Vec<crate::migrate::Rewrite>,
        /// The settings file the migration writes.
        settings: String,
        /// The version the settings require, where the migration writes
        /// one.
        min_version: Option<semver::Version>,
        /// The fields the settings declare.
        fields: Vec<String>,
        /// The files of 0.10 the migration removes.
        removed: Vec<String>,
        /// The directories the migration leaves with no file, which it
        /// removes.
        directories: Vec<String>,
        /// The files other than records and the settings that it writes.
        files: Vec<crate::migrate::FileText>,
        /// anb's parts installed in the repository that the migration
        /// rewrites as `anb setup` writes them, one row for each file.
        parts: Vec<SetupFile>,
        dry_run: bool,
    },
}

/// A file `anb setup` owns a part of, and what it did to the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetupFile {
    /// From the repository root, or from `~` outside it.
    pub file: String,
    pub action: SetupAction,
    /// The directory a link points at, as the link holds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub facts: Vec<SetupFact>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SetupAction {
    Wrote,
    Removed,
    Linked,
    Unchanged,
    /// What `anb setup --remove` leaves: the notebook, and the link in
    /// the home directory, which every project of the machine loads.
    Kept,
    /// A part setup did not write because the place it goes is not there.
    Skipped,
}

/// What `anb setup` says of a file under its line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "fact", rename_all = "kebab-case")]
pub enum SetupFact {
    /// anb's hook entries, one for each event.
    HookEntries { events: Vec<String> },
    /// A hook file removed whole: anb's entries, one for each event, were
    /// all it held.
    OnlyHookEntries { events: Vec<String> },
    /// The hook entries were written in place of an earlier release's
    /// entry, which ran `command` on `events`.
    EarlierEntryReplaced {
        command: String,
        events: Vec<String>,
    },
    /// The line 0.10 wrote into this instruction file was taken out.
    EarlierLineRemoved,
    /// The instruction block.
    Block,
    /// The file stays as it is: it imports `file`, which holds the block.
    Imports { file: String },
    /// A setting written, with its value as TOML writes it.
    Setting { key: String, value: String },
    /// A setting removed, so that its default applies.
    SettingRemoved { key: String },
    /// `min-version` written as `version`; `was` holds the value it
    /// raised.
    MinVersion {
        version: String,
        was: Option<String>,
    },
    /// The rules behind a link that name no path, which Claude Code loads
    /// in every session; `home` for the link every project on the machine
    /// loads.
    RulesWithoutPaths {
        count: usize,
        characters: usize,
        home: bool,
    },
    /// The rules behind a link that name a path, which Claude Code loads
    /// with the files they name.
    RulesWithPaths { count: usize },
    /// The directory behind a link holds no rule; `personal` for the
    /// directory of this machine's personal rules.
    NoRules { personal: bool },
    /// A line anb owns in the file.
    Line { line: String },
    /// The line the team adds to its pipeline to run the job.
    Include { line: String },
    /// The fields an extended settings file declares.
    FieldsDeclared { fields: Vec<String> },
    /// `directory` is not Claude Code's configuration directory.
    NotClaudeConfigDir {
        directory: String,
        failure: ConfigDirFailure,
    },
    /// `CLAUDE_CONFIG_DIR` is `value`, another directory than the one
    /// anb links into; anb does not follow the variable.
    ConfigDirVariable { value: String },
}

/// The directory of a task's working files under `local/files/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkingFiles {
    pub directory: String,
    pub count: usize,
    pub bytes: u64,
}

/// The first unchecked step of a task, and where it stands among all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NextStep {
    /// From 1.
    pub position: usize,
    pub count: usize,
    pub text: String,
}

/// What git sees of a moved record in the next commit: the shared working
/// set is committed, `local/` and the global notebook never are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum GitChange {
    NewFile,
    DeletedFile,
    Nothing,
}

/// Where `move` puts a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    Shared,
    Local,
    Global,
}

/// A notebook as `move` reads and writes it.
pub struct Opened<'a, S> {
    pub storage: &'a mut S,
    pub notebook: &'a Notebook,
    pub config: &'a Config,
}

/// Where the author of a new record was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuthorSource {
    GitUserName,
    AnbAuthor,
}

/// A binding as a record writes it: the path or the pattern, and the
/// checksum of bound lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Written {
    pub path: String,
    pub checksum: Option<Checksum>,
}

/// What a new binding replaced: a binding of other lines or another path,
/// or the checksum of the same lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Replaced {
    Path(String),
    Checksum(Checksum),
}

/// A record to add, as its author gives it.
#[derive(Debug, Clone)]
pub struct Draft {
    pub record_type: Type,
    pub title: String,
    pub body: String,
    /// The slug of the name, when the title's slug is not wanted.
    pub name: Option<String>,
    pub author: String,
    pub author_from: AuthorSource,
    pub agent: Option<String>,
    /// `YYYY-MM-DD`.
    pub created: String,
    pub task: Option<Name>,
    pub supersedes: Option<Name>,
    pub assignee: Option<String>,
    /// Each binding as a command line gives it.
    pub paths: Vec<String>,
    pub links: Vec<String>,
    pub tags: Vec<String>,
    /// Declared fields with their values.
    pub fields: Vec<(String, String)>,
    /// Whether the record goes under `local/`.
    pub local: bool,
}

/// A command stopped before or while it wrote.
pub type Refusal = Box<Message>;

/// Writes the record `draft` describes into `storage`, the notebook's
/// directory, and moves the record it supersedes to the archive.
///
/// # Errors
/// The message of the first rule the record breaks, and the first error of
/// the tree or the storage.
pub fn add(
    storage: &mut impl Storage,
    notebook: &Notebook,
    tree: &impl Tree,
    config: &Config,
    draft: &Draft,
) -> Result<Reply, Refusal> {
    let name = name(draft, config)?;
    if let Some(file) = notebook.file_of(&name) {
        return Err(Box::new(Message::NameTaken {
            name,
            file: file.to_owned(),
        }));
    }
    if draft.record_type == Type::Task && !draft.paths.is_empty() {
        return Err(Box::new(Message::NoPaths));
    }
    if let Some(task) = &draft.task {
        let found = existing(notebook, task.as_str(), config)?;
        if found.record_type != Type::Task {
            return Err(Box::new(Message::NotATask {
                name: task.clone(),
                record_type: found.record_type,
            }));
        }
    }
    let replaced = draft
        .supersedes
        .as_ref()
        .map(|replaced| writable(notebook, replaced.as_str(), config))
        .transpose()?;
    let settings = notebook.settings_file();
    for (field, _) in &draft.fields {
        declared(config, &settings, field, draft.record_type)?;
    }
    if let Some(tag) = draft.tags.iter().find(|tag| !is_tag(tag)) {
        return Err(Box::new(Message::BadTag { tag: tag.clone() }));
    }
    let bindings = draft
        .paths
        .iter()
        .map(|text| resolve(notebook, tree, draft.record_type, text))
        .collect::<Result<Vec<Binding>, Refusal>>()?;
    let file = record_path(notebook, draft, &name);
    let record = compose(&name, draft, &bindings, config, &settings)
        .map_err(|messages| first(messages, &file))?;
    storage
        .write(storage_path(notebook, &file), &record.print())
        .map_err(|error| unwritable(&error))?;
    if let Some(replaced) = replaced {
        archive_superseded(storage, notebook, replaced)?;
    }
    Ok(Reply::Added {
        record: name,
        record_type: draft.record_type,
        file,
        author: draft.author.clone(),
        author_from: draft.author_from,
        task: draft.task.clone(),
        bindings: bindings.iter().map(written).collect(),
        archived: draft.supersedes.clone(),
        empty_body: draft.body.trim().is_empty(),
    })
}

/// Writes `bindings`, each as a command line gives it, into the `paths`
/// of the record named `name`. A binding replaces the binding `replace`
/// names, else the one failing binding of the record to the same file,
/// else it is added.
///
/// # Errors
/// The message of the first rule a binding breaks, and the first error of
/// the tree or the storage.
pub fn bind(
    opened: &mut Opened<'_, impl Storage>,
    tree: &impl Tree,
    history: &impl History,
    name: &str,
    bindings: &[String],
    replace: Option<&str>,
) -> Result<Vec<Reply>, Refusal> {
    let (notebook, config) = (opened.notebook, opened.config);
    let file = writable(notebook, name, config)?;
    if file.record_type == Type::Task {
        return Err(Box::new(Message::NoPaths));
    }
    let max_items = config.messages.max_items as usize;
    let mut failing: Vec<bool> = check::bindings(notebook, tree, history, file, max_items)
        .map_err(unreadable)?
        .iter()
        .map(Option::is_some)
        .collect();
    let mut items: Vec<Item> = file
        .record
        .paths()
        .iter()
        .map(|(item, _)| item.clone())
        .collect();
    let mut record = file.record.clone();
    let mut replies = Vec::new();
    for (position, text) in bindings.iter().enumerate() {
        let binding = resolve(notebook, tree, file.record_type, text)?;
        let named = replace.filter(|_| position == 0);
        let index = match named {
            Some(replace) => Some(named_item(file, &items, replace)?),
            None => failing_item(file, &items, &failing, &binding)?,
        };
        let item = binding.item();
        let replaced = index.and_then(|index| replacement(&items[index], &item));
        let changed = match index {
            Some(index) => record.set_item("paths", index, &item),
            None => record.add_item("paths", &item),
        };
        changed.map_err(|unplaced| first(unplaced.place(&file.path), &file.path))?;
        match index {
            Some(index) => {
                items[index] = item;
                if let Some(confirmed) = failing.get_mut(index) {
                    *confirmed = false;
                }
            }
            None => items.push(item),
        }
        replies.push(Reply::Bound {
            record: file.record.name().clone(),
            binding: written(&binding),
            replaced,
        });
    }
    opened
        .storage
        .write(storage_path(notebook, &file.path), &record.print())
        .map_err(|error| unwritable(&error))?;
    Ok(replies)
}

/// Removes the binding `binding` names from the record named `name`, and
/// the `paths` field with its last item.
///
/// # Errors
/// [`Message::NoBinding`] when the record has no such binding, and the
/// first error of the storage.
pub fn unbind(
    storage: &mut impl Storage,
    notebook: &Notebook,
    config: &Config,
    name: &str,
    binding: &str,
) -> Result<Reply, Refusal> {
    let file = writable(notebook, name, config)?;
    let items: Vec<Item> = file
        .record
        .paths()
        .iter()
        .map(|(item, _)| item.clone())
        .collect();
    let index = named_item(file, &items, binding)?;
    let mut record = file.record.clone();
    record
        .remove_item("paths", index)
        .map_err(|unplaced| first(unplaced.place(&file.path), &file.path))?;
    storage
        .write(storage_path(notebook, &file.path), &record.print())
        .map_err(|error| unwritable(&error))?;
    Ok(Reply::Removed {
        record: file.record.name().clone(),
        binding: item_text(&items[index]),
    })
}

/// Makes the task `text` names the current task: the reply names it, and
/// the command line records it for the session and the working tree. The
/// task records `branch`, the checked-out branch unless it is the
/// repository's default one, when the settings say so; it is assigned to
/// `person` when it has no assignee.
///
/// # Errors
/// The message of the first reason `text` names no open task.
pub fn start(
    storage: &mut impl Storage,
    notebook: &Notebook,
    config: &Config,
    text: &str,
    branch: Option<&str>,
    person: Option<&str>,
) -> Result<Reply, Refusal> {
    let file = task_named(notebook, text, config)?;
    let mut record = file.record.clone();
    let placed = |unplaced: crate::record::Unplaced| first(unplaced.place(&file.path), &file.path);
    if let (None, Some(person)) = (record.assignee(), person) {
        record.set("assignee", person).map_err(placed)?;
    }
    let branch_written = match branch {
        Some(branch) if config.start.record_branch && record.branch() != Some(branch) => {
            record.set("branch", branch).map_err(placed)?;
            true
        }
        _ => false,
    };
    if record.print() != file.record.print() {
        storage
            .write(storage_path(notebook, &file.path), &record.print())
            .map_err(|error| unwritable(&error))?;
    }
    Ok(Reply::Started {
        record: record.name().clone(),
        file: file.path.clone(),
        assignee: record.assignee().map(str::to_owned),
        branch: record.branch().map(str::to_owned),
        branch_written,
        next_step: next_step(&record),
    })
}

/// Appends `entry` to the log of the task `task` names. Every byte the
/// file held stays as it was.
///
/// # Errors
/// The message of the first reason `task` names no open task, and the
/// first error of the storage.
pub fn log(
    storage: &mut impl Storage,
    notebook: &Notebook,
    config: &Config,
    task: &str,
    entry: &Entry,
) -> Result<Reply, Refusal> {
    let file = open_task(existing(notebook, task, config)?)?;
    let path = storage_path(notebook, &file.path);
    let text = storage.read(path).map_err(|error| unwritable(&error))?;
    storage
        .write(path, &appended(&text, entry))
        .map_err(|error| unwritable(&error))?;
    Ok(Reply::Logged {
        record: file.record.name().clone(),
        entry: entry.clone(),
    })
}

/// `text` with `entry` as its last lines, in the line ending the file
/// is written with. A blank line of the entry's text would end the log
/// there, so it is left out.
fn appended(text: &str, entry: &Entry) -> String {
    let line_end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut appended = text.to_owned();
    if !appended.is_empty() && !appended.ends_with('\n') {
        appended.push_str(line_end);
    }
    let who = match &entry.agent {
        Some(agent) => format!("{}/{agent}", entry.author),
        None => entry.author.clone(),
    };
    let mut lines = entry.text.lines().filter(|line| !line.trim().is_empty());
    let first = lines.next().unwrap_or_default();
    let _ = write!(appended, "- {} {who}: {first}{line_end}", entry.date);
    for line in lines {
        let _ = write!(appended, "  {line}{line_end}");
    }
    appended
}

/// Closes the task `task` names: appends `outcome` to its log, removes
/// its branch, moves it to the archive, and moves the records that name it
/// there too when `records`, else the settings, say so.
///
/// # Errors
/// [`Message::NoOutcome`] when the settings require an outcome and none
/// is given; the message of the first reason `task` names no open task;
/// the first error of the storage.
pub fn close(
    storage: &mut impl Storage,
    notebook: &Notebook,
    config: &Config,
    task: &str,
    outcome: Option<&Entry>,
    records: Option<CloseRecords>,
) -> Result<Reply, Refusal> {
    let file = open_task(existing(notebook, task, config)?)?;
    if outcome.is_none() && config.close.require_outcome {
        return Err(Box::new(Message::NoOutcome));
    }
    let name = file.record.name();
    let mut named_by: Vec<&RecordFile> = Vec::new();
    for referrer in notebook.referrers(name) {
        let live = !referrer.file.place.is_archive();
        if live
            && referrer.reference == Reference::Task
            && !named_by
                .iter()
                .any(|known| known.path == referrer.file.path)
        {
            named_by.push(referrer.file);
        }
    }
    let with_records = records.unwrap_or(config.close.records) == CloseRecords::Archive;
    let moving: Vec<&RecordFile> = if with_records {
        named_by.clone()
    } else {
        Vec::new()
    };
    for moved in std::iter::once(file).chain(moving.iter().copied()) {
        vacant(storage, notebook, moved)?;
    }
    let mut record = file.record.clone();
    record
        .remove("branch")
        .map_err(|unplaced| first(unplaced.place(&file.path), &file.path))?;
    let text = match outcome {
        Some(outcome) => appended(&record.print(), outcome),
        None => record.print(),
    };
    let closed = move_to_archive(storage, notebook, file, &text)?;
    for moved in &moving {
        let text = storage
            .read(storage_path(notebook, &moved.path))
            .map_err(|error| unwritable(&error))?;
        move_to_archive(storage, notebook, moved, &text)?;
    }
    let names = |files: &[&RecordFile]| -> Vec<Name> {
        files
            .iter()
            .map(|file| file.record.name().clone())
            .collect()
    };
    Ok(Reply::Closed {
        record: name.clone(),
        file: closed,
        kept: if with_records {
            Vec::new()
        } else {
            names(&named_by)
        },
        archived: names(&moving),
        files: None,
        unchecked: record.steps().iter().filter(|step| !step.done).count(),
    })
}

/// Moves the records `names` names to the archive, each file unchanged.
/// Nothing moves unless every name names a record outside the archive.
///
/// # Errors
/// The message of the first name that names no such record, and the first
/// error of the storage.
pub fn archive(
    storage: &mut impl Storage,
    notebook: &Notebook,
    config: &Config,
    names: &[String],
) -> Result<Vec<Reply>, Refusal> {
    let mut files: Vec<&RecordFile> = Vec::new();
    for name in names {
        let file = writable(notebook, name, config)?;
        vacant(storage, notebook, file)?;
        if !files.iter().any(|known| known.path == file.path) {
            files.push(file);
        }
    }
    let mut replies = Vec::new();
    for file in files {
        let text = storage
            .read(storage_path(notebook, &file.path))
            .map_err(|error| unwritable(&error))?;
        let moved = move_to_archive(storage, notebook, file, &text)?;
        let mut referrers: Vec<Name> = Vec::new();
        for referrer in notebook.referrers(file.record.name()) {
            let name = referrer.file.record.name();
            if !referrer.file.place.is_archive() && !referrers.contains(name) {
                referrers.push(name.clone());
            }
        }
        replies.push(Reply::Archived {
            record: file.record.name().clone(),
            file: moved,
            referrers,
        });
    }
    Ok(replies)
}

/// Moves the records `names` names from the archive back to the working
/// set, each file unchanged. Nothing moves unless every name names a
/// record in the archive.
///
/// # Errors
/// The message of the first name that names no such record, and the first
/// error of the storage.
pub fn restore(
    storage: &mut impl Storage,
    notebook: &Notebook,
    config: &Config,
    names: &[String],
) -> Result<Vec<Reply>, Refusal> {
    let mut moves: Vec<(&RecordFile, &str, String)> = Vec::new();
    for name in names {
        let file = existing(notebook, name, config)?;
        if !file.place.is_archive() {
            return Err(Box::new(Message::NotArchived {
                name: file.record.name().clone(),
                file: file.path.clone(),
            }));
        }
        let from = storage_path(notebook, &file.path);
        let place = if file.place.is_local() {
            Place::Local
        } else {
            Place::Shared
        };
        let to = moved_path(notebook, file, place);
        if storage.exists(&to).map_err(|error| unwritable(&error))? {
            return Err(Box::new(Message::NameTaken {
                name: file.record.name().clone(),
                file: format!("{}/{to}", notebook.directory()),
            }));
        }
        if !moves.iter().any(|(known, ..)| known.path == file.path) {
            moves.push((file, from, to));
        }
    }
    let mut replies = Vec::new();
    for (file, from, to) in moves {
        storage
            .read(from)
            .and_then(|text| storage.write(&to, &text))
            .and_then(|()| storage.remove(from))
            .map_err(|error| unwritable(&error))?;
        replies.push(Reply::Restored {
            record: file.record.name().clone(),
            file: format!("{}/{to}", notebook.directory()),
        });
    }
    Ok(replies)
}

pub(crate) fn next_step(record: &Record) -> Option<NextStep> {
    let steps = record.steps();
    let position = steps.iter().position(|step| !step.done)?;
    Some(NextStep {
        position: position + 1,
        count: steps.len(),
        text: steps[position].text.clone(),
    })
}

/// The open task `text` names: the task of that name, else the one open
/// task whose name or title has a word that each part of `text` begins.
fn task_named<'a>(
    notebook: &'a Notebook,
    text: &str,
    config: &Config,
) -> Result<&'a RecordFile, Refusal> {
    if let Some(file) = Name::parse(text).ok().and_then(|name| notebook.find(&name)) {
        return open_task(file);
    }
    let query = |places: Vec<Place>| Query {
        places,
        record_type: Some(Type::Task),
        text: text.split_whitespace().map(str::to_owned).collect(),
        ..Query::default()
    };
    let open = notebook.select(&query(vec![Place::Shared, Place::Local]));
    match open[..] {
        [file] => return Ok(file),
        [] => {}
        _ => {
            return Err(Box::new(Message::AmbiguousTask {
                text: text.to_owned(),
                tasks: open
                    .iter()
                    .map(|file| Titled {
                        name: file.record.name().clone(),
                        title: file.record.title().to_owned(),
                    })
                    .collect(),
            }));
        }
    }
    match notebook
        .select(&query(vec![Place::Archive, Place::LocalArchive]))
        .first()
    {
        Some(closed) => open_task(closed),
        None => existing(notebook, text, config),
    }
}

/// `file` when it is a task outside the archive.
fn open_task(file: &RecordFile) -> Result<&RecordFile, Refusal> {
    if file.record_type != Type::Task {
        return Err(Box::new(Message::NotATask {
            name: file.record.name().clone(),
            record_type: file.record_type,
        }));
    }
    if file.place.is_archive() {
        return Err(Box::new(Message::ClosedTask {
            name: file.record.name().clone(),
            file: file.path.clone(),
        }));
    }
    Ok(file)
}

/// Moves the records named `names` to `destination`, each file unchanged.
/// A name is looked up in `project`, then in `global`. The names are
/// checked as one move before anything is written, so a record and the
/// records it refers to move together.
///
/// # Errors
/// The message of the first rule the move breaks, [`Message::NoNotebook`]
/// for a move to the global notebook without one, and the first error of
/// the storage.
pub fn r#move(
    project: &mut Opened<'_, impl Storage>,
    mut global: Option<&mut Opened<'_, impl Storage>>,
    names: &[String],
    destination: Destination,
) -> Result<Vec<Reply>, Refusal> {
    if destination == Destination::Global && global.is_none() {
        return Err(Box::new(Message::NoNotebook {
            directory: "~".to_owned(),
        }));
    }
    let global_side = global
        .as_ref()
        .map(|global| (global.notebook, global.config));
    let notebooks = Notebooks {
        project: (project.notebook, project.config),
        global: global_side,
    };
    let records = notebooks.named(names)?;
    for record in &records {
        notebooks.admit(record, &records, destination)?;
    }
    let mut replies = Vec::new();
    for record in &records {
        let to = destination_path(record.file, destination);
        let from = storage_path(notebooks.notebook(record.global), &record.file.path);
        match (record.global, destination, global.as_mut()) {
            (false, Destination::Global, Some(global)) => {
                transfer(&mut *project.storage, from, &mut *global.storage, &to)?;
            }
            (true, _, Some(global)) => {
                transfer(&mut *global.storage, from, &mut *project.storage, &to)?;
            }
            _ => relocate(&mut *project.storage, from, &to)?,
        }
        let directory = notebooks
            .notebook(destination == Destination::Global)
            .directory();
        replies.push(Reply::Moved {
            record: record.file.record.name().clone(),
            from: record.file.path.clone(),
            to: format!("{directory}/{to}"),
            git: git_change(record, destination),
        });
    }
    Ok(replies)
}

/// A record a move takes, and whether it is in the global notebook.
struct Located<'a> {
    file: &'a RecordFile,
    global: bool,
}

/// The two notebooks a move reads, each with its settings.
struct Notebooks<'a> {
    project: (&'a Notebook, &'a Config),
    global: Option<(&'a Notebook, &'a Config)>,
}

impl<'a> Notebooks<'a> {
    fn notebook(&self, global: bool) -> &'a Notebook {
        match (global, self.global) {
            (true, Some((notebook, _))) => notebook,
            _ => self.project.0,
        }
    }

    fn config(&self, global: bool) -> &'a Config {
        match (global, self.global) {
            (true, Some((_, config))) => config,
            _ => self.project.1,
        }
    }

    /// The records `names` name, each once, outside the archive.
    fn named(&self, names: &[String]) -> Result<Vec<Located<'a>>, Refusal> {
        let mut records: Vec<Located<'a>> = Vec::new();
        for text in names {
            let found = Name::parse(text).ok().and_then(|name| {
                let in_project = self.project.0.find(&name).map(|file| Located {
                    file,
                    global: false,
                });
                in_project.or_else(|| {
                    let (global, _) = self.global?;
                    global
                        .find(&name)
                        .map(|file| Located { file, global: true })
                })
            });
            let Some(record) = found else {
                return Err(Box::new(Message::NoRecord {
                    name: text.clone(),
                    nearest: self.project.0.nearest(text, nearest_names(self.project.1)),
                }));
            };
            if record.file.place.is_archive() {
                return Err(Box::new(Message::Archived {
                    name: record.file.record.name().clone(),
                    file: record.file.path.clone(),
                }));
            }
            let name = record.file.record.name();
            if !records.iter().any(|known| known.file.record.name() == name) {
                records.push(record);
            }
        }
        Ok(records)
    }

    /// Refuses the move of `record` to `destination` when the destination
    /// has its name, or when a reference would break that `check` reports
    /// after the move. The records of `together` move with it.
    fn admit(
        &self,
        record: &Located<'_>,
        together: &[Located<'_>],
        destination: Destination,
    ) -> Result<(), Refusal> {
        let name = record.file.record.name();
        let to_global = destination == Destination::Global;
        let stays = |other: &Name| {
            !together
                .iter()
                .any(|known| known.file.record.name() == other)
        };
        if let Some(file) = self.destination_file(record, destination) {
            return Err(Box::new(Message::NameInDestination {
                name: name.clone(),
                file,
            }));
        }
        match destination {
            Destination::Local => self.committed_referrers(record, &stays)?,
            Destination::Shared => self.local_targets(record, &stays)?,
            Destination::Global => {}
        }
        if record.global != to_global {
            self.left_behind(record, &stays)?;
            self.undeclared(record, to_global)?;
        }
        Ok(())
    }

    /// The file that holds the name of `record` where `destination` would
    /// put it.
    fn destination_file(&self, record: &Located<'_>, destination: Destination) -> Option<String> {
        let to_global = destination == Destination::Global;
        if record.global != to_global {
            let file = self
                .notebook(to_global)
                .file_of(record.file.record.name())?;
            return Some(file.to_owned());
        }
        let here = match destination {
            Destination::Shared => record.file.place == Place::Shared,
            Destination::Local => record.file.place == Place::Local,
            Destination::Global => true,
        };
        here.then(|| record.file.path.clone())
    }

    /// Refuses a move under `local/` of a record that records of the shared
    /// working set refer to.
    fn committed_referrers(
        &self,
        record: &Located<'_>,
        stays: &impl Fn(&Name) -> bool,
    ) -> Result<(), Refusal> {
        let referrers = referrers(self.project.0, record.file.record.name(), |file| {
            file.place == Place::Shared && stays(file.record.name())
        });
        if referrers.is_empty() {
            return Ok(());
        }
        Err(Box::new(Message::CommittedReferrers {
            name: record.file.record.name().clone(),
            referrers,
        }))
    }

    /// Refuses a move to the shared working set of a record that refers to
    /// a record or a path that exists only under `local/`.
    fn local_targets(
        &self,
        record: &Located<'_>,
        stays: &impl Fn(&Name) -> bool,
    ) -> Result<(), Refusal> {
        let project = self.project.0;
        let name = record.file.record.name();
        let targets: Vec<Name> = project
            .targets(record.file)
            .into_iter()
            .filter(|target| {
                target.record.is_some_and(|file| file.place.is_local()) && stays(&target.name)
            })
            .map(|target| target.name)
            .collect();
        if !targets.is_empty() {
            return Err(Box::new(Message::LocalTargets {
                name: name.clone(),
                targets,
            }));
        }
        if let Some((path, _)) = record
            .file
            .local_paths(project.directory())
            .into_iter()
            .next()
        {
            return Err(Box::new(Message::LocalPath {
                name: name.clone(),
                path,
            }));
        }
        Ok(())
    }

    /// Refuses a move into or out of the global notebook that takes paths of
    /// this repository along, or leaves a reference across the two notebooks.
    fn left_behind(
        &self,
        record: &Located<'_>,
        stays: &impl Fn(&Name) -> bool,
    ) -> Result<(), Refusal> {
        let name = record.file.record.name();
        let paths: Vec<String> = record
            .file
            .record
            .paths()
            .iter()
            .map(|(item, _)| item_text(item))
            .collect();
        if !paths.is_empty() {
            return Err(Box::new(Message::BoundToPaths {
                name: name.clone(),
                paths,
            }));
        }
        let source = self.notebook(record.global);
        let targets: Vec<Name> = source
            .targets(record.file)
            .into_iter()
            .filter(|target| target.record.is_some() && stays(&target.name))
            .map(|target| target.name)
            .collect();
        if !targets.is_empty() {
            return Err(Box::new(Message::TargetsLeftBehind {
                name: name.clone(),
                targets,
                global: record.global,
            }));
        }
        let referrers = referrers(source, name, |file| {
            !file.place.is_archive() && stays(file.record.name())
        });
        if !referrers.is_empty() {
            return Err(Box::new(Message::ReferrersLeftBehind {
                name: name.clone(),
                referrers,
                global: record.global,
            }));
        }
        Ok(())
    }

    /// Refuses a move into or out of the global notebook of a record with a
    /// field the settings of its destination do not declare for its type.
    fn undeclared(&self, record: &Located<'_>, to_global: bool) -> Result<(), Refusal> {
        let config = self.config(to_global);
        let settings = self.notebook(to_global).settings_file();
        let record_type = record.file.record_type;
        for (field, _) in record.file.record.declared_fields() {
            declared(config, &settings, field, record_type)?;
        }
        Ok(())
    }
}

/// The records of `notebook` that `counts` and that refer to `name`, each
/// once with the first way it refers to it.
fn referrers(
    notebook: &Notebook,
    name: &Name,
    counts: impl Fn(&RecordFile) -> bool,
) -> Vec<Referrer> {
    let mut found: Vec<Referrer> = Vec::new();
    for referrer in notebook.referrers(name) {
        let record = referrer.file.record.name();
        if counts(referrer.file) && !found.iter().any(|known| &known.record == record) {
            found.push(Referrer {
                record: record.clone(),
                reference: referrer.reference,
            });
        }
    }
    found
}

/// The path in its notebook that `destination` gives the file of `file`.
fn destination_path(file: &RecordFile, destination: Destination) -> String {
    let local = if destination == Destination::Local {
        "local/"
    } else {
        ""
    };
    format!(
        "{local}{}/{}.md",
        crate::notebook::type_directory(file.record_type),
        file.record.name()
    )
}

fn git_change(record: &Located<'_>, destination: Destination) -> GitChange {
    let from_shared = !record.global && record.file.place == Place::Shared;
    match (from_shared, destination == Destination::Shared) {
        (false, true) => GitChange::NewFile,
        (true, false) => GitChange::DeletedFile,
        _ => GitChange::Nothing,
    }
}

fn relocate(storage: &mut impl Storage, from: &str, to: &str) -> Result<(), Refusal> {
    let moved = storage
        .read(from)
        .and_then(|text| storage.write(to, &text))
        .and_then(|()| storage.remove(from));
    moved.map_err(|error| unwritable(&error))
}

/// Moves a file from one notebook to another: written in the second before
/// it is removed from the first, so a failure leaves the record readable.
fn transfer(
    source: &mut impl Storage,
    from: &str,
    destination: &mut impl Storage,
    to: &str,
) -> Result<(), Refusal> {
    let moved = source
        .read(from)
        .and_then(|text| destination.write(to, &text))
        .and_then(|()| source.remove(from));
    moved.map_err(|error| unwritable(&error))
}

/// The record named `text`, wherever it is filed.
///
/// # Errors
/// [`Message::NoRecord`] with the names nearest `text`, as many as
/// `config` offers, when no record has it.
pub fn existing<'a>(
    notebook: &'a Notebook,
    text: &str,
    config: &Config,
) -> Result<&'a RecordFile, Refusal> {
    Name::parse(text)
        .ok()
        .and_then(|name| notebook.find(&name))
        .ok_or_else(|| {
            Box::new(Message::NoRecord {
                name: text.to_owned(),
                nearest: notebook.nearest(text, nearest_names(config)),
            })
        })
}

fn nearest_names(config: &Config) -> usize {
    config.messages.max_nearest_names as usize
}

/// The record named `text` outside the archive.
fn writable<'a>(
    notebook: &'a Notebook,
    text: &str,
    config: &Config,
) -> Result<&'a RecordFile, Refusal> {
    let file = existing(notebook, text, config)?;
    if file.place.is_archive() {
        return Err(Box::new(Message::Archived {
            name: file.record.name().clone(),
            file: file.path.clone(),
        }));
    }
    Ok(file)
}

/// The binding a command line gives, under the rules a binding must meet
/// to be checked later.
fn resolve(
    notebook: &Notebook,
    tree: &impl Tree,
    record_type: Type,
    text: &str,
) -> Result<Binding, Refusal> {
    if text.contains("://") {
        return Err(not_a_binding(text, BadBinding::Url));
    }
    let (path, fragment) = match text.rsplit_once("#L") {
        Some((path, fragment)) if fragment.starts_with(|first: char| first.is_ascii_digit()) => {
            (path, Some(fragment))
        }
        _ => (text, None),
    };
    let path = inside(notebook, text, path)?;
    let Some(fragment) = fragment else {
        return pattern(tree, text, path);
    };
    if record_type == Type::Rule {
        return Err(Box::new(Message::LinesOnRule {
            binding: text.to_owned(),
        }));
    }
    let lines =
        Lines::read(fragment).ok_or_else(|| not_a_binding(text, BadBinding::NotABinding))?;
    bound_lines(tree, path, lines)
}

/// `path` relative to the repository root, without a leading `./`.
///
/// # Errors
/// [`Message::Outside`] for a path outside the repository or inside the
/// notebook's directory.
fn inside<'a>(notebook: &Notebook, text: &str, path: &'a str) -> Result<&'a str, Refusal> {
    let path = path.strip_prefix("./").unwrap_or(path);
    let outside = path.starts_with('/') || path.split('/').any(|part| part == "..");
    if outside {
        return Err(Box::new(Message::Outside {
            path: text.to_owned(),
            notebook: None,
        }));
    }
    let directory = notebook.directory();
    if path == directory || path.starts_with(&format!("{directory}/")) {
        return Err(Box::new(Message::Outside {
            path: text.to_owned(),
            notebook: Some(format!("{directory}/")),
        }));
    }
    Ok(path)
}

/// The pattern of a path or a pattern: a directory is written with `/**`,
/// and a file or a directory whose path holds glob characters is written
/// escaped, so that the pattern matches it.
fn pattern(tree: &impl Tree, text: &str, path: &str) -> Result<Binding, Refusal> {
    let path = match path.strip_suffix('/') {
        Some(directory) if !directory.is_empty() => directory,
        _ => path,
    };
    let written = match tree.kind(path) {
        Kind::File => escape(path),
        Kind::Directory => format!("{}/**", escape(path)),
        Kind::Missing if !is_glob(path) => {
            return Err(Box::new(Message::NoPath {
                path: path.to_owned(),
            }));
        }
        Kind::Missing => path.to_owned(),
    };
    let pattern = Pattern::parse(&written).map_err(|problem| not_a_binding(text, problem))?;
    let files = tree.files().map_err(unreadable)?;
    if !files.iter().any(|file| pattern.matches(file)) {
        return Err(Box::new(Message::NoMatch { pattern: written }));
    }
    Ok(Binding::Pattern(pattern))
}

fn is_glob(path: &str) -> bool {
    path.contains(GLOB)
}

/// The binding of `lines` of the file at `path`, trimmed to its first and
/// last lines with text.
fn bound_lines(tree: &impl Tree, path: &str, lines: Lines) -> Result<Binding, Refusal> {
    let text = match tree.read(path) {
        Ok(text) => text,
        Err(TreeError::NotFound { .. }) => {
            return Err(Box::new(Message::NoPath {
                path: path.to_owned(),
            }));
        }
        Err(error) => return Err(unreadable(error)),
    };
    if !is_text(&text) {
        return Err(Box::new(Message::NotText {
            path: path.to_owned(),
        }));
    }
    let file: Vec<&[u8]> = file_lines(&text);
    if lines.last() > file.len() {
        return Err(Box::new(Message::BadRange {
            path: path.to_owned(),
            lines_in_file: file.len(),
            lines,
        }));
    }
    let blank = |number: &usize| {
        file[number - 1]
            .iter()
            .all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
    };
    let mut numbers = lines.first()..=lines.last();
    let (Some(first), Some(last)) = (
        numbers.clone().find(|number| !blank(number)),
        numbers.rfind(|number| !blank(number)),
    ) else {
        return Err(Box::new(Message::BlankRange {
            path: path.to_owned(),
            lines,
        }));
    };
    let lines = Lines::new(first, last).expect("the first line with text is not after the last");
    let checksum = checksum(&text, lines).expect("a trimmed range inside the file has a checksum");
    let count = locate(&text, last - first + 1, &HashSet::from([checksum])).len();
    if count > 1 {
        return Err(Box::new(Message::AmbiguousLines {
            path: path.to_owned(),
            lines,
            count,
        }));
    }
    Ok(Binding::Lines {
        path: path.to_owned(),
        lines,
        checksum,
    })
}

/// The lines of a file; a line end after the last line opens no further line.
fn file_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = text.split(|byte| *byte == b'\n').collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

/// The index of the item that `replace` names: the item written exactly
/// so, else the one item of that path.
fn named_item(file: &RecordFile, items: &[Item], replace: &str) -> Result<usize, Refusal> {
    if let Some(index) = items.iter().position(|item| item_text(item) == replace) {
        return Ok(index);
    }
    let of_path: Vec<usize> = (0..items.len())
        .filter(|index| item_path(&items[*index]) == replace)
        .collect();
    match of_path[..] {
        [index] => Ok(index),
        [] => Err(Box::new(Message::NoBinding {
            record: file.record.name().clone(),
            binding: replace.to_owned(),
            bindings: items.iter().map(item_text).collect(),
        })),
        _ => Err(Box::new(Message::AmbiguousBinding {
            record: file.record.name().clone(),
            path: replace.to_owned(),
            bindings: of_path
                .iter()
                .map(|index| item_text(&items[*index]))
                .collect(),
            failing: false,
        })),
    }
}

/// The index of the item a new binding replaces without `--replace`: the
/// one failing item of the same file, else an item written exactly as the
/// new one; `None` adds the binding.
fn failing_item(
    file: &RecordFile,
    items: &[Item],
    failing: &[bool],
    binding: &Binding,
) -> Result<Option<usize>, Refusal> {
    let new = binding.item();
    let path = item_path(&new);
    let same_file: Vec<usize> = (0..items.len())
        .filter(|index| failing.get(*index) == Some(&true) && item_path(&items[*index]) == path)
        .collect();
    match same_file[..] {
        [index] => Ok(Some(index)),
        [] => Ok(items
            .iter()
            .position(|item| item_text(item) == item_text(&new))),
        _ => Err(Box::new(Message::AmbiguousBinding {
            record: file.record.name().clone(),
            path,
            bindings: same_file
                .iter()
                .map(|index| item_text(&items[*index]))
                .collect(),
            failing: true,
        })),
    }
}

/// What the reply says `new` replaced in `old`: its path with its lines
/// when they differ, else the checksum when it differs.
fn replacement(old: &Item, new: &Item) -> Option<Replaced> {
    if item_text(old) != item_text(new) {
        return Some(Replaced::Path(item_text(old)));
    }
    let checksum = |item: &Item| match Binding::parse(item) {
        Ok(Binding::Lines { checksum, .. }) => Some(checksum),
        _ => None,
    };
    match (checksum(old), checksum(new)) {
        (Some(old), Some(new)) if old != new => Some(Replaced::Checksum(old)),
        _ => None,
    }
}

/// What an item names: the string, or the `path` of a mapping with its lines.
fn item_text(item: &Item) -> String {
    match item {
        Item::String(text) => text.clone(),
        Item::Mapping(entries) => entries
            .iter()
            .find(|(key, _)| key == "path")
            .map(|(_, path)| path.clone())
            .unwrap_or_default(),
    }
}

/// The path an item names, without its lines.
fn item_path(item: &Item) -> String {
    let text = item_text(item);
    match text.rsplit_once("#L") {
        Some((path, _)) => path.to_owned(),
        None => text,
    }
}

fn written(binding: &Binding) -> Written {
    match binding {
        Binding::Pattern(pattern) => Written {
            path: pattern.as_str().to_owned(),
            checksum: None,
        },
        Binding::Lines {
            path,
            lines,
            checksum,
        } => Written {
            path: format!("{path}{}", lines.fragment()),
            checksum: Some(*checksum),
        },
    }
}

/// The name of the new record: its type and the slug of `--name` or of
/// the title.
fn name(draft: &Draft, config: &Config) -> Result<Name, Refusal> {
    let slug = match &draft.name {
        Some(name) => name.clone(),
        None => slug(&draft.title, config.add.slug_max_bytes as usize),
    };
    Name::parse(&format!("{}.{slug}", draft.record_type.word())).map_err(|_| {
        Box::new(Message::NoSlug {
            text: draft.name.clone().unwrap_or_else(|| draft.title.clone()),
        })
    })
}

/// The slug of a title: ASCII letters and digits lowercased, every other
/// run one hyphen, cut at the last word that fits in `max_bytes`. An
/// apostrophe belongs to its word.
fn slug(title: &str, max_bytes: usize) -> String {
    let mut slug = String::new();
    for character in title
        .chars()
        .filter(|character| !matches!(character, '\'' | '’'))
    {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.len() <= max_bytes {
        return slug.to_owned();
    }
    match slug[..=max_bytes].rfind('-') {
        Some(boundary) => slug[..boundary].to_owned(),
        None => slug[..max_bytes].to_owned(),
    }
}

/// The field `field` as `config`, read from the file `settings`, declares
/// it for `record_type`.
fn declared(
    config: &Config,
    settings: &str,
    field: &str,
    record_type: Type,
) -> Result<(), Refusal> {
    let on_type = |declaration: &crate::config::DeclaredField| {
        declaration.on.iter().any(|word| word == record_type.word())
    };
    if config.fields.get(field).is_some_and(on_type) {
        return Ok(());
    }
    Err(Box::new(Message::UndeclaredField {
        field: field.to_owned(),
        settings: settings.to_owned(),
        record_type,
        declared: config
            .fields
            .iter()
            .filter(|(_, declaration)| on_type(declaration))
            .map(|(name, _)| name.clone())
            .collect(),
    }))
}

/// The record of `draft`, every field in its place. A field that its type
/// may not carry or a value its declaration in `settings` does not take is
/// reported in the record's file.
fn compose(
    name: &Name,
    draft: &Draft,
    bindings: &[Binding],
    config: &Config,
    settings: &str,
) -> Result<Record, Vec<Message>> {
    let unplaced = |unplaced: crate::record::Unplaced| unplaced.place("");
    let mut body = draft.body.clone();
    if !body.is_empty() && !body.ends_with('\n') {
        body.push('\n');
    }
    let mut record = Record::new(
        name.clone(),
        &draft.title,
        &draft.author,
        &draft.created,
        &body,
    )
    .map_err(unplaced)?;
    let scalars = [
        ("agent", draft.agent.clone()),
        ("assignee", draft.assignee.clone()),
        ("task", draft.task.as_ref().map(ToString::to_string)),
        (
            "supersedes",
            draft.supersedes.as_ref().map(ToString::to_string),
        ),
        (
            "tags",
            (!draft.tags.is_empty()).then(|| draft.tags.join(", ")),
        ),
    ];
    for (key, value) in scalars {
        if let Some(value) = value {
            record.set(key, &value).map_err(unplaced)?;
        }
    }
    for (field, value) in &draft.fields {
        record.set(field, value).map_err(unplaced)?;
    }
    let items: Vec<Item> = bindings.iter().map(Binding::item).collect();
    if !items.is_empty() {
        record.set_items("paths", &items).map_err(unplaced)?;
    }
    let links: Vec<Item> = draft.links.iter().cloned().map(Item::String).collect();
    if !links.is_empty() {
        record.set_items("links", &links).map_err(unplaced)?;
    }
    let misplaced = misplaced(&record, draft.record_type, config, settings);
    if misplaced.is_empty() {
        Ok(record)
    } else {
        Err(misplaced)
    }
}

/// The fields of a new record that its type may not carry, and the declared
/// values out of their declaration in `settings`.
fn misplaced(record: &Record, record_type: Type, config: &Config, settings: &str) -> Vec<Message> {
    let mut messages = Vec::new();
    let for_task = [("supersedes", false), ("assignee", true)];
    for (key, task_only) in for_task {
        if let Some(at) = record.value_at(key)
            && (record_type == Type::Task) != task_only
        {
            messages.push(Message::MisplacedField {
                record: record.name().clone(),
                at: at.in_file(""),
                field: key.to_owned(),
                record_type,
                declared_on: None,
            });
        }
    }
    for (key, value) in record.declared_fields() {
        let values = config
            .fields
            .get(key)
            .and_then(|declaration| declaration.values.as_ref());
        if let (Some(values), Some(at)) = (values, record.value_at(key))
            && !values.iter().any(|allowed| allowed == value)
        {
            messages.push(Message::BadValue {
                record: record.name().clone(),
                at: at.in_file(""),
                field: key.to_owned(),
                value: value.to_owned(),
                form: crate::message::Form::OneOf,
                values: values.clone(),
                settings: Some(settings.to_owned()),
            });
        }
    }
    messages
}

/// The first of `messages`, naming `file` where it names the record's file.
fn first(messages: Vec<Message>, file: &str) -> Refusal {
    let Some(mut message) = messages.into_iter().next() else {
        return Box::new(Message::Unwritable {
            path: file.to_owned(),
            detail: String::new(),
        });
    };
    match &mut message {
        Message::BadFrontmatter { at, .. }
        | Message::BadValue { at, .. }
        | Message::UnknownField { at, .. }
        | Message::MisplacedField { at, .. } => file.clone_into(&mut at.file),
        Message::NoFrontmatter { file: unknown, .. }
        | Message::MissingField { file: unknown, .. } => file.clone_into(unknown),
        _ => {}
    }
    Box::new(message)
}

/// The file of the new record from the repository root.
fn record_path(notebook: &Notebook, draft: &Draft, name: &Name) -> String {
    let local = if draft.local { "local/" } else { "" };
    format!(
        "{}/{local}{}/{name}.md",
        notebook.directory(),
        crate::notebook::type_directory(draft.record_type)
    )
}

/// The path of a file inside the notebook's directory.
fn storage_path<'a>(notebook: &Notebook, file: &'a str) -> &'a str {
    file.strip_prefix(notebook.directory())
        .and_then(|path| path.strip_prefix('/'))
        .unwrap_or(file)
}

/// Moves a record's file, unchanged, to the same directory under `archive/`.
fn archive_superseded(
    storage: &mut impl Storage,
    notebook: &Notebook,
    file: &RecordFile,
) -> Result<(), Refusal> {
    vacant(storage, notebook, file)?;
    let text = storage
        .read(storage_path(notebook, &file.path))
        .map_err(|error| unwritable(&error))?;
    move_to_archive(storage, notebook, file, &text).map(|_| ())
}

/// The path in the notebook a record's file has in the archive: under
/// `local/archive/` when it is under `local/`, else under `archive/`.
fn archive_path(notebook: &Notebook, file: &RecordFile) -> String {
    let archive = if file.place.is_local() {
        Place::LocalArchive
    } else {
        Place::Archive
    };
    moved_path(notebook, file, archive)
}

/// The path in the notebook `file` has once it is moved to `place`.
fn moved_path(notebook: &Notebook, file: &RecordFile, place: Place) -> String {
    let from = storage_path(notebook, &file.path);
    let within = from.strip_prefix(file.place.prefix()).unwrap_or(from);
    format!("{}{within}", place.prefix())
}

/// Refuses to move `file` to the archive over a file already there.
fn vacant(storage: &impl Storage, notebook: &Notebook, file: &RecordFile) -> Result<(), Refusal> {
    let to = archive_path(notebook, file);
    match storage.exists(&to) {
        Ok(false) => Ok(()),
        Ok(true) => Err(Box::new(Message::NameTaken {
            name: file.record.name().clone(),
            file: format!("{}/{to}", notebook.directory()),
        })),
        Err(error) => Err(unwritable(&error)),
    }
}

/// Writes `text` as `file`'s file in the archive and removes the file
/// it had; returns the new file from the repository root.
fn move_to_archive(
    storage: &mut impl Storage,
    notebook: &Notebook,
    file: &RecordFile,
    text: &str,
) -> Result<String, Refusal> {
    let to = archive_path(notebook, file);
    storage
        .write(&to, text)
        .and_then(|()| storage.remove(storage_path(notebook, &file.path)))
        .map_err(|error| unwritable(&error))?;
    Ok(format!("{}/{to}", notebook.directory()))
}

fn not_a_binding(text: &str, problem: BadBinding) -> Refusal {
    Box::new(Message::NotABinding {
        binding: text.to_owned(),
        problem,
    })
}

fn unreadable(error: TreeError) -> Refusal {
    let (path, detail) = match error {
        TreeError::NotFound { path } => (path, "not found".to_owned()),
        TreeError::Io { path, detail } => (path, detail),
        TreeError::Unlisted { detail } => (".".to_owned(), detail.unwrap_or_default()),
    };
    Box::new(Message::Unreadable { path, detail })
}

fn unwritable(error: &StorageError) -> Refusal {
    let (path, detail) = match error {
        StorageError::NotFound { path } => (path.clone(), "not found".to_owned()),
        StorageError::NotUtf8 { path } => (path.clone(), "not UTF-8".to_owned()),
        StorageError::Io { path, detail } => (path.clone(), detail.clone()),
    };
    Box::new(Message::Unwritable { path, detail })
}
