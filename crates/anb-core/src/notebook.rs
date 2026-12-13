//! A notebook as its files hold it: every record, where it is filed, and
//! what the records say about each other.

use crate::binding::{Binding, plain_path};
use crate::message::Message;
use crate::record::{Name, Position, Record, Type};
use crate::tree::Scope;
use crate::{Storage, StorageError};
use serde::Serialize;
use std::collections::BTreeMap;

pub(crate) mod mention;

/// Where a record is filed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Place {
    /// The working set that is committed with the code.
    Shared,
    /// `archive/`: records that have ended.
    Archive,
    /// `local/`: this machine's personal records, never committed.
    Local,
    /// `local/archive/`: this machine's records that have ended.
    LocalArchive,
}

impl Place {
    pub(crate) const ALL: [Place; 4] = [
        Place::Shared,
        Place::Archive,
        Place::Local,
        Place::LocalArchive,
    ];

    /// The directory of the place in the notebook, empty or ending in `/`.
    pub(crate) fn prefix(self) -> &'static str {
        match self {
            Place::Shared => "",
            Place::Archive => "archive/",
            Place::Local => "local/",
            Place::LocalArchive => "local/archive/",
        }
    }

    #[must_use]
    pub fn is_archive(self) -> bool {
        matches!(self, Place::Archive | Place::LocalArchive)
    }

    #[must_use]
    pub fn is_local(self) -> bool {
        matches!(self, Place::Local | Place::LocalArchive)
    }
}

/// A record with the file it was read from.
#[derive(Debug, Clone)]
pub struct RecordFile {
    pub record: Record,
    pub record_type: Type,
    pub place: Place,
    /// The file's path from the repository root.
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct Notebook {
    directory: String,
    files: Vec<RecordFile>,
    messages: Vec<Message>,
    /// Every file with a well-formed name, whether its text is a record or not.
    names: BTreeMap<Name, Vec<(Place, String)>>,
}

impl Notebook {
    /// Reads every record of the notebook in `storage`. `directory` is the
    /// notebook's directory from the repository root, as messages name it.
    /// A file that is not a record is reported in [`Notebook::messages`]
    /// and left out.
    ///
    /// # Errors
    /// The first [`StorageError`] of a listing or a read.
    pub fn load(storage: &impl Storage, directory: &str) -> Result<Self, StorageError> {
        let mut loading = Loading {
            directory,
            files: Vec::new(),
            messages: Vec::new(),
            names: BTreeMap::new(),
        };
        for place in Place::ALL {
            for record_type in Type::ALL {
                let shelf = format!("{}{}", place.prefix(), type_directory(record_type));
                for path in storage.list(&shelf)? {
                    loading.read(storage, place, record_type, &path)?;
                }
            }
        }
        loading.report_duplicates();
        loading.report_local_references();
        Ok(Self {
            directory: directory.to_owned(),
            files: loading.files,
            messages: loading.messages,
            names: loading.names,
        })
    }

    /// The notebook's directory from the repository root.
    #[must_use]
    pub fn directory(&self) -> &str {
        &self.directory
    }

    /// The path of the team's settings file from the repository root.
    #[must_use]
    pub fn settings_file(&self) -> String {
        format!("{}/config.toml", self.directory)
    }

    /// Every record, in the order the notebook reads them: the working set,
    /// the archive, then `local/` and its archive, each by type and name.
    #[must_use]
    pub fn records(&self) -> &[RecordFile] {
        &self.files
    }

    /// Whether a file of the notebook carries `name`, a record or a file
    /// whose text is not one.
    pub(crate) fn holds(&self, name: &Name) -> bool {
        self.names.contains_key(name)
    }

    /// What the files gave that is not a record of the format: bad names,
    /// texts that do not parse, names held by more than one file, and
    /// committed records that refer to what exists only under `local/`.
    #[must_use]
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// The record of that name, wherever it is filed.
    #[must_use]
    pub fn find(&self, name: &Name) -> Option<&RecordFile> {
        self.files.iter().find(|file| file.record.name() == name)
    }

    /// The records outside the archive with a binding that covers `scope`:
    /// a pattern that matches the file or a file under the directory, or
    /// lines of such a file. An item that is not a binding covers nothing.
    #[must_use]
    pub fn bound_to(&self, scope: &Scope) -> Vec<&RecordFile> {
        self.files
            .iter()
            .filter(|file| !file.place.is_archive())
            .filter(|file| file.is_bound_to(scope))
            .collect()
    }

    /// The file that holds `name`, a record or a file whose text is not one;
    /// the first in the order the notebook reads them.
    #[must_use]
    pub fn file_of(&self, name: &Name) -> Option<&str> {
        self.names
            .get(name)
            .and_then(|files| files.first())
            .map(|(_, file)| file.as_str())
    }

    /// The `count` names of the notebook nearest `text` by edit distance,
    /// nearest first.
    #[must_use]
    pub fn nearest(&self, text: &str, count: usize) -> Vec<Name> {
        let mut names: Vec<(usize, &Name)> = self
            .names
            .keys()
            .map(|name| (edit_distance(text, name.as_str()), name))
            .collect();
        names.sort();
        names
            .into_iter()
            .take(count)
            .map(|(_, name)| name.clone())
            .collect()
    }

    /// The names `file` refers to, each once with the first way it refers
    /// to it, and the record of that name when there is one.
    #[must_use]
    pub fn targets(&self, file: &RecordFile) -> Vec<Target<'_>> {
        let mut targets: Vec<Target<'_>> = Vec::new();
        for (name, reference, _) in references(&file.record) {
            if &name != file.record.name() && !targets.iter().any(|known| known.name == name) {
                let record = self.find(&name);
                targets.push(Target {
                    name,
                    reference,
                    record,
                });
            }
        }
        targets
    }

    /// The records `query` selects, newest first, then by name.
    #[must_use]
    pub fn select(&self, query: &Query) -> Vec<&RecordFile> {
        let mut selected: Vec<&RecordFile> = self
            .files
            .iter()
            .filter(|file| query.places.contains(&file.place))
            .filter(|file| query.selects(file))
            .collect();
        selected.sort_by(|a, b| {
            b.record
                .created()
                .cmp(a.record.created())
                .then_with(|| a.record.name().cmp(b.record.name()))
        });
        selected
    }

    /// The open tasks that name `branch` in their `branch` field.
    #[must_use]
    pub fn tasks_on_branch(&self, branch: &str) -> Vec<&RecordFile> {
        self.files
            .iter()
            .filter(|file| {
                !file.place.is_archive()
                    && file.record_type == Type::Task
                    && file.record.branch() == Some(branch)
            })
            .collect()
    }

    /// The records that refer to `name`, archived ones too, one entry for
    /// each way a record refers to it. A record's mention of its own name
    /// is not a reference.
    #[must_use]
    pub fn referrers(&self, name: &Name) -> Vec<Referrer<'_>> {
        self.files
            .iter()
            .filter(|file| file.record.name() != name)
            .flat_map(|file| {
                references(&file.record)
                    .into_iter()
                    .filter(|(target, _, _)| target == name)
                    .map(move |(_, reference, _)| Referrer { file, reference })
            })
            .collect()
    }
}

impl RecordFile {
    /// The paths under `local/` of the notebook in `directory` that this
    /// record links or is bound to, each once with the first place it is
    /// written.
    #[must_use]
    pub fn local_paths(&self, directory: &str) -> Vec<(String, Position)> {
        let bound = self.record.paths().iter().filter_map(|(item, at)| {
            let path = match Binding::parse(item).ok()? {
                Binding::Pattern(pattern) => pattern.as_str().to_owned(),
                Binding::Lines { path, .. } => path,
            };
            Some((path, *at))
        });
        let mut paths: Vec<(String, Position)> = Vec::new();
        for (path, at) in self
            .record
            .links()
            .into_iter()
            .map(|(link, at)| (link.to_owned(), at))
            .chain(bound)
            .filter(|(path, _)| is_local_path(directory, path))
        {
            if !paths.iter().any(|(known, _)| *known == path) {
                paths.push((path, at));
            }
        }
        paths
    }

    /// Whether a binding of this record covers `scope`.
    #[must_use]
    pub fn is_bound_to(&self, scope: &Scope) -> bool {
        self.record
            .paths()
            .iter()
            .filter_map(|(item, _)| Binding::parse(item).ok())
            .any(|binding| covers(&binding, scope))
    }
}

/// A name a record refers to, and the record of that name when there is one.
#[derive(Debug, Clone)]
pub struct Target<'a> {
    pub name: Name,
    pub reference: Reference,
    pub record: Option<&'a RecordFile>,
}

/// What `Notebook::select` selects: the records of `places` that pass
/// every filter that is set.
#[derive(Debug, Clone, Default)]
pub struct Query {
    pub places: Vec<Place>,
    pub record_type: Option<Type>,
    /// Each part must begin a word of the record's name or title, ignoring
    /// case.
    pub text: Vec<String>,
    pub tag: Option<String>,
    pub author: Option<String>,
    pub assignee: Option<String>,
    /// A file or a directory that a binding covers.
    pub path: Option<Scope>,
    pub task: Option<Name>,
    /// A declared field the record carries, with the value it has when one
    /// is given.
    pub fields: Vec<(String, Option<String>)>,
}

impl Query {
    fn selects(&self, file: &RecordFile) -> bool {
        let record = &file.record;
        self.record_type
            .is_none_or(|wanted| file.record_type == wanted)
            && self.text.iter().all(|part| begins_a_word(record, part))
            && self
                .tag
                .as_ref()
                .is_none_or(|tag| record.tags().contains(&tag.as_str()))
            && self
                .author
                .as_ref()
                .is_none_or(|author| record.author() == author)
            && self
                .assignee
                .as_ref()
                .is_none_or(|assignee| record.assignee() == Some(assignee.as_str()))
            && self
                .path
                .as_ref()
                .is_none_or(|scope| file.is_bound_to(scope))
            && self
                .task
                .as_ref()
                .is_none_or(|task| record.task().as_ref() == Some(task))
            && self.fields.iter().all(|(name, value)| {
                record.declared_fields().iter().any(|(key, held)| {
                    key == name && value.as_ref().is_none_or(|value| held == value)
                })
            })
    }
}

/// Whether `part` begins a word of the record's name or title, ignoring
/// case. A word is a run of letters and digits.
fn begins_a_word(record: &Record, part: &str) -> bool {
    let part = part.to_lowercase();
    [record.name().as_str(), record.title()]
        .into_iter()
        .flat_map(|text| text.split(|character: char| !character.is_alphanumeric()))
        .any(|word| word.to_lowercase().starts_with(&part))
}

/// The Levenshtein distance between two texts, in characters.
pub(crate) fn edit_distance(from: &str, to: &str) -> usize {
    let to: Vec<char> = to.chars().collect();
    let mut previous: Vec<usize> = (0..=to.len()).collect();
    for (row, a) in from.chars().enumerate() {
        let mut current = vec![row + 1];
        for (column, b) in to.iter().enumerate() {
            let substitution = previous[column] + usize::from(a != *b);
            current.push(
                substitution
                    .min(previous[column + 1] + 1)
                    .min(current[column] + 1),
            );
        }
        previous = current;
    }
    previous[to.len()]
}

/// How one record refers to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reference {
    /// The `task` field names it.
    Task,
    /// The `supersedes` field names it.
    Supersedes,
    /// An item of `links` is its name.
    Link,
    /// The body mentions its name outside code.
    Mention,
}

/// A record that refers to a name, and how.
#[derive(Debug, Clone, Copy)]
pub struct Referrer<'a> {
    pub file: &'a RecordFile,
    pub reference: Reference,
}

/// The names `record` refers to, each with how and where, in the order of
/// [`Reference`].
fn references(record: &Record) -> Vec<(Name, Reference, Position)> {
    let fields = [
        ("task", record.task(), Reference::Task),
        ("supersedes", record.supersedes(), Reference::Supersedes),
    ];
    let fields = fields
        .into_iter()
        .filter_map(|(key, name, reference)| Some((name?, reference, record.value_at(key)?)));
    let links = record
        .links()
        .into_iter()
        .filter_map(|(link, at)| Some((Name::parse(link).ok()?, Reference::Link, at)));
    let mentions = mention::mentions(record.body())
        .into_iter()
        .map(|(name, offset)| {
            let at = record.body_position(offset, name.as_str().chars().count());
            (name, Reference::Mention, at)
        });
    fields.chain(links).chain(mentions).collect()
}

/// Whether `path`, a path from the repository root, is under `local/` of
/// the notebook in `directory`.
pub(crate) fn is_local_path(directory: &str, path: &str) -> bool {
    path.strip_prefix(directory)
        .is_some_and(|inside| inside.starts_with("/local/"))
}

/// Whether `binding` names the scope's file, or a file under its
/// directory. A plain path under the directory counts though its file is
/// gone, as lines of a file that is gone do.
pub(crate) fn covers(binding: &Binding, scope: &Scope) -> bool {
    match binding {
        Binding::Pattern(pattern) => {
            pattern.matches(scope.path())
                || scope.files().iter().any(|file| pattern.matches(file))
                || plain_path(pattern.as_str()).is_some_and(|path| scope.holds(&path))
        }
        Binding::Lines { path, .. } => scope.holds(path),
    }
}

pub(crate) fn type_directory(record_type: Type) -> &'static str {
    match record_type {
        Type::Task => "tasks",
        Type::Rule => "rules",
        Type::Decision => "decisions",
        Type::Note => "notes",
    }
}

struct Loading<'a> {
    directory: &'a str,
    files: Vec<RecordFile>,
    messages: Vec<Message>,
    /// Every file with a well-formed name, by that name, read or not.
    names: BTreeMap<Name, Vec<(Place, String)>>,
}

impl Loading<'_> {
    /// Reads the file at `path`, a path in the notebook.
    fn read(
        &mut self,
        storage: &impl Storage,
        place: Place,
        record_type: Type,
        path: &str,
    ) -> Result<(), StorageError> {
        let file = format!("{}/{path}", self.directory);
        let stem = path.rsplit_once('/').map_or(path, |(_, base)| base);
        let Some(name) = stem
            .strip_suffix(".md")
            .and_then(|stem| Name::parse(stem).ok())
        else {
            self.messages.push(Message::BadName { file });
            return Ok(());
        };
        self.names
            .entry(name.clone())
            .or_default()
            .push((place, file.clone()));
        match Record::parse(name, &storage.read(path)?) {
            Ok(record) => self.files.push(RecordFile {
                record,
                record_type,
                place,
                path: file,
            }),
            Err(unplaced) => self.messages.extend(unplaced.place(&file)),
        }
        Ok(())
    }

    fn report_duplicates(&mut self) {
        for (name, files) in &self.names {
            if files.len() > 1 {
                self.messages.push(Message::DuplicateName {
                    name: name.clone(),
                    files: files.iter().map(|(_, file)| file.clone()).collect(),
                });
            }
        }
    }

    /// Reports each record of the shared working set that refers to a
    /// record that exists only under `local/`, or links or is bound to a
    /// path under it: in another clone that reference names nothing. An
    /// archived record may name what has gone since, so it is not reported.
    fn report_local_references(&mut self) {
        for file in self.files.iter().filter(|file| file.place == Place::Shared) {
            let names = references(&file.record)
                .into_iter()
                .filter(|(name, _, _)| self.only_local(name))
                .map(|(name, _, at)| (name.to_string(), at));
            let paths = file.local_paths(self.directory);
            let mut targets: Vec<(String, Position)> = Vec::new();
            for (target, at) in names.chain(paths) {
                if !targets.iter().any(|(known, _)| *known == target) {
                    targets.push((target, at));
                }
            }
            self.messages.extend(
                targets
                    .into_iter()
                    .map(|(target, at)| Message::LocalReference {
                        record: file.record.name().clone(),
                        at: at.in_file(&file.path),
                        target,
                    }),
            );
        }
    }

    fn only_local(&self, name: &Name) -> bool {
        self.names
            .get(name)
            .is_some_and(|files| files.iter().all(|(place, _)| place.is_local()))
    }
}
