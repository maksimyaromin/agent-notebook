//! What the host asks git, and the deadline it asks under.
//!
//! Every answer is a convenience: an identity to sign a new record with,
//! whether a cited commit still exists, the commits a check names. None is
//! worth waiting on without end — a writer asks with the notebook locked, and the session
//! hook asks under a contract to fail soft — so a git that does not answer
//! in time is killed and has answered nothing.

use anb_core::history::{Commit, History, Removal, Rename};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The local repository identity shared by linked worktrees.
#[must_use]
pub fn common_dir(project: &Path) -> Option<PathBuf> {
    let bytes = answered(
        Command::new("git").current_dir(project).args([
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ]),
        String::new(),
    )?;
    let path = String::from_utf8(bytes).ok()?;
    Some(PathBuf::from(path.trim()))
}

/// The path of `name` inside the git directory of the repository at
/// `root`, from `root` when it is inside it: `.git/info/exclude`. It
/// follows a linked worktree to the directory it shares and
/// `core.hooksPath` for a hook. `None` without git.
#[must_use]
pub fn git_path(root: &Path, name: &str) -> Option<PathBuf> {
    let bytes = answered(
        Command::new("git")
            .current_dir(root)
            .args(["rev-parse", "--git-path", name]),
        String::new(),
    )?;
    let path = String::from_utf8(bytes).ok()?;
    Some(PathBuf::from(path.trim()))
}

/// Whether git checks out a link in the repository at `root` as a link:
/// `core.symlinks` is not false. Git for Windows sets it to false where
/// the system does not let it make links.
#[must_use]
pub fn makes_links(root: &Path) -> bool {
    answered(
        Command::new("git").current_dir(root).args([
            "config",
            "--type=bool",
            "--get",
            "core.symlinks",
        ]),
        String::new(),
    )
    .is_none_or(|bytes| bytes.trim_ascii() != b"false")
}

/// How long a git call may take before it is killed: 1 second, the slowest
/// call measured on a notebook of 4,330 records (97 milliseconds, the last
/// commits of 420 files asked at once) rounded up to the next whole second.
pub(crate) const DEADLINE: Duration = Duration::from_secs(1);

/// How often the deadline is checked. Short enough to cost a fast answer
/// almost nothing, long enough not to spin.
const POLL: Duration = Duration::from_millis(2);

/// The accountable identity, as git knows it; absence is legal.
#[must_use]
pub fn user_name() -> Option<String> {
    let bytes = answered(
        Command::new("git").args(["config", "--get", "user.name"]),
        String::new(),
    )?;
    let name = String::from_utf8(bytes).ok()?;
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The branch checked out in the repository at `root`; `None` on a
/// detached head or without git.
#[must_use]
pub fn branch(root: &Path) -> Option<String> {
    let bytes = answered(
        Command::new("git")
            .current_dir(root)
            .args(["symbolic-ref", "--quiet", "--short", "HEAD"]),
        String::new(),
    )?;
    let branch = String::from_utf8(bytes).ok()?;
    let branch = branch.trim();
    (!branch.is_empty()).then(|| branch.to_owned())
}

/// The paths, from the root of the repository at `root`, of the changes
/// git has not committed under `path`, untracked files included; `None`
/// when `root` is in no repository.
#[must_use]
pub fn uncommitted(root: &Path, path: &Path) -> Option<Vec<String>> {
    let bytes = answered(
        Command::new("git")
            .current_dir(root)
            .args(["status", "--porcelain", "-z", "--untracked-files=all", "--"])
            .arg(path),
        String::new(),
    )?;
    let status = String::from_utf8(bytes).ok()?;
    let mut paths = Vec::new();
    let mut entries = status.split('\0').filter(|entry| !entry.is_empty());
    while let Some(entry) = entries.next() {
        let (code, changed) = entry.split_at_checked(3)?;
        paths.push(changed.to_owned());
        if code.starts_with(['R', 'C']) {
            entries.next();
        }
    }
    Some(paths)
}

/// Whether `branch` is the default branch of the repository at `root`:
/// the branch `origin`'s HEAD names, else, where no remote names one,
/// `init.defaultBranch`, `main` or `master`.
#[must_use]
pub fn is_default_branch(root: &Path, branch: &str) -> bool {
    let ask = |args: &[&str]| {
        answered(
            Command::new("git").current_dir(root).args(args),
            String::new(),
        )
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map(|answer| answer.trim().to_owned())
        .filter(|answer| !answer.is_empty())
    };
    if let Some(head) = ask(&[
        "symbolic-ref",
        "--quiet",
        "--short",
        "refs/remotes/origin/HEAD",
    ]) {
        return head.strip_prefix("origin/") == Some(branch);
    }
    let configured = ask(&["config", "--get", "init.defaultBranch"]);
    configured.as_deref() == Some(branch) || branch == "main" || branch == "master"
}

/// What `command` writes to stdout when it is given `query` and finishes
/// successfully inside [`DEADLINE`]; `None` for every other outcome,
/// including a child that ran out of time and was killed for it.
///
/// The query and the answer travel on their own threads because git stops
/// reading once its own output backs up: sharing a thread with either one
/// is how the two block forever.
pub(crate) fn answered(command: &mut Command, query: String) -> Option<Vec<u8>> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut asking = child.stdin.take()?;
    std::thread::spawn(move || asking.write_all(query.as_bytes()));
    let mut answering = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = answering.read_to_end(&mut bytes);
        bytes
    });

    let expires = Instant::now() + DEADLINE;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return status.success().then(|| reader.join().unwrap_or_default());
            }
            Ok(None) if Instant::now() < expires => std::thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// The history of the repository at `root`: the production adapter of the
/// History seam.
#[derive(Debug, Clone)]
pub struct GitHistory {
    root: PathBuf,
}

/// A commit's abbreviated hash, author, date and subject, one field each,
/// after a byte that no path or subject holds, which starts each commit in
/// a log that lists the commits' files.
const COMMIT_FORMAT: &str = "--format=%x01%h%x00%an%x00%ad%x00%s";

impl GitHistory {
    /// The history of the repository at `root`; `None` where there is none
    /// to ask: no git, or a shallow clone, whose oldest commit stands in for
    /// all that came before it.
    #[must_use]
    pub fn open(root: &Path) -> Option<Self> {
        let history = GitHistory {
            root: root.to_path_buf(),
        };
        let shallow = history.ask(&["rev-parse", "--is-shallow-repository"], String::new())?;
        (shallow.trim() == "false").then_some(history)
    }

    fn ask(&self, args: &[&str], query: String) -> Option<String> {
        let bytes = answered(
            Command::new("git").current_dir(&self.root).args(args),
            query,
        )?;
        String::from_utf8(bytes).ok()
    }

    /// The commits of `git log <args>` limited to `paths`, newest first,
    /// each with the paths it changed: those of `paths` or below them. A
    /// merge counts as changing a path only where it differs from every
    /// parent, which is when `git log` limited to that one path shows it.
    /// The paths go to git on standard input, so their number is not bound
    /// by the length of a command line.
    fn touched(&self, args: &[&str], paths: &[String]) -> Vec<(Commit, Vec<String>)> {
        if paths.is_empty() {
            return Vec::new();
        }
        let mut command = vec![
            "log",
            COMMIT_FORMAT,
            "--date=short",
            "-c",
            "--name-only",
            "-z",
            "--stdin",
        ];
        command.extend_from_slice(args);
        let mut query = String::from("--\n");
        for path in paths {
            query.push_str(path);
            query.push('\n');
        }
        let wanted: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let Some(answer) = self.ask(&command, query) else {
            return Vec::new();
        };
        answer
            .split('\u{1}')
            .filter_map(|entry| {
                let mut fields = entry.split('\0');
                let commit = commit(&mut fields)?;
                let mut changed: Vec<String> = Vec::new();
                for name in fields.map(|name| name.trim_start_matches('\n')) {
                    for path in owners(name, &wanted) {
                        if !changed.iter().any(|known| known == path) {
                            changed.push(path.to_owned());
                        }
                    }
                }
                Some((commit, changed))
            })
            .collect()
    }

    /// The changes of each of `commits`, with renames detected, as
    /// `git show -M --name-status` prints them: a status and one path, or a
    /// status and two paths for a rename or a copy.
    fn shown(&self, commits: &BTreeSet<String>) -> HashMap<String, Vec<NameStatus>> {
        if commits.is_empty() {
            return HashMap::new();
        }
        let mut command = vec!["show", "-M", "--name-status", "-z", "--format=%x01%h"];
        command.extend(commits.iter().map(String::as_str));
        let Some(answer) = self.ask(&command, String::new()) else {
            return HashMap::new();
        };
        let mut shown = HashMap::new();
        for entry in answer.split('\u{1}').filter(|entry| !entry.is_empty()) {
            let mut fields = entry
                .split('\0')
                .map(|field| field.trim_matches('\n'))
                .filter(|field| !field.is_empty());
            let Some(id) = fields.next() else {
                continue;
            };
            let mut changes = Vec::new();
            while let Some(status) = fields.next() {
                let Some(from) = fields.next() else {
                    break;
                };
                let to = if status.starts_with(['R', 'C']) {
                    fields.next()
                } else {
                    None
                };
                changes.push(NameStatus {
                    status: status.to_owned(),
                    from: from.to_owned(),
                    to: to.map(str::to_owned),
                });
            }
            shown.insert(id.to_owned(), changes);
        }
        shown
    }
}

/// One line of `git show --name-status`.
struct NameStatus {
    status: String,
    from: String,
    to: Option<String>,
}

impl History for GitHistory {
    fn last_commits(&self, paths: &[String]) -> BTreeMap<String, Commit> {
        let mut found = BTreeMap::new();
        for (commit, changed) in self.touched(&["HEAD"], paths) {
            for path in changed {
                found.entry(path).or_insert_with(|| commit.clone());
            }
        }
        found
    }

    fn commits_since(&self, since: &str, paths: &[String]) -> BTreeMap<String, Vec<Commit>> {
        let mut found: BTreeMap<String, Vec<Commit>> = BTreeMap::new();
        for (commit, changed) in self.touched(&[&format!("{since}..HEAD")], paths) {
            for path in changed {
                found.entry(path).or_default().push(commit.clone());
            }
        }
        found
    }

    fn removals(&self, paths: &[String]) -> BTreeMap<String, Removal> {
        let mut last: BTreeMap<String, Commit> = BTreeMap::new();
        for (commit, changed) in self.touched(&["--full-history", "HEAD"], paths) {
            for path in changed {
                last.entry(path).or_insert_with(|| commit.clone());
            }
        }
        let shown = self.shown(&last.values().map(|commit| commit.id.clone()).collect());
        last.into_iter()
            .filter_map(|(path, commit)| {
                let changes = shown.get(&commit.id)?;
                let removal = removal(&path, commit, changes)?;
                Some((path, removal))
            })
            .collect()
    }
}

/// The removal of `path` in `commit`, whose changes are `changes`: every
/// rename the commit made, when it deleted or renamed `path` or a file
/// below it; `None` when it did neither.
fn removal(path: &str, commit: Commit, changes: &[NameStatus]) -> Option<Removal> {
    let inside = format!("{path}/");
    let gone = changes.iter().any(|change| {
        change.status.starts_with(['D', 'R'])
            && (change.from == path || change.from.starts_with(&inside))
    });
    let renames = changes
        .iter()
        .filter_map(|change| {
            let similarity = change.status.strip_prefix('R')?;
            Some(Rename {
                from: change.from.clone(),
                to: change.to.clone()?,
                similarity: similarity.parse().unwrap_or_default(),
            })
        })
        .collect();
    gone.then_some(Removal { commit, renames })
}

/// The paths of `wanted` that `name`, a file a commit changed, is or lies
/// below.
fn owners<'a>(name: &'a str, wanted: &HashSet<&str>) -> impl Iterator<Item = &'a str> {
    let ancestors = name
        .match_indices('/')
        .map(|(slash, _)| &name[..slash])
        .chain(std::iter::once(name));
    ancestors.filter(|path| wanted.contains(path))
}

/// A commit from the first four fields of an entry of [`COMMIT_FORMAT`].
fn commit<'a>(fields: &mut impl Iterator<Item = &'a str>) -> Option<Commit> {
    Some(Commit {
        id: fields.next().filter(|id| !id.is_empty())?.to_owned(),
        author: fields.next()?.to_owned(),
        date: fields.next()?.to_owned(),
        subject: fields.next()?.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_that_finishes_in_time_answers_what_it_wrote() {
        let bytes = answered(&mut Command::new("cat"), "the query\n".to_owned()).unwrap();
        assert_eq!(String::from_utf8(bytes).unwrap(), "the query\n");
    }

    #[test]
    fn a_command_that_fails_answers_nothing() {
        assert_eq!(answered(&mut Command::new("false"), String::new()), None);
    }

    #[test]
    fn a_command_that_is_not_there_answers_nothing() {
        assert_eq!(
            answered(&mut Command::new("anb-no-such-program"), String::new()),
            None
        );
    }

    #[test]
    fn a_command_that_answers_after_one_second_answers_nothing() {
        assert_eq!(
            answered(
                Command::new("sh").args(["-c", "sleep 1.5; echo late"]),
                String::new()
            ),
            None
        );
    }

    /// A wedged git must not outlive the call that asked it: an agent
    /// session runs hundreds of these.
    #[test]
    fn a_command_that_runs_out_of_time_is_killed() {
        let asked = Instant::now();
        assert_eq!(
            answered(Command::new("sh").args(["-c", "sleep 30"]), String::new()),
            None
        );
        assert!(asked.elapsed() < DEADLINE * 2, "{:?}", asked.elapsed());
    }
}
