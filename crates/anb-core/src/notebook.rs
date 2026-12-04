//! A notebook as its files hold it: every record, where it is filed, and
//! what the records say about each other.

use crate::binding::Binding;
use crate::message::Message;
use crate::record::{Name, Record, Type};
use crate::{Storage, StorageError};
use serde::Serialize;
use std::collections::BTreeMap;

pub(crate) mod mention;

/// Where a record is filed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The working set that is committed with the code.
    Shared,
    /// `archive/`: records that have ended.
    Archive,
    /// `local/`: this machine's personal records, never committed.
    Local,
}

impl Place {
    const ALL: [Place; 3] = [Place::Shared, Place::Archive, Place::Local];

    fn prefix(self) -> &'static str {
        match self {
            Place::Shared => "",
            Place::Archive => "archive/",
            Place::Local => "local/",
        }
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

    /// Every record, in the order the notebook reads them: the working set,
    /// the archive, then `local/`, each by type and name.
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

    /// The records outside the archive with a binding that covers `path`,
    /// a file's path from the repository root: a pattern that matches it,
    /// or lines of it. An item that is not a binding covers nothing.
    #[must_use]
    pub fn bound_to(&self, path: &str) -> Vec<&RecordFile> {
        self.files
            .iter()
            .filter(|file| file.place != Place::Archive)
            .filter(|file| {
                file.record
                    .paths()
                    .iter()
                    .filter_map(|(item, _)| Binding::parse(item).ok())
                    .any(|binding| covers(&binding, path))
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
                    .filter(|(target, _)| target == name)
                    .map(move |(_, reference)| Referrer { file, reference })
            })
            .collect()
    }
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

/// The names `record` refers to, each with how, in the order of
/// [`Reference`].
fn references(record: &Record) -> Vec<(Name, Reference)> {
    let fields = [
        (record.task(), Reference::Task),
        (record.supersedes(), Reference::Supersedes),
    ];
    let fields = fields
        .into_iter()
        .filter_map(|(name, reference)| name.map(|name| (name, reference)));
    let links = record
        .links()
        .into_iter()
        .filter_map(|(link, _)| Name::parse(link).ok())
        .map(|name| (name, Reference::Link));
    let mentions = mention::mentions(record.body())
        .into_iter()
        .map(|(name, _)| (name, Reference::Mention));
    fields.chain(links).chain(mentions).collect()
}

fn covers(binding: &Binding, path: &str) -> bool {
    match binding {
        Binding::Pattern(pattern) => pattern.matches(path),
        Binding::Lines { path: file, .. } => file == path,
    }
}

fn type_directory(record_type: Type) -> &'static str {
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
    /// path under it. The archive is
    /// checked for its files' shape and names only.
    fn report_local_references(&mut self) {
        let local_files = format!("{}/local/", self.directory);
        for file in self.files.iter().filter(|file| file.place == Place::Shared) {
            let names = references(&file.record)
                .into_iter()
                .map(|(name, _)| name)
                .filter(|name| self.only_local(name))
                .map(|name| name.to_string());
            let bound = file
                .record
                .paths()
                .iter()
                .filter_map(|(item, _)| Binding::parse(item).ok())
                .map(|binding| match binding {
                    Binding::Pattern(pattern) => pattern.as_str().to_owned(),
                    Binding::Lines { path, .. } => path,
                });
            let paths = file
                .record
                .links()
                .into_iter()
                .map(|(link, _)| link.to_owned())
                .chain(bound)
                .filter(|path| path.starts_with(&local_files));
            let mut targets: Vec<String> = Vec::new();
            for target in names.chain(paths) {
                if !targets.contains(&target) {
                    targets.push(target);
                }
            }
            self.messages
                .extend(targets.into_iter().map(|target| Message::LocalReference {
                    record: file.record.name().clone(),
                    file: file.path.clone(),
                    target,
                }));
        }
    }

    fn only_local(&self, name: &Name) -> bool {
        self.names
            .get(name)
            .is_some_and(|files| files.iter().all(|(place, _)| *place == Place::Local))
    }
}
