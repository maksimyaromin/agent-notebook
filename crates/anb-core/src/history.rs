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

/// Three questions to git. An adapter answers `None`, or nothing, where its
/// history does not reach: no git, a shallow clone, a path git never saw.
pub trait History {
    /// The commit that last wrote `path`.
    fn last_commit(&self, path: &str) -> Option<Commit>;

    /// The commits that changed `path` after the commit `since`, newest
    /// first.
    fn commits_since(&self, path: &str, since: &str) -> Vec<Commit>;

    /// The commit that removed `path`, a file or a directory that is missing.
    fn removal(&self, path: &str) -> Option<Removal>;
}

/// The adapter for a repository without history. It runs in production too,
/// in a clone of depth 1.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoHistory;

impl History for NoHistory {
    fn last_commit(&self, _path: &str) -> Option<Commit> {
        None
    }

    fn commits_since(&self, _path: &str, _since: &str) -> Vec<Commit> {
        Vec::new()
    }

    fn removal(&self, _path: &str) -> Option<Removal> {
        None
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
    fn last_commit(&self, path: &str) -> Option<Commit> {
        self.last_commits.get(path).cloned()
    }

    fn commits_since(&self, path: &str, since: &str) -> Vec<Commit> {
        self.commits
            .get(&(path.to_owned(), since.to_owned()))
            .cloned()
            .unwrap_or_default()
    }

    fn removal(&self, path: &str) -> Option<Removal> {
        self.removals.get(path).cloned()
    }
}
