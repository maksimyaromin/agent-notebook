//! The repairs that need no judgment, written back to the records.

use super::assessment::{self, Assessed, Finding, Status, Verdict};
use super::superseded_records;
use crate::binding::{BadBinding, Binding, Checksum, Item, Pattern, checksum, escape};
use crate::history::History;
use crate::message::Location;
use crate::notebook::{Notebook, RecordFile};
use crate::record::{Name, Record};
use crate::tree::{Tree, TreeError};
use crate::{Storage, StorageError};

/// A repair `fix` made to a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub record: Name,
    pub repair: Repair,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repair {
    /// A binding rewritten from `old` to `new`: a moved path, line numbers
    /// that shifted, or a slash at the end of a pattern.
    Rewritten { old: String, new: String },
    /// The checksum computed for lines that had none.
    Checksum { binding: String, checksum: Checksum },
    /// The record moved to the archive.
    Archived { by: Name },
}

/// Why `fix` stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixError {
    Tree(TreeError),
    Storage(StorageError),
}

impl From<TreeError> for FixError {
    fn from(error: TreeError) -> Self {
        FixError::Tree(error)
    }
}

impl From<StorageError> for FixError {
    fn from(error: StorageError) -> Self {
        FixError::Storage(error)
    }
}

/// The repairs `fix` would make to one record, its text after them, and
/// whether each repairs an error: line numbers that shifted are no error.
struct Rewrite<'a> {
    file: &'a RecordFile,
    record: Record,
    repairs: Vec<(Repair, bool)>,
}

/// Every repair `fix` makes, worked out without writing.
struct Plan<'a> {
    rewrites: Vec<Rewrite<'a>>,
    archived: Vec<(&'a RecordFile, Name)>,
}

fn plan<'a>(
    notebook: &'a Notebook,
    assessed: &[Assessed<'a>],
    tree: &impl Tree,
) -> Result<Plan<'a>, TreeError> {
    let archived = superseded_records(notebook);
    let is_superseded = |file: &RecordFile| {
        archived
            .iter()
            .any(|(replaced, _)| replaced.path == file.path)
    };
    let mut repairs: Vec<(&RecordFile, usize, Item, Repair, bool)> = Vec::new();
    for assessed in assessed {
        if is_superseded(assessed.file) {
            continue;
        }
        if let Some((item, repair)) = repair(assessed, tree)? {
            let shifted = matches!(
                &assessed.finding,
                Finding::Status(verdict) if matches!(verdict.status, Status::Unchanged { .. })
            );
            repairs.push((assessed.file, assessed.index, item, repair, !shifted));
        }
    }
    let mut rewrites = Vec::new();
    for group in repairs.chunk_by(|a, b| a.0.path == b.0.path) {
        let file = group[0].0;
        let mut record = file.record.clone();
        let applied = group
            .iter()
            .try_for_each(|(_, index, item, _, _)| record.set_item("paths", *index, item));
        if applied.is_ok() {
            rewrites.push(Rewrite {
                file,
                record,
                repairs: group
                    .iter()
                    .map(|(_, _, _, repair, error)| (repair.clone(), *error))
                    .collect(),
            });
        }
    }
    Ok(Plan { rewrites, archived })
}

/// How many errors of the check `fix` repairs, worked out from `assessed`
/// without writing.
pub(super) fn fixable<'a>(
    notebook: &'a Notebook,
    assessed: &[Assessed<'a>],
    tree: &impl Tree,
) -> Result<usize, TreeError> {
    let plan = plan(notebook, assessed, tree)?;
    let rewritten = plan
        .rewrites
        .iter()
        .flat_map(|rewrite| &rewrite.repairs)
        .filter(|(_, error)| *error)
        .count();
    Ok(rewritten + plan.archived.len())
}

/// Applies every repair that needs no judgment to the records in
/// `storage`, the notebook's directory: a moved binding with one place,
/// line numbers that shifted, a missing checksum, a slash at the end of a
/// pattern, and a record of the working set that another supersedes, which
/// moves to the archive. A modified or deleted binding is left as it is.
///
/// # Errors
/// The first error of the tree or of the storage; the repairs written
/// before it stay written.
pub fn fix(
    storage: &mut impl Storage,
    notebook: &Notebook,
    tree: &impl Tree,
    history: &impl History,
) -> Result<Vec<Change>, FixError> {
    let assessed = assessment::assess(notebook, notebook.records().iter(), tree, history)?;
    let plan = plan(notebook, &assessed, tree)?;
    let mut changes = Vec::new();
    for rewrite in plan.rewrites {
        storage.write(
            storage_path(notebook, rewrite.file),
            &rewrite.record.print(),
        )?;
        changes.extend(rewrite.repairs.into_iter().map(|(repair, _)| Change {
            record: rewrite.file.record.name().clone(),
            repair,
        }));
    }
    for (file, by) in plan.archived {
        archive(storage, notebook, file)?;
        changes.push(Change {
            record: file.record.name().clone(),
            repair: Repair::Archived { by },
        });
    }
    Ok(changes)
}

/// The item that repairs `assessed`, and the repair; `None` when it needs
/// none or needs judgment.
fn repair(assessed: &Assessed, tree: &impl Tree) -> Result<Option<(Item, Repair)>, TreeError> {
    let rewritten = |binding: Binding| {
        let item = binding.item();
        let repair = Repair::Rewritten {
            old: binding_text(&assessed.item),
            new: binding_text(&item),
        };
        (item, repair)
    };
    Ok(match &assessed.finding {
        Finding::Bad(BadBinding::TrailingSlash { pattern }) => Pattern::parse(pattern)
            .ok()
            .map(|pattern| rewritten(Binding::Pattern(pattern))),
        Finding::NoChecksum { path, lines } => {
            let text = match tree.read(path) {
                Ok(text) => text,
                Err(TreeError::NotFound { .. }) => return Ok(None),
                Err(error) => return Err(error),
            };
            checksum(&text, *lines).ok().map(|checksum| {
                let item = Binding::Lines {
                    path: path.clone(),
                    lines: *lines,
                    checksum,
                }
                .item();
                let repair = Repair::Checksum {
                    binding: binding_text(&item),
                    checksum,
                };
                (item, repair)
            })
        }
        Finding::Status(verdict) => relocated(verdict).map(rewritten),
        Finding::Bad(_) | Finding::RuleWithLines => None,
    })
}

/// The binding at the one place a binding was found again: lines that
/// shifted in their file, or moved to another; a file that was renamed.
fn relocated(verdict: &Verdict) -> Option<Binding> {
    match (&verdict.binding, &verdict.status) {
        (Binding::Lines { path, checksum, .. }, Status::Unchanged { lines: Some(lines) }) => {
            Some(Binding::Lines {
                path: path.clone(),
                lines: *lines,
                checksum: *checksum,
            })
        }
        (Binding::Lines { checksum, .. }, Status::Moved { places, .. }) => match &places[..] {
            [
                Location {
                    path,
                    lines: Some(lines),
                },
            ] => Some(Binding::Lines {
                path: path.clone(),
                lines: *lines,
                checksum: *checksum,
            }),
            _ => None,
        },
        (Binding::Pattern(_), Status::Moved { places, .. }) => match &places[..] {
            [place] => Pattern::parse(&pattern_of(&place.path))
                .ok()
                .map(Binding::Pattern),
            _ => None,
        },
        _ => None,
    }
}

/// The pattern of a renamed file, or of a renamed directory written
/// `<directory>/**`, escaped so that it matches that path alone.
fn pattern_of(path: &str) -> String {
    match path.strip_suffix("/**") {
        Some(directory) => format!("{}/**", escape(directory)),
        None => escape(path),
    }
}

/// What a binding names: the string of a pattern, the path with its lines
/// of a mapping.
pub(super) fn binding_text(item: &Item) -> String {
    match item {
        Item::String(text) => text.clone(),
        Item::Mapping(entries) => entries
            .iter()
            .find(|(key, _)| key == "path")
            .map(|(_, path)| path.clone())
            .unwrap_or_default(),
    }
}

/// The path of a record's file inside the notebook's directory.
fn storage_path<'a>(notebook: &Notebook, file: &'a RecordFile) -> &'a str {
    file.path
        .strip_prefix(notebook.directory())
        .and_then(|path| path.strip_prefix('/'))
        .unwrap_or(&file.path)
}

/// Moves a record's file, unchanged, to the same directory under `archive/`.
fn archive(
    storage: &mut impl Storage,
    notebook: &Notebook,
    file: &RecordFile,
) -> Result<(), StorageError> {
    let from = storage_path(notebook, file);
    let to = format!("archive/{from}");
    let text = storage.read(from)?;
    storage.write(&to, &text)?;
    storage.remove(from)
}
