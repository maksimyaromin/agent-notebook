//! The status of every item of `paths` in the records outside the archive:
//! the algorithm that finds bound lines again, and what history adds to a
//! binding that fails.

use crate::binding::{
    BadBinding, Binding, BindingError, Checksum, Item, Lines, Pattern, checksum, locate,
};
use crate::history::{Commit, History, Rename};
use crate::message::{Changes, Location, Renamed};
use crate::notebook::{Notebook, RecordFile};
use crate::record::{Position, Type};
use crate::tree::{Kind, Tree, TreeError, is_text};
use std::collections::{HashMap, HashSet};

/// A commit list names this many commits, then counts the rest.
const COMMITS_SHOWN: usize = 3;

/// One item of a record's `paths`, and what the check found.
pub(super) struct Assessed<'a> {
    pub(super) file: &'a RecordFile,
    /// The item's index in `paths`.
    pub(super) index: usize,
    pub(super) at: Position,
    pub(super) item: Item,
    pub(super) finding: Finding,
}

pub(super) enum Finding {
    Bad(BadBinding),
    NoChecksum { path: String, lines: Lines },
    RuleWithLines,
    Status(Box<Verdict>),
}

impl Finding {
    fn verdict(binding: Binding, status: Status) -> Self {
        Finding::Status(Box::new(Verdict { binding, status }))
    }
}

/// The status of a binding.
pub(super) struct Verdict {
    pub(super) binding: Binding,
    pub(super) status: Status,
}

pub(super) enum Status {
    /// The binding holds. `lines` is where bound lines that shifted inside
    /// their file are now.
    Unchanged { lines: Option<Lines> },
    /// Every place the bound text, or the bound file, was found, in path
    /// order.
    Moved {
        places: Vec<Location>,
        renamed: Option<Renamed>,
    },
    Modified {
        path: String,
        renamed: Option<Renamed>,
        changes: Option<Changes>,
    },
    Deleted {
        path: String,
        pattern: bool,
        removed_in: Option<Commit>,
    },
}

/// Lines that are not where the record says, waiting for the search of
/// the other files.
struct Missing {
    assessed: usize,
    path: String,
    length: usize,
    checksum: Checksum,
    file_exists: bool,
}

/// Every item of `paths` of `files` outside the archive, tasks aside: a
/// task has no paths, which the check of its fields reports.
pub(super) fn assess<'a>(
    notebook: &Notebook,
    files: impl Iterator<Item = &'a RecordFile>,
    tree: &impl Tree,
    history: &impl History,
) -> Result<Vec<Assessed<'a>>, TreeError> {
    let mut assessment = Assessment {
        notebook,
        tree,
        history,
        files: None,
    };
    let mut assessed = Vec::new();
    let mut missing = Vec::new();
    let assessed_files =
        files.filter(|file| !file.place.is_archive() && file.record_type != Type::Task);
    for file in assessed_files {
        for (index, (item, at)) in file.record.paths().iter().enumerate() {
            let finding = match Binding::parse(item) {
                Err(BindingError::Bad(problem)) => Finding::Bad(problem),
                Err(BindingError::NoChecksum { .. }) | Ok(Binding::Lines { .. })
                    if file.record_type == Type::Rule =>
                {
                    Finding::RuleWithLines
                }
                Err(BindingError::NoChecksum { path, lines }) => {
                    Finding::NoChecksum { path, lines }
                }
                Ok(Binding::Pattern(pattern)) => {
                    let status = assessment.pattern(&pattern)?;
                    Finding::verdict(Binding::Pattern(pattern), status)
                }
                Ok(Binding::Lines {
                    path,
                    lines,
                    checksum,
                }) => {
                    let status = assessment.lines(&path, lines, checksum)?;
                    if status.is_none() {
                        missing.push(Missing {
                            assessed: assessed.len(),
                            path: path.clone(),
                            length: lines.last() - lines.first() + 1,
                            checksum,
                            file_exists: tree.kind(&path) == Kind::File,
                        });
                    }
                    let binding = Binding::Lines {
                        path,
                        lines,
                        checksum,
                    };
                    // Lines not in their file are settled by the search below.
                    Finding::verdict(binding, status.unwrap_or(Status::Unchanged { lines: None }))
                }
            };
            assessed.push(Assessed {
                file,
                index,
                at: *at,
                item: item.clone(),
                finding,
            });
        }
    }
    let places = assessment.search(&missing)?;
    for lines in missing {
        let record_file = &assessed[lines.assessed].file.path;
        let status = match places.get(&(lines.length, lines.checksum)) {
            Some(found) => Status::Moved {
                places: found.clone(),
                renamed: None,
            },
            None => assessment.lost(&lines, record_file),
        };
        if let Finding::Status(verdict) = &mut assessed[lines.assessed].finding {
            verdict.status = status;
        }
    }
    Ok(assessed)
}

struct Assessment<'a, T, H> {
    notebook: &'a Notebook,
    tree: &'a T,
    history: &'a H,
    /// The repository's files, listed on first need.
    files: Option<Vec<String>>,
}

impl<T: Tree, H: History> Assessment<'_, T, H> {
    fn files(&mut self) -> Result<&[String], TreeError> {
        if self.files.is_none() {
            self.files = Some(self.tree.files()?);
        }
        Ok(self.files.as_deref().unwrap_or_default())
    }

    /// The status of lines that are in their file, shifted or not; `None`
    /// when they are not there.
    fn lines(
        &self,
        path: &str,
        lines: Lines,
        wanted: Checksum,
    ) -> Result<Option<Status>, TreeError> {
        let Some(text) = self.read(path)? else {
            return Ok(None);
        };
        if checksum(&text, lines) == Ok(wanted) {
            return Ok(Some(Status::Unchanged { lines: None }));
        }
        let length = lines.last() - lines.first() + 1;
        let nearest = locate(&text, length, &HashSet::from([wanted]))
            .into_iter()
            .map(|(found, _)| found)
            .min_by_key(|found| found.first().abs_diff(lines.first()));
        Ok(nearest.map(|found| Status::Unchanged { lines: Some(found) }))
    }

    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, TreeError> {
        match self.tree.read(path) {
            Ok(text) => Ok(Some(text)),
            Err(TreeError::NotFound { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn pattern(&mut self, pattern: &Pattern) -> Result<Status, TreeError> {
        let text = pattern.as_str();
        let plain = plain_path(text);
        if plain.is_some_and(|path| self.tree.kind(path) == Kind::File)
            || self.files()?.iter().any(|file| pattern.matches(file))
        {
            return Ok(Status::Unchanged { lines: None });
        }
        if let Some(path) = plain {
            return Ok(match self.follow(path) {
                Trail::Renamed(renamed) => Status::Moved {
                    places: vec![Location {
                        path: renamed.to.clone(),
                        lines: None,
                    }],
                    renamed: Some(renamed),
                },
                Trail::Removed(removed_in) => Status::Deleted {
                    path: text.to_owned(),
                    pattern: false,
                    removed_in,
                },
            });
        }
        if let Some(renamed) = directory(text).and_then(|directory| self.moved_directory(directory))
        {
            return Ok(Status::Moved {
                places: vec![Location {
                    path: renamed.to.clone(),
                    lines: None,
                }],
                renamed: Some(renamed),
            });
        }
        Ok(Status::Deleted {
            path: text.to_owned(),
            pattern: true,
            removed_in: None,
        })
    }

    /// The directory that the commit which emptied `directory` renamed all
    /// its files into, written as a pattern, when that directory exists.
    /// The similarity is that of the least similar file.
    fn moved_directory(&self, directory: &str) -> Option<Renamed> {
        let removal = self.history.removal(directory)?;
        let prefix = format!("{directory}/");
        let inside: Vec<&Rename> = removal
            .renames
            .iter()
            .filter(|rename| rename.from.starts_with(&prefix))
            .collect();
        let mut targets: Vec<String> = Vec::new();
        for rename in &inside {
            let below = &rename.from[prefix.len()..];
            let target = rename.to.strip_suffix(below)?.strip_suffix('/')?;
            if !targets.iter().any(|known| known == target) {
                targets.push(target.to_owned());
            }
        }
        let [target] = &targets[..] else {
            return None;
        };
        if self.tree.kind(target) != Kind::Directory {
            return None;
        }
        Some(Renamed {
            to: format!("{target}/**"),
            commit: removal.commit,
            similarity: removal
                .renames
                .iter()
                .map(|rename| rename.similarity)
                .min()?,
        })
    }

    /// Follows the renames of a missing path until a path exists or history
    /// says nothing more, asking about each path once. A trail that ends
    /// without a deletion names no commit: no commit removed the last path.
    fn follow(&self, path: &str) -> Trail {
        let mut asked: HashSet<String> = HashSet::new();
        let mut current = path.to_owned();
        let mut first: Option<(Commit, u32)> = None;
        while asked.insert(current.clone()) {
            let Some(removal) = self.history.removal(&current) else {
                break;
            };
            let Some(rename) = removal.renames.iter().find(|rename| rename.from == current) else {
                return Trail::Removed(Some(removal.commit));
            };
            let (commit, similarity) = first
                .get_or_insert_with(|| (removal.commit.clone(), rename.similarity))
                .clone();
            if self.tree.kind(&rename.to) == Kind::File {
                return Trail::Renamed(Renamed {
                    to: rename.to.clone(),
                    commit,
                    similarity,
                });
            }
            current.clone_from(&rename.to);
        }
        Trail::Removed(None)
    }

    /// Every place of the repository's text files outside the notebook that
    /// holds lines with a wanted checksum, by length and checksum. One pass
    /// over the files for each length wanted.
    fn search(
        &mut self,
        missing: &[Missing],
    ) -> Result<HashMap<(usize, Checksum), Vec<Location>>, TreeError> {
        let mut wanted: HashMap<usize, HashSet<Checksum>> = HashMap::new();
        for lines in missing {
            wanted
                .entry(lines.length)
                .or_default()
                .insert(lines.checksum);
        }
        let mut places: HashMap<(usize, Checksum), Vec<Location>> = HashMap::new();
        if wanted.is_empty() {
            return Ok(places);
        }
        let notebook = format!("{}/", self.notebook.directory());
        let files: Vec<String> = self
            .files()?
            .iter()
            .filter(|file| !file.starts_with(&notebook))
            .cloned()
            .collect();
        for file in files {
            let Some(text) = self.read(&file)? else {
                continue;
            };
            if !is_text(&text) {
                continue;
            }
            for (length, checksums) in &wanted {
                for (lines, found) in locate(&text, *length, checksums) {
                    places.entry((*length, found)).or_default().push(Location {
                        path: file.clone(),
                        lines: Some(lines),
                    });
                }
            }
        }
        Ok(places)
    }

    /// The status of lines found nowhere: modified when their file, or the
    /// file it was renamed to, exists; deleted otherwise.
    fn lost(&self, lines: &Missing, record_file: &str) -> Status {
        if lines.file_exists {
            return Status::Modified {
                path: lines.path.clone(),
                renamed: None,
                changes: self.changes(record_file, &lines.path),
            };
        }
        match self.follow(&lines.path) {
            Trail::Renamed(renamed) => Status::Modified {
                path: renamed.to.clone(),
                changes: self.changes(record_file, &renamed.to),
                renamed: Some(renamed),
            },
            Trail::Removed(removed_in) => Status::Deleted {
                path: lines.path.clone(),
                pattern: false,
                removed_in,
            },
        }
    }

    /// The commits that changed `path` since the commit that last wrote the
    /// record in `record_file`.
    fn changes(&self, record_file: &str, path: &str) -> Option<Changes> {
        let since = self.history.last_commit(record_file)?.id;
        let mut commits = self.history.commits_since(path, &since);
        let count = commits.len();
        commits.truncate(COMMITS_SHOWN);
        Some(Changes {
            since,
            commits,
            count,
        })
    }
}

/// Where the renames of a missing path end.
enum Trail {
    Renamed(Renamed),
    /// `None` when history does not name the commit.
    Removed(Option<Commit>),
}

/// The path a pattern names when it is a plain path, with no glob syntax.
fn plain_path(pattern: &str) -> Option<&str> {
    let path = pattern.strip_prefix('/').unwrap_or(pattern);
    (!path.contains(['*', '?', '[', '{', '\\'])).then_some(path)
}

/// The directory a pattern names when it is `<directory>/**`.
fn directory(pattern: &str) -> Option<&str> {
    pattern.strip_suffix("/**").and_then(plain_path)
}
