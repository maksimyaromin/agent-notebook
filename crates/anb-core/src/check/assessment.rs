//! The status of every item of `paths` in the records outside the archive:
//! the algorithm that finds bound lines again, and what history adds to a
//! binding that fails.

use super::repair::binding_text;
use crate::binding::{
    BadBinding, Binding, BindingError, Checksum, Item, LineValues, Lines, Pattern, plain_path,
};
use crate::history::{Commit, History, Removal, Rename};
use crate::message::{Changes, Location, Renamed};
use crate::notebook::{Notebook, Place, RecordFile, is_local_path};
use crate::record::{Position, Type};
use crate::tree::{Kind, Tree, TreeError, is_text};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

/// A pattern that matches no file, waiting for what history says of it.
struct Unmatched {
    assessed: usize,
    pattern: Pattern,
}

/// A binding found modified, waiting for the commits that changed its file
/// since its record was written.
struct ModifiedBinding {
    assessed: usize,
    path: String,
}

/// Every item of `paths` of `files` outside the archive, tasks aside: a
/// task has no paths, which the check of its fields reports. An item of a
/// committed record under `local/` is left out: the notebook reports it as
/// a local reference, which is all that is wrong with it.
///
/// Work that several bindings share is done once: each bound file is read
/// once, the repository's files are listed once, and each question to
/// history is asked once for all the bindings that need it.
pub(super) fn assess<'a>(
    notebook: &Notebook,
    files: impl Iterator<Item = &'a RecordFile>,
    tree: &impl Tree,
    history: &impl History,
) -> Result<Vec<Assessed<'a>>, TreeError> {
    let files: Vec<&RecordFile> = files
        .filter(|file| !file.place.is_archive() && file.record_type != Type::Task)
        .collect();
    let mut assessment = Assessment {
        notebook,
        tree,
        history,
        files: None,
        texts: HashMap::new(),
        removals: HashMap::new(),
    };
    assessment.read_bound(&files)?;
    let mut assessed = Vec::new();
    let mut unsettled = Unsettled::default();
    for file in files {
        for (index, (item, at)) in file.record.paths().iter().enumerate() {
            if file.place == Place::Shared
                && is_local_path(notebook.directory(), &binding_text(item))
            {
                continue;
            }
            let finding = assessment.finding(file, item, assessed.len(), &mut unsettled)?;
            assessed.push(Assessed {
                file,
                index,
                at: *at,
                item: item.clone(),
                finding,
            });
        }
    }
    for (index, status) in assessment.settle(&assessed, unsettled)? {
        if let Finding::Status(verdict) = &mut assessed[index].finding {
            verdict.status = status;
        }
    }
    Ok(assessed)
}

/// The bindings whose status the first look at their item cannot tell.
#[derive(Default)]
struct Unsettled {
    missing: Vec<Missing>,
    unmatched: Vec<Unmatched>,
}

/// A file a binding reads, as the check uses it.
struct Text {
    values: LineValues,
    /// Whether the file passes [`is_text`], the test for a file the search
    /// may look into.
    searchable: bool,
}

impl Text {
    fn of(bytes: &[u8]) -> Self {
        Text {
            values: LineValues::of(bytes),
            searchable: is_text(bytes),
        }
    }
}

struct Assessment<'a, T, H> {
    notebook: &'a Notebook,
    tree: &'a T,
    history: &'a H,
    /// The repository's files, listed on first need.
    files: Option<Vec<String>>,
    /// Every file bound by lines, `None` when it is not there.
    texts: HashMap<String, Option<Text>>,
    /// What history answered about each path asked, `None` when nothing
    /// removed it.
    removals: HashMap<String, Option<Removal>>,
}

impl<T: Tree, H: History> Assessment<'_, T, H> {
    fn files(&mut self) -> Result<&[String], TreeError> {
        if self.files.is_none() {
            self.files = Some(self.tree.files()?);
        }
        Ok(self.files.as_deref().unwrap_or_default())
    }

    /// The finding of `item`, a binding of `file` that is the `assessed`th
    /// item assessed. A binding whose status needs the search or history
    /// is unchanged here and joins `unsettled`.
    fn finding(
        &mut self,
        file: &RecordFile,
        item: &Item,
        assessed: usize,
        unsettled: &mut Unsettled,
    ) -> Result<Finding, TreeError> {
        Ok(match Binding::parse(item) {
            Err(BindingError::Bad(problem)) => Finding::Bad(problem),
            Err(BindingError::NoChecksum { .. }) | Ok(Binding::Lines { .. })
                if file.record_type == Type::Rule =>
            {
                Finding::RuleWithLines
            }
            Err(BindingError::NoChecksum { path, lines }) => Finding::NoChecksum { path, lines },
            Ok(Binding::Pattern(pattern)) => {
                if !self.matches(&pattern)? {
                    unsettled.unmatched.push(Unmatched {
                        assessed,
                        pattern: pattern.clone(),
                    });
                }
                Finding::verdict(Binding::Pattern(pattern), Status::Unchanged { lines: None })
            }
            Ok(Binding::Lines {
                path,
                lines,
                checksum,
            }) => {
                let status = self.lines(&path, lines, checksum);
                if status.is_none() {
                    unsettled.missing.push(Missing {
                        assessed,
                        path: path.clone(),
                        length: lines.last() - lines.first() + 1,
                        checksum,
                        file_exists: self.tree.kind(&path) == Kind::File,
                    });
                }
                let binding = Binding::Lines {
                    path,
                    lines,
                    checksum,
                };
                Finding::verdict(binding, status.unwrap_or(Status::Unchanged { lines: None }))
            }
        })
    }

    /// The status of each unsettled binding, by its index in `assessed`:
    /// first the search of the other files for missing lines, then history
    /// for the paths that are gone, then history for the commits that
    /// changed the files whose lines are modified.
    fn settle(
        &mut self,
        assessed: &[Assessed],
        unsettled: Unsettled,
    ) -> Result<Vec<(usize, Status)>, TreeError> {
        let places = self.search(&unsettled.missing)?;
        let mut statuses = Vec::new();
        let mut lost_lines = Vec::new();
        for lines in unsettled.missing {
            match places.get(&(lines.length, lines.checksum)) {
                Some(found) => statuses.push((
                    lines.assessed,
                    Status::Moved {
                        places: found.clone(),
                        renamed: None,
                    },
                )),
                None => lost_lines.push(lines),
            }
        }
        let unmatched = &unsettled.unmatched;
        let followed: Vec<String> = unmatched
            .iter()
            .filter_map(|pattern| plain_path(pattern.pattern.as_str()))
            .chain(
                lost_lines
                    .iter()
                    .filter(|lines| !lines.file_exists)
                    .map(|lines| lines.path.clone()),
            )
            .collect();
        let directories = unmatched
            .iter()
            .filter_map(|pattern| directory(pattern.pattern.as_str()));
        self.ask(directories.chain(followed.iter().cloned()));
        let trails = self.trails(&followed);
        for pattern in unmatched {
            statuses.push((pattern.assessed, self.unmatched(&pattern.pattern, &trails)));
        }
        let mut modified = Vec::new();
        for lines in &lost_lines {
            let status = lost(lines, &trails);
            if let Status::Modified { path, .. } = &status {
                modified.push(ModifiedBinding {
                    assessed: lines.assessed,
                    path: path.clone(),
                });
            }
            statuses.push((lines.assessed, status));
        }
        let mut commits = self.changes(assessed, &modified);
        for (index, status) in &mut statuses {
            if let Status::Modified { changes, .. } = status {
                *changes = commits.remove(index);
            }
        }
        Ok(statuses)
    }

    fn read_bound(&mut self, files: &[&RecordFile]) -> Result<(), TreeError> {
        for file in files {
            for (item, _) in file.record.paths() {
                let Ok(Binding::Lines { path, .. }) = Binding::parse(item) else {
                    continue;
                };
                if !self.texts.contains_key(&path) {
                    let text = self.read(&path)?;
                    self.texts.insert(path, text);
                }
            }
        }
        Ok(())
    }

    /// The status of lines that are in their file, shifted or not; `None`
    /// when they are not there.
    fn lines(&self, path: &str, lines: Lines, wanted: Checksum) -> Option<Status> {
        let text = self.texts.get(path)?.as_ref()?;
        if text.values.checksum(lines) == Ok(wanted) {
            return Some(Status::Unchanged { lines: None });
        }
        let length = lines.last() - lines.first() + 1;
        let nearest = text
            .values
            .locate(length, &HashSet::from([wanted]))
            .into_iter()
            .map(|(found, _)| found)
            .min_by_key(|found| found.first().abs_diff(lines.first()));
        nearest.map(|found| Status::Unchanged { lines: Some(found) })
    }

    fn read(&self, path: &str) -> Result<Option<Text>, TreeError> {
        match self.tree.read(path) {
            Ok(bytes) => Ok(Some(Text::of(&bytes))),
            Err(TreeError::NotFound { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn matches(&mut self, pattern: &Pattern) -> Result<bool, TreeError> {
        let plain = plain_path(pattern.as_str());
        Ok(
            plain.is_some_and(|path| self.tree.kind(&path) == Kind::File)
                || self.files()?.iter().any(|file| pattern.matches(file)),
        )
    }

    /// The status of a pattern that matches no file.
    fn unmatched(&self, pattern: &Pattern, trails: &HashMap<String, Trail>) -> Status {
        let text = pattern.as_str();
        if let Some(path) = plain_path(text) {
            return match trails.get(&path) {
                Some(Trail::Renamed(renamed)) => Status::Moved {
                    places: vec![Location {
                        path: renamed.to.clone(),
                        lines: None,
                    }],
                    renamed: Some(renamed.clone()),
                },
                Some(Trail::Removed(removed_in)) => Status::Deleted {
                    path: text.to_owned(),
                    pattern: false,
                    removed_in: removed_in.clone(),
                },
                None => Status::Deleted {
                    path: text.to_owned(),
                    pattern: false,
                    removed_in: None,
                },
            };
        }
        if let Some(renamed) =
            directory(text).and_then(|directory| self.moved_directory(&directory))
        {
            return Status::Moved {
                places: vec![Location {
                    path: renamed.to.clone(),
                    lines: None,
                }],
                renamed: Some(renamed),
            };
        }
        Status::Deleted {
            path: text.to_owned(),
            pattern: true,
            removed_in: None,
        }
    }

    /// Asks history, in one question, about each of `paths` it was not
    /// asked about yet.
    fn ask(&mut self, paths: impl Iterator<Item = String>) {
        let unasked: BTreeSet<String> = paths
            .filter(|path| !self.removals.contains_key(path))
            .collect();
        if unasked.is_empty() {
            return;
        }
        let unasked: Vec<String> = unasked.into_iter().collect();
        let mut answers = self.history.removals(&unasked);
        for path in unasked {
            let removal = answers.remove(&path);
            self.removals.insert(path, removal);
        }
    }

    /// Where the renames of each of `paths` end. Each round asks history
    /// once, about the next path of every trail that has not ended.
    fn trails(&mut self, paths: &[String]) -> HashMap<String, Trail> {
        let mut trails = HashMap::new();
        loop {
            let mut next = BTreeSet::new();
            for path in paths {
                if trails.contains_key(path) {
                    continue;
                }
                match self.follow(path) {
                    Ok(trail) => {
                        trails.insert(path.clone(), trail);
                    }
                    Err(unasked) => {
                        next.insert(unasked);
                    }
                }
            }
            if next.is_empty() {
                return trails;
            }
            self.ask(next.into_iter());
        }
    }

    /// The directory that the commit which emptied `directory` renamed all
    /// its files into, written as a pattern, when that directory exists.
    /// The similarity is that of the least similar file.
    fn moved_directory(&self, directory: &str) -> Option<Renamed> {
        let removal = self.removals.get(directory)?.as_ref()?;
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
            commit: removal.commit.clone(),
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
    /// `Err` names the path history has not been asked about yet.
    fn follow(&self, path: &str) -> Result<Trail, String> {
        let mut asked: HashSet<String> = HashSet::new();
        let mut current = path.to_owned();
        let mut first: Option<(Commit, u32)> = None;
        while asked.insert(current.clone()) {
            let Some(answer) = self.removals.get(&current) else {
                return Err(current);
            };
            let Some(removal) = answer else {
                break;
            };
            let Some(rename) = removal.renames.iter().find(|rename| rename.from == current) else {
                return Ok(Trail::Removed(Some(removal.commit.clone())));
            };
            let (commit, similarity) = first
                .get_or_insert_with(|| (removal.commit.clone(), rename.similarity))
                .clone();
            if self.tree.kind(&rename.to) == Kind::File {
                return Ok(Trail::Renamed(Renamed {
                    to: rename.to.clone(),
                    commit,
                    similarity,
                }));
            }
            current.clone_from(&rename.to);
        }
        Ok(Trail::Removed(None))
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
            let read;
            let text = if let Some(text) = self.texts.get(&file) {
                text.as_ref()
            } else {
                read = self.read(&file)?;
                read.as_ref()
            };
            let Some(text) = text.filter(|text| text.searchable) else {
                continue;
            };
            for (length, checksums) in &wanted {
                for (lines, found) in text.values.locate(*length, checksums) {
                    places.entry((*length, found)).or_default().push(Location {
                        path: file.clone(),
                        lines: Some(lines),
                    });
                }
            }
        }
        Ok(places)
    }

    /// For each binding of `modified`, by its index in `assessed`, the
    /// commits that changed its file since the commit that last wrote its
    /// record. History is asked once for the records' commits and once for
    /// each of those commits.
    fn changes(
        &self,
        assessed: &[Assessed],
        modified: &[ModifiedBinding],
    ) -> HashMap<usize, Changes> {
        if modified.is_empty() {
            return HashMap::new();
        }
        let record_file = |binding: &ModifiedBinding| assessed[binding.assessed].file.path.clone();
        let records: BTreeSet<String> = modified.iter().map(record_file).collect();
        let written = self
            .history
            .last_commits(&records.into_iter().collect::<Vec<_>>());
        let mut paths_since: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for binding in modified {
            if let Some(commit) = written.get(&record_file(binding)) {
                paths_since
                    .entry(commit.id.as_str())
                    .or_default()
                    .insert(binding.path.clone());
            }
        }
        let mut commits: HashMap<(&str, String), Vec<Commit>> = HashMap::new();
        for (since, paths) in paths_since {
            let paths: Vec<String> = paths.into_iter().collect();
            for (path, found) in self.history.commits_since(since, &paths) {
                commits.insert((since, path), found);
            }
        }
        let mut by_binding = HashMap::new();
        for binding in modified {
            let Some(since) = written.get(&record_file(binding)) else {
                continue;
            };
            let mut found = commits
                .remove(&(since.id.as_str(), binding.path.clone()))
                .unwrap_or_default();
            let count = found.len();
            found.truncate(COMMITS_SHOWN);
            by_binding.insert(
                binding.assessed,
                Changes {
                    since: since.id.clone(),
                    commits: found,
                    count,
                },
            );
        }
        by_binding
    }
}

/// The status of lines found nowhere: modified when their file, or the
/// file it was renamed to, exists; deleted otherwise. The commits of a
/// modified file are added by `Assessment::changes`.
fn lost(lines: &Missing, trails: &HashMap<String, Trail>) -> Status {
    if lines.file_exists {
        return Status::Modified {
            path: lines.path.clone(),
            renamed: None,
            changes: None,
        };
    }
    match trails.get(&lines.path) {
        Some(Trail::Renamed(renamed)) => Status::Modified {
            path: renamed.to.clone(),
            changes: None,
            renamed: Some(renamed.clone()),
        },
        Some(Trail::Removed(removed_in)) => Status::Deleted {
            path: lines.path.clone(),
            pattern: false,
            removed_in: removed_in.clone(),
        },
        None => Status::Deleted {
            path: lines.path.clone(),
            pattern: false,
            removed_in: None,
        },
    }
}

/// Where the renames of a missing path end.
enum Trail {
    Renamed(Renamed),
    /// `None` when history does not name the commit.
    Removed(Option<Commit>),
}

/// The directory a pattern names when it is `<directory>/**`.
fn directory(pattern: &str) -> Option<String> {
    pattern.strip_suffix("/**").and_then(plain_path)
}
