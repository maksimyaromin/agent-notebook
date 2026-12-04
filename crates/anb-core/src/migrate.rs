//! Migration of a format 1 notebook to format 2: the file every format 1
//! record becomes, the settings that declare the fields format 2 does not
//! build in, and the files of a 0.10 run that have no successor.
//!
//! A file is format 1 when its frontmatter has an `id`. A run that
//! stopped half way is finished by running it again: the files it already
//! rewrote are format 2, and they lend their fields to the declarations.

use crate::binding::Item;
use crate::config::{DeclaredField, FORMAT, MIN_VERSION};
use crate::format1::{FindingCode, RecordFile};
use crate::notebook::{Place, type_directory};
use crate::record::{BUILT_IN_FIELDS, FieldValue, Name, Type, compose};
use crate::tree::{Kind, Tree};
use crate::write::Reply;
use crate::{Storage, StorageError};
use semver::Version;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The settings file of format 1, which keeps one line after a migration
/// so that a 0.10 binary reports the notebook as another version's.
const FORMAT_1_SETTINGS: &str = "config";
const SETTINGS: &str = "config.toml";
const GITIGNORE: &str = ".gitignore";

/// The directories of 0.10's sessions and migration journals, which a
/// migration empties; the files are its to remove, the directories the
/// host's.
pub const FORMAT_1_DIRECTORIES: [&str; 2] = [".sessions.tmp", ".migrations.tmp"];

/// The lines of 0.10's `.gitignore`, which name files no format 2 run
/// leaves.
const FORMAT_1_IGNORED: [&str; 3] = [
    "# A run's leavings, not the project's history.",
    ".lock",
    "*.tmp",
];

/// What a migration writes and removes, read before anything is written.
#[derive(Debug, Clone)]
pub struct Plan {
    /// Every format 1 record, the project's first, then the personal ones.
    pub rewrites: Vec<Rewrite>,
    /// The fields `config.toml` declares, in the order it declares them.
    pub fields: Vec<(String, DeclaredField)>,
    /// The files a 0.10 run left in the notebook.
    pub removed: Vec<String>,
    /// The directories of the notebook that hold no file once the records
    /// have moved and the files of 0.10 are removed.
    pub directories: Vec<String>,
    /// The same of the store of personal records.
    pub personal_directories: Vec<String>,
    /// The text of each rewrite's file, in the order of `rewrites`.
    texts: Vec<String>,
    gitignore: String,
    min_version: Option<Version>,
}

/// One format 1 record file and the format 2 file it becomes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rewrite {
    pub record: Name,
    #[serde(rename = "type")]
    pub record_type: Type,
    pub place: Place,
    /// The file in its notebook: the project's, or for a record under
    /// `local/` the store of personal records 0.10 kept for the project.
    pub from: String,
    /// The file in the project's notebook.
    pub to: String,
    pub changes: Vec<FieldChange>,
}

/// What became of one field of a format 1 record. A field that keeps its
/// name and its value is no change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "change", rename_all = "kebab-case")]
pub enum FieldChange {
    /// Nothing in format 2 takes the value, or the directory, the file name
    /// or another field says it.
    Dropped {
        field: String,
        value: String,
    },
    Renamed {
        field: String,
        to: String,
    },
    Tagged {
        field: String,
        tag: String,
    },
    /// The target becomes an item of `links`.
    Linked {
        field: String,
        target: String,
    },
    /// The path becomes a binding in `paths`.
    Bound {
        field: String,
        binding: String,
    },
}

impl FieldChange {
    /// Whether the mapping makes this change to the field in every record
    /// that has it, whatever the value, so that the change says nothing
    /// about the record. A `state` is dropped only where the directory or
    /// an assignee says it, and kept otherwise.
    #[must_use]
    pub fn is_uniform(&self) -> bool {
        match self {
            Self::Dropped { field, .. } => {
                ["id", "type", "state", "updated", "superseded-by"].contains(&field.as_str())
            }
            Self::Renamed { field, .. } => ["by", "via", "taken-by"].contains(&field.as_str()),
            Self::Linked { field, .. } => ["link", "resolved-by"].contains(&field.as_str()),
            Self::Tagged { .. } | Self::Bound { .. } => false,
        }
    }
}

/// A file other than a record that a migration writes, with its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileText {
    pub path: String,
    pub text: String,
}

/// Reads every format 1 record of `notebook` and of `personal`, the
/// store of personal records 0.10 kept for the project, and what each
/// becomes. A code link becomes a binding to every file under it when
/// `tree` holds a directory at its path.
///
/// # Errors
/// The first error of a listing or a read.
pub fn plan(
    notebook: &impl Storage,
    personal: Option<&dyn Storage>,
    tree: &dyn Tree,
) -> Result<Plan, StorageError> {
    let mut rewritten = read_rewrites(notebook, false, tree)?;
    if let Some(personal) = personal {
        rewritten.extend(read_rewrites(personal, true, tree)?);
    }
    let mut carried: BTreeMap<String, Vec<Type>> = BTreeMap::new();
    for (rewrite, text) in &rewritten {
        carry(&mut carried, text, rewrite.record_type);
    }
    let (rewrites, texts): (Vec<Rewrite>, _) = rewritten.into_iter().unzip();
    carry_format_2(notebook, &mut carried)?;
    let fields = declarations(carried);
    let removed = leavings(notebook)?;
    let moved = rewrites
        .iter()
        .filter(|rewrite| !rewrite.place.is_local() && rewrite.from != rewrite.to)
        .map(|rewrite| rewrite.from.as_str());
    let written = rewrites.iter().map(|rewrite| rewrite.to.as_str());
    let directories = directories_left_empty(
        notebook,
        moved.chain(removed.iter().map(String::as_str)),
        written,
    )?;
    let personal_directories = match personal {
        Some(personal) => directories_left_empty(
            personal,
            rewrites
                .iter()
                .filter(|rewrite| rewrite.place.is_local())
                .map(|rewrite| rewrite.from.as_str()),
            std::iter::empty(),
        )?,
        None => Vec::new(),
    };
    Ok(Plan {
        rewrites,
        texts,
        fields,
        min_version: None,
        removed,
        directories,
        personal_directories,
        gitignore: gitignore(notebook)?,
    })
}

/// Writes what `plan` read: the line of the format 1 settings first, the
/// records, the removals, and `config.toml` last, so that a notebook
/// whose settings name format 2 has finished its migration.
///
/// # Errors
/// The first error of a write or a removal.
pub fn apply(
    notebook: &mut impl Storage,
    mut personal: Option<&mut dyn Storage>,
    plan: &Plan,
) -> Result<(), StorageError> {
    notebook.write(FORMAT_1_SETTINGS, &format_1_settings())?;
    for (rewrite, text) in plan.rewrites.iter().zip(&plan.texts) {
        notebook.write(&rewrite.to, text)?;
        if rewrite.place.is_local() {
            if let Some(personal) = personal.as_deref_mut() {
                remove(personal, &rewrite.from)?;
            }
        } else if rewrite.from != rewrite.to {
            remove(notebook, &rewrite.from)?;
        }
    }
    for path in &plan.removed {
        remove(notebook, path)?;
    }
    notebook.write(GITIGNORE, &plan.gitignore)?;
    notebook.write(SETTINGS, &settings(&plan.fields, plan.min_version.as_ref()))
}

fn format_1_settings() -> String {
    format!("format: {FORMAT}\n")
}

/// Whether a migration of the notebook began: the format 1 settings name
/// format 2, the first line `apply` writes. The line stays after the run
/// ends, so a notebook whose `config.toml` names no format yet holds the
/// changes of a run that stopped.
///
/// # Errors
/// The error of reading the file, other than its absence.
pub fn begun(notebook: &impl Storage) -> Result<bool, StorageError> {
    match notebook.read(FORMAT_1_SETTINGS) {
        Ok(text) => Ok(text
            .lines()
            .any(|line| line.trim() == format!("format: {FORMAT}"))),
        Err(StorageError::NotFound { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}

/// The journals of 0.10 migrations that did not finish: a journal holds
/// the original files of a migration, and 0.10 marks the one that ended
/// with a `.done` file beside it. Its originals are the only copy of what
/// the files said before that migration began.
///
/// # Errors
/// The first error of a listing or a read.
pub fn unfinished(notebook: &impl Storage) -> Result<Vec<String>, StorageError> {
    let mut journals = Vec::new();
    for path in notebook.list(FORMAT_1_DIRECTORIES[1])? {
        let journal = std::path::Path::new(&path)
            .extension()
            .is_some_and(|extension| extension == "json");
        if journal && !notebook.exists(&format!("{path}.done"))? {
            journals.push(path);
        }
    }
    Ok(journals)
}

impl Plan {
    /// The plan with `min-version` written into `config.toml` as
    /// `version`.
    #[must_use]
    pub fn requiring(self, version: Version) -> Self {
        Plan {
            min_version: Some(version),
            ..self
        }
    }

    /// The reply of `anb migrate` for the notebook in `directory`, a path
    /// from the repository root, the personal records 0.10 kept in
    /// `personal`, and `copy`, the copy made of a notebook git cannot
    /// restore.
    #[must_use]
    pub fn reply(
        &self,
        directory: &str,
        personal: &str,
        copy: Option<&str>,
        dry_run: bool,
    ) -> Reply {
        let rewrites = self
            .rewrites
            .iter()
            .map(|rewrite| Rewrite {
                from: if rewrite.place.is_local() {
                    format!("{personal}/{}", rewrite.from)
                } else {
                    format!("{directory}/{}", rewrite.from)
                },
                to: format!("{directory}/{}", rewrite.to),
                ..rewrite.clone()
            })
            .collect();
        Reply::Migrated {
            notebook: directory.to_owned(),
            copy: copy.map(str::to_owned),
            records: rewrites,
            settings: format!("{directory}/{SETTINGS}"),
            min_version: self.min_version.clone(),
            fields: self.fields.iter().map(|(name, _)| name.clone()).collect(),
            removed: self
                .removed
                .iter()
                .map(|path| format!("{directory}/{path}"))
                .collect(),
            directories: self
                .directories
                .iter()
                .map(|path| format!("{directory}/{path}"))
                .chain(
                    self.personal_directories
                        .iter()
                        .map(|path| format!("{personal}/{path}")),
                )
                .collect(),
            files: vec![
                FileText {
                    path: format!("{directory}/{FORMAT_1_SETTINGS}"),
                    text: format_1_settings(),
                },
                FileText {
                    path: format!("{directory}/{GITIGNORE}"),
                    text: self.gitignore.clone(),
                },
            ],
            dry_run,
        }
    }
}

/// The four types of format 1, each named by its word.
const FORMAT_1_TYPES: [&str; 4] = ["task", "decision", "note", "question"];

fn read_rewrites(
    storage: &dyn Storage,
    personal: bool,
    tree: &dyn Tree,
) -> Result<Vec<(Rewrite, String)>, StorageError> {
    let mut rewrites = Vec::new();
    for archived in [false, true] {
        for word in FORMAT_1_TYPES {
            let shelf = format!("{}{word}s", if archived { "archive/" } else { "" });
            for path in storage.list(&shelf)? {
                let text = match storage.read(&path) {
                    Ok(text) => text,
                    Err(StorageError::NotUtf8 { .. }) => continue,
                    Err(error) => return Err(error),
                };
                let source = Source {
                    path: &path,
                    text: &text,
                    word,
                    archived,
                    personal,
                };
                rewrites.extend(source.rewrite(tree));
            }
        }
    }
    Ok(rewrites)
}

/// A format 1 file as its notebook files it.
struct Source<'a> {
    path: &'a str,
    text: &'a str,
    /// The word of the type the directory files it under.
    word: &'a str,
    archived: bool,
    personal: bool,
}

impl Source<'_> {
    /// The move of this file and the text it becomes, when it is a format
    /// 1 record whose fields can be read: a frontmatter with an `id`,
    /// closed by its fence.
    fn rewrite(&self, tree: &dyn Tree) -> Option<(Rewrite, String)> {
        let file = RecordFile::parse(self.text);
        file.field("id")?;
        let unread = file.findings().iter().any(|finding| {
            matches!(
                finding.code,
                FindingCode::NoEnvelope | FindingCode::UnclosedEnvelope
            )
        });
        if unread {
            return None;
        }
        let file_name = self.path.rsplit('/').next()?;
        let record = Name::parse(file_name.strip_suffix(".md")?).ok()?;
        let word = file
            .field("type")
            .filter(|word| FORMAT_1_TYPES.contains(word))
            .unwrap_or(self.word);
        let mut fields = Fields::read(&file, self.text, word, tree);
        let record_type = match word {
            "task" => Type::Task,
            "decision" if file.field("kind") == Some("rule") => Type::Rule,
            "decision" => Type::Decision,
            _ => Type::Note,
        };
        let state = file.field("state").unwrap_or_default();
        let ended = match word {
            "task" => ["closed", "cancelled"].contains(&state),
            "question" => state == "closed",
            _ => ["superseded", "retired"].contains(&state),
        };
        let place = match (self.personal, self.archived || ended) {
            (false, false) => Place::Shared,
            (false, true) => Place::Archive,
            (true, false) => Place::Local,
            (true, true) => Place::LocalArchive,
        };
        let text = compose(&fields.composed(), file.body());
        let rewrite = Rewrite {
            record,
            record_type,
            place,
            from: self.path.to_owned(),
            to: format!(
                "{}{}/{file_name}",
                place.prefix(),
                type_directory(record_type)
            ),
            changes: std::mem::take(&mut fields.changes),
        };
        Some((rewrite, text))
    }
}

/// The fields of a format 2 record as one format 1 record gives them.
#[derive(Default)]
struct Fields {
    /// Every one-line field, built in or declared, in the order read.
    lines: Vec<(String, FieldValue)>,
    /// The values of each declared field that format 1 repeats.
    repeated: BTreeMap<String, Vec<String>>,
    tags: Option<(String, Option<String>)>,
    added_tags: Vec<String>,
    paths: Vec<Item>,
    links: Vec<Item>,
    changes: Vec<FieldChange>,
}

impl Fields {
    fn read(file: &RecordFile, text: &str, word: &str, tree: &dyn Tree) -> Self {
        let mut fields = Fields::default();
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        let assigned = file.field("taken-by").is_some();
        let tasked = file.field("task").is_some_and(|task| !task.is_empty());
        for (key, value) in file.fields() {
            let occurrence = seen.entry(key).or_default();
            let line = file
                .field_entries(key)
                .nth(*occurrence)
                .and_then(|(_, line)| line);
            *occurrence += 1;
            let written = written_value(text, line);
            let said = match key {
                "id" | "updated" | "superseded-by" => true,
                "type" => word != "question",
                "state" => said_elsewhere(word, value, assigned),
                "kind" => word == "decision" && ["rule", "shape"].contains(&value),
                _ => value.is_empty(),
            };
            if said {
                fields.changes.push(FieldChange::Dropped {
                    field: key.to_owned(),
                    value: value.to_owned(),
                });
                continue;
            }
            match key {
                "type" => fields.tag(key, "question"),
                "kind" => fields.tag(key, value),
                "by" => fields.rename(key, "author", value, written),
                "via" => fields.rename(key, "agent", value, written),
                "taken-by" => fields.rename(key, "assignee", value, written),
                "from"
                    if value.starts_with("task.")
                        && !tasked
                        && !fields.lines.iter().any(|(field, _)| field == "task") =>
                {
                    fields.rename(key, "task", value, written);
                }
                "from" | "resolved-by" => fields.link(key, value),
                "link" => fields.link_line(value, word, tree),
                "tags" => fields.tags = Some((value.to_owned(), written)),
                "title" | "created" | "supersedes" | "task" => fields.keep(key, value, written),
                _ => {
                    fields
                        .repeated
                        .entry(key.to_owned())
                        .or_default()
                        .push(value.to_owned());
                    fields.keep(key, value, written);
                }
            }
        }
        fields
    }

    fn keep(&mut self, key: &str, value: &str, written: Option<String>) {
        if let Some(values) = self.repeated.get(key).filter(|values| values.len() > 1) {
            let joined = values.join(", ");
            if let Some((_, kept)) = self.lines.iter_mut().find(|(name, _)| name == key) {
                *kept = FieldValue::Line {
                    value: joined,
                    written: None,
                };
            }
            return;
        }
        self.lines.push((
            key.to_owned(),
            FieldValue::Line {
                value: value.to_owned(),
                written,
            },
        ));
    }

    fn rename(&mut self, key: &str, to: &str, value: &str, written: Option<String>) {
        if value.is_empty() {
            self.changes.push(FieldChange::Dropped {
                field: key.to_owned(),
                value: String::new(),
            });
            return;
        }
        self.changes.push(FieldChange::Renamed {
            field: key.to_owned(),
            to: to.to_owned(),
        });
        self.keep(to, value, written);
    }

    fn tag(&mut self, key: &str, tag: &str) {
        self.changes.push(FieldChange::Tagged {
            field: key.to_owned(),
            tag: tag.to_owned(),
        });
        self.added_tags.push(tag.to_owned());
    }

    fn link(&mut self, key: &str, target: &str) {
        self.changes.push(FieldChange::Linked {
            field: key.to_owned(),
            target: target.to_owned(),
        });
        self.links.push(Item::String(target.to_owned()));
    }

    /// `link: <kind> <target>`: a code link of a decision or a note is a
    /// binding, every other link its target.
    fn link_line(&mut self, value: &str, word: &str, tree: &dyn Tree) {
        let (kind, target) = value
            .split_once(char::is_whitespace)
            .map_or(("", value), |(kind, target)| (kind, target.trim()));
        if kind != "code" || !["decision", "note"].contains(&word) {
            self.link("link", target);
            return;
        }
        let binding = match tree.kind(target) {
            Kind::Directory => format!("{}/**", target.trim_end_matches('/')),
            Kind::File | Kind::Missing => target.to_owned(),
        };
        self.changes.push(FieldChange::Bound {
            field: "link".to_owned(),
            binding: binding.clone(),
        });
        self.paths.push(Item::String(binding));
    }

    /// Every field of the format 2 record.
    fn composed(&self) -> Vec<(String, FieldValue)> {
        let mut fields = self.lines.clone();
        let tags = match (&self.tags, self.added_tags.is_empty()) {
            (Some((value, written)), true) => Some(FieldValue::Line {
                value: value.clone(),
                written: written.clone(),
            }),
            (tags, false) => {
                let mut all: Vec<String> = tags
                    .iter()
                    .flat_map(|(value, _)| value.split(','))
                    .map(|tag| tag.trim().to_owned())
                    .filter(|tag| !tag.is_empty())
                    .collect();
                for tag in &self.added_tags {
                    if !all.contains(tag) {
                        all.push(tag.clone());
                    }
                }
                Some(FieldValue::Line {
                    value: all.join(", "),
                    written: None,
                })
            }
            (None, true) => None,
        };
        fields.extend(tags.map(|tags| ("tags".to_owned(), tags)));
        if !self.paths.is_empty() {
            fields.push(("paths".to_owned(), FieldValue::Items(self.paths.clone())));
        }
        if !self.links.is_empty() {
            fields.push(("links".to_owned(), FieldValue::Items(self.links.clone())));
        }
        fields
    }
}

/// Whether format 2 says a format 1 `state` without the field: the
/// directory says open, ended and replaced records, and an assignee says
/// an active task.
fn said_elsewhere(word: &str, state: &str, assigned: bool) -> bool {
    match state {
        "open" | "closed" | "cancelled" | "retired" | "superseded" => true,
        "active" => word != "task" || assigned,
        _ => false,
    }
}

/// The value of a field as the line `line` of `text` writes it: after
/// the key and its colon, or after the dash of a list item.
fn written_value(text: &str, line: Option<usize>) -> Option<String> {
    let content = text.lines().nth(line?.checked_sub(1)?)?;
    let value = match content.trim_start().strip_prefix("- ") {
        Some(item) if content.starts_with(' ') => item,
        _ => content.split_once(':')?.1,
    };
    Some(value.trim().to_owned())
}

/// Adds the fields that format 2 does not build in of `text`, the file of
/// a format 2 record of `record_type`.
fn carry(carried: &mut BTreeMap<String, Vec<Type>>, text: &str, record_type: Type) {
    for (field, _) in RecordFile::parse(text).fields() {
        if BUILT_IN_FIELDS.contains(&field) {
            continue;
        }
        let types = carried.entry(field.to_owned()).or_default();
        if !types.contains(&record_type) {
            types.push(record_type);
        }
    }
}

/// Adds the declared fields of the format 2 records `notebook` already
/// holds.
fn carry_format_2(
    notebook: &impl Storage,
    carried: &mut BTreeMap<String, Vec<Type>>,
) -> Result<(), StorageError> {
    for place in Place::ALL {
        for record_type in Type::ALL {
            let shelf = format!("{}{}", place.prefix(), type_directory(record_type));
            for path in notebook.list(&shelf)? {
                let Ok(text) = notebook.read(&path) else {
                    continue;
                };
                if RecordFile::parse(&text).field("id").is_none() {
                    carry(carried, &text, record_type);
                }
            }
        }
    }
    Ok(())
}

/// The fields of format 1 that format 2 does not build in, in the order
/// `config.toml` declares them; any other field follows by its name.
const DECLARED_FIRST: [&str; 9] = [
    "priority",
    "blocked-by",
    "to",
    "reason",
    "hold",
    "hold-until",
    "review-by",
    "closed",
    "state",
];

/// The values format 1 accepts for `priority`, the one field whose values
/// it restricts.
const PRIORITIES: [&str; 5] = ["0", "1", "2", "3", "4"];

fn declarations(carried: BTreeMap<String, Vec<Type>>) -> Vec<(String, DeclaredField)> {
    let mut fields: Vec<(String, DeclaredField)> = carried
        .into_iter()
        .map(|(name, mut types)| {
            types
                .sort_by_key(|record_type| Type::ALL.iter().position(|known| known == record_type));
            let values = (name == "priority")
                .then(|| PRIORITIES.iter().map(|value| (*value).to_owned()).collect());
            let on = types
                .iter()
                .map(|record_type| record_type.word().to_owned())
                .collect();
            (name, DeclaredField { on, values })
        })
        .collect();
    fields.sort_by_key(|(name, _)| {
        DECLARED_FIRST
            .iter()
            .position(|first| first == name)
            .unwrap_or(DECLARED_FIRST.len())
    });
    fields
}

/// The text of `config.toml`: the format, the version it requires, and
/// a table for each field.
fn settings(fields: &[(String, DeclaredField)], min_version: Option<&Version>) -> String {
    let quoted = |words: &[String]| {
        words
            .iter()
            .map(|word| format!("\"{word}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut text = format!("format = {FORMAT}\n");
    if let Some(version) = min_version {
        let _ = writeln!(text, "{MIN_VERSION} = \"{version}\"");
    }
    for (name, field) in fields {
        let _ = write!(text, "\n[fields.{name}]\non = [{}]\n", quoted(&field.on));
        if let Some(values) = &field.values {
            let _ = writeln!(text, "values = [{}]", quoted(values));
        }
    }
    text
}

/// The lock, the sessions and the migration journals of 0.10.
fn leavings(notebook: &impl Storage) -> Result<Vec<String>, StorageError> {
    let mut removed = Vec::new();
    if notebook.exists(".lock")? {
        removed.push(".lock".to_owned());
    }
    for directory in FORMAT_1_DIRECTORIES {
        removed.extend(notebook.list(directory)?);
    }
    Ok(removed)
}

/// The directories of `storage` that hold no file once every file of
/// `gone` is removed and every file of `written` is written, in the order
/// of their paths.
fn directories_left_empty<'a>(
    storage: &(impl Storage + ?Sized),
    gone: impl Iterator<Item = &'a str>,
    written: impl Iterator<Item = &'a str>,
) -> Result<Vec<String>, StorageError> {
    let gone: BTreeSet<&str> = gone.collect();
    let filled: BTreeSet<&str> = written
        .filter_map(|path| path.rsplit_once('/'))
        .map(|(directory, _)| directory)
        .collect();
    let mut directories = Vec::new();
    for (directory, _) in gone.iter().filter_map(|path| path.rsplit_once('/')) {
        if filled.contains(directory) || directories.iter().any(|known| known == directory) {
            continue;
        }
        let files = storage.list(directory)?;
        if files.iter().all(|file| gone.contains(file.as_str())) {
            directories.push(directory.to_owned());
        }
    }
    directories.sort();
    Ok(directories)
}

/// `.gitignore` without the lines of 0.10, and with `local/`.
fn gitignore(notebook: &impl Storage) -> Result<String, StorageError> {
    let text = match notebook.read(GITIGNORE) {
        Ok(text) => text,
        Err(StorageError::NotFound { .. }) => String::new(),
        Err(error) => return Err(error),
    };
    let mut lines: Vec<&str> = text
        .lines()
        .filter(|line| !FORMAT_1_IGNORED.contains(&line.trim()))
        .collect();
    if !lines.iter().any(|line| line.trim() == "local/") {
        lines.push("local/");
    }
    Ok(lines.iter().fold(String::new(), |mut text, line| {
        let _ = writeln!(text, "{line}");
        text
    }))
}

/// Removes `path`; a file already gone was removed by an earlier run.
fn remove(storage: &mut (impl Storage + ?Sized), path: &str) -> Result<(), StorageError> {
    match storage.remove(path) {
        Ok(()) | Err(StorageError::NotFound { .. }) => Ok(()),
        Err(error) => Err(error),
    }
}
