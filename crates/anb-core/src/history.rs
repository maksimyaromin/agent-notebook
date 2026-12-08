//! The History seam: what git knows about the paths a binding names.
//!
//! Whether a binding passes never depends on history. History names the
//! commit that changed a path and tells a renamed file from a deleted one.

use serde::Serialize;
use std::collections::BTreeMap;

/// A commit as a diagnostic names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    /// The abbreviated hash.
    pub id: String,
    pub author: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub subject: String,
}

/// A path that a commit renamed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rename {
    pub from: String,
    pub to: String,
    /// The similarity git reports for the pair, in percent.
    pub similarity: u32,
}

/// The commit that removed a path, with the renames it records under that
/// path: the path itself when it was a file, the files below it when it was
/// a directory. A removed path without a rename was deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub commit: Commit,
    pub renames: Vec<Rename>,
}

/// Three questions to git, each about many paths at once, so that a check
/// asks each question once and not once for every binding. An answer leaves
/// out a path where the adapter's history does not reach: no git, a shallow
/// clone, a path git never saw.
pub trait History {
    /// The commit that last wrote each of `paths`.
    fn last_commits(&self, paths: &[String]) -> BTreeMap<String, Commit>;

    /// The commits that changed each of `paths` after the commit `since`,
    /// newest first. A path no commit changed since has an empty list or
    /// none.
    fn commits_since(&self, since: &str, paths: &[String]) -> BTreeMap<String, Vec<Commit>>;

    /// The commit that removed each of `paths`, files or directories that
    /// are missing.
    fn removals(&self, paths: &[String]) -> BTreeMap<String, Removal>;

    /// Whether every question asked so far was answered. A question the
    /// adapter failed to answer reads as an answer that names no commit, so
    /// a caller that names commits asks this to tell the two apart.
    fn answered_all(&self) -> bool {
        true
    }
}

/// The adapter for a repository without history. It runs in production too,
/// in a clone of depth 1.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoHistory;

impl History for NoHistory {
    fn last_commits(&self, _paths: &[String]) -> BTreeMap<String, Commit> {
        BTreeMap::new()
    }

    fn commits_since(&self, _since: &str, _paths: &[String]) -> BTreeMap<String, Vec<Commit>> {
        BTreeMap::new()
    }

    fn removals(&self, _paths: &[String]) -> BTreeMap<String, Removal> {
        BTreeMap::new()
    }
}

/// An adapter that answers what it was told, and nothing else.
#[derive(Debug, Default, Clone)]
pub struct ScriptedHistory {
    last_commits: BTreeMap<String, Commit>,
    commits: BTreeMap<(String, String), Vec<Commit>>,
    removals: BTreeMap<String, Removal>,
}

impl ScriptedHistory {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_last_commit(mut self, path: &str, commit: Commit) -> Self {
        self.last_commits.insert(path.to_owned(), commit);
        self
    }

    #[must_use]
    pub fn with_commits_since(mut self, path: &str, since: &str, commits: Vec<Commit>) -> Self {
        self.commits
            .insert((path.to_owned(), since.to_owned()), commits);
        self
    }

    #[must_use]
    pub fn with_removal(mut self, path: &str, removal: Removal) -> Self {
        self.removals.insert(path.to_owned(), removal);
        self
    }
}

impl History for ScriptedHistory {
    fn last_commits(&self, paths: &[String]) -> BTreeMap<String, Commit> {
        answers(paths, |path| self.last_commits.get(path).cloned())
    }

    fn commits_since(&self, since: &str, paths: &[String]) -> BTreeMap<String, Vec<Commit>> {
        answers(paths, |path| {
            self.commits
                .get(&(path.to_owned(), since.to_owned()))
                .cloned()
        })
    }

    fn removals(&self, paths: &[String]) -> BTreeMap<String, Removal> {
        answers(paths, |path| self.removals.get(path).cloned())
    }
}

fn answers<T>(paths: &[String], answer: impl Fn(&str) -> Option<T>) -> BTreeMap<String, T> {
    paths
        .iter()
        .filter_map(|path| Some((path.clone(), answer(path)?)))
        .collect()
}
