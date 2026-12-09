//! What the host asks git.
//!
//! A git call ends when git exits, and its answer is what it printed when it
//! exits with success. Only `anb hook` bounds the calls: it answers under a
//! contract to fail soft within its own deadline, so it sets an end with
//! [`end_by`], kills every git still running then, and waits with
//! [`wait_for_calls`] until none is left before it exits.

use crate::catalog;
use anb_core::history::{Commit, History, Removal, Rename};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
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

/// Where git keeps a file of the git directory, or why it did not say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitPath {
    Found(PathBuf),
    /// No directory from the root up holds `.git`.
    NoRepository,
    /// As [`Uncommitted::Failed`]; `detail` is `None` as well when the
    /// path git printed is not UTF-8.
    Failed {
        detail: Option<String>,
    },
}

/// [`git_path`] for the hook `name`, with the reason when git gives none.
#[must_use]
pub fn hook_path(root: &Path, name: &str) -> GitPath {
    let ran = ran(
        Command::new("git")
            .current_dir(root)
            .args(["rev-parse", "--git-path", name]),
        String::new(),
    );
    match ran.map(String::from_utf8) {
        Ok(Ok(path)) => GitPath::Found(PathBuf::from(path.trim())),
        Ok(Err(_)) => GitPath::Failed { detail: None },
        Err(failure) => failed(root, failure, GitPath::NoRepository, |detail| {
            GitPath::Failed { detail }
        }),
    }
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

/// How often a call with an end checks whether its git has exited. Short
/// enough to cost a fast answer almost nothing, long enough not to spin.
const POLL: Duration = Duration::from_millis(2);

/// The instant after which no git call of this process runs; unset, calls
/// run until git exits.
static END: Mutex<Option<Instant>> = Mutex::new(None);

/// The git calls of this process that have not returned.
static CALLS: AtomicUsize = AtomicUsize::new(0);

/// Ends every git call of this process that starts from now on by `end`:
/// a call still running then is killed and answers nothing, and a call
/// asked later answers nothing without starting git. A call keeps the end
/// that was set when it started.
pub fn end_by(end: Instant) {
    if let Ok(mut set) = END.lock() {
        *set = Some(end);
    }
}

/// Waits until no git call of this process is running. Once the end set by
/// [`end_by`] has passed, that takes no longer than killing the calls still
/// running; without an end it waits for them to finish.
pub fn wait_for_calls() {
    while CALLS.load(Ordering::SeqCst) > 0 {
        std::thread::sleep(POLL);
    }
}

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

/// What git says of the changes it has not committed under some paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uncommitted {
    /// Their paths from the repository root, untracked files included, in
    /// the order git lists them.
    Files(Vec<String>),
    /// No directory from the root up holds `.git`.
    NoRepository,
    /// git did not start, or failed in a repository: `detail` is its first
    /// error line or why it did not start, `None` when it printed nothing.
    Failed { detail: Option<String> },
}

/// The changes git has not committed under `paths` in the repository at
/// `root`. A path is absolute or from `root`. A file name git prints in
/// bytes that are not UTF-8 is read with each such byte replaced.
#[must_use]
pub fn uncommitted(root: &Path, paths: &[PathBuf]) -> Uncommitted {
    let ran = ran(
        Command::new("git")
            .current_dir(root)
            .args(["status", "--porcelain", "-z", "--untracked-files=all", "--"])
            .args(paths),
        String::new(),
    );
    match ran {
        Ok(bytes) => Uncommitted::Files(status_paths(&bytes)),
        Err(failure) => failed(root, failure, Uncommitted::NoRepository, |detail| {
            Uncommitted::Failed { detail }
        }),
    }
}

/// Whether git reads the repository at `root`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    Repository,
    /// No directory from the root up holds `.git`.
    NoRepository,
    /// As [`Uncommitted::Failed`].
    Failed {
        detail: Option<String>,
    },
}

/// Whether git reads the repository at `root`, asked once for the files
/// of the notebook's directory in the index: a damaged index and a
/// repository of another owner fail it, as git missing from `PATH` does.
#[must_use]
pub fn probe(root: &Path) -> Probe {
    let ran = ran(
        Command::new("git").current_dir(root).args([
            "ls-files",
            "-z",
            "--cached",
            "--",
            crate::fs_storage::NOTEBOOK_DIR,
        ]),
        String::new(),
    );
    match ran {
        Ok(_) => Probe::Repository,
        Err(failure) => failed(root, failure, Probe::NoRepository, |detail| Probe::Failed {
            detail,
        }),
    }
}

/// What a git call at `root` that gave no answer means: `no_repository`
/// where no directory from `root` up holds `.git`, else
/// `failed_in_repository` with git's first error line or why git did not
/// start, `None` when git printed nothing or the end came first.
fn failed<T>(
    root: &Path,
    failure: Failure,
    no_repository: T,
    failed_in_repository: impl FnOnce(Option<String>) -> T,
) -> T {
    if !crate::fs_storage::in_repository(root) {
        return no_repository;
    }
    failed_in_repository(match failure {
        Failure::NotStarted(error) => Some(catalog::git_did_not_start(&error.to_string())),
        Failure::Exited { line } => line,
        Failure::Late => None,
    })
}

/// The paths of `git status --porcelain -z`: each entry is a code of two
/// letters, a space and the path, and a rename or a copy is followed by an
/// entry of the path it came from.
fn status_paths(bytes: &[u8]) -> Vec<String> {
    let status = String::from_utf8_lossy(bytes);
    let mut paths = Vec::new();
    let mut entries = status.split('\0').filter(|entry| !entry.is_empty());
    while let Some(entry) = entries.next() {
        let Some((code, changed)) = entry.split_at_checked(3) else {
            continue;
        };
        paths.push(changed.to_owned());
        if code.starts_with(['R', 'C']) {
            entries.next();
        }
    }
    paths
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
/// successfully, by the end [`end_by`] set if it set one.
pub(crate) fn answered(command: &mut Command, query: String) -> Option<Vec<u8>> {
    let _call = Call::begin();
    let end = END.lock().ok().and_then(|end| *end);
    answered_by(command, query, end)
}

/// [`answered`], with the reason of a command that gave no answer.
fn ran(command: &mut Command, query: String) -> Result<Vec<u8>, Failure> {
    let _call = Call::begin();
    let end = END.lock().ok().and_then(|end| *end);
    ran_by(command, query, end)
}

/// One git call counted in [`CALLS`] from its start until it returns.
struct Call;

impl Call {
    /// Counts the call before [`answered_by`] reads the end, so that
    /// [`wait_for_calls`] either sees this call or this call sees the end
    /// and starts no git.
    fn begin() -> Call {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Call
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        CALLS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// What `command` writes to stdout when it is given `query` and finishes
/// successfully; `None` for every other outcome, including a child still
/// running at `end`, which is killed then, and a call made once `end` has
/// passed, which starts nothing. With no `end` the call waits for the
/// child however long it runs. The child never asks for credentials on
/// a terminal, so a git that would wait for a person fails instead.
///
/// The query and the answer travel on their own threads because git stops
/// reading once its own output backs up: sharing a thread with either one
/// is how the two block forever.
fn answered_by(command: &mut Command, query: String, end: Option<Instant>) -> Option<Vec<u8>> {
    ran_by(command, query, end).ok()
}

/// Why a command [`ran_by`] ran gave no answer.
enum Failure {
    /// It did not start, for the system's reason.
    NotStarted(std::io::Error),
    /// It exited with an error; `line` is the first line it wrote to
    /// standard error, `None` when it wrote none.
    Exited { line: Option<String> },
    /// The end came before it finished, or before it started.
    Late,
}

/// [`answered_by`], with the reason of a command that gave no answer.
fn ran_by(command: &mut Command, query: String, end: Option<Instant>) -> Result<Vec<u8>, Failure> {
    if end.is_some_and(|end| Instant::now() >= end) {
        return Err(Failure::Late);
    }
    let mut child = command
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(Failure::NotStarted)?;
    let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
    let (Some(mut asking), Some(answering), Some(complaining)) = pipes else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(Failure::Exited { line: None });
    };
    std::thread::spawn(move || asking.write_all(query.as_bytes()));
    let reader = std::thread::spawn(move || read_all(answering));
    let complaint = std::thread::spawn(move || read_all(complaining));
    let finished = |status: std::process::ExitStatus| {
        if status.success() {
            return Ok(reader.join().unwrap_or_default());
        }
        let text = complaint.join().unwrap_or_default();
        let line = String::from_utf8_lossy(&text)
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned);
        Err(Failure::Exited { line })
    };

    let Some(end) = end else {
        return match child.wait() {
            Ok(status) => finished(status),
            Err(_) => Err(Failure::Exited { line: None }),
        };
    };
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return finished(status),
            Ok(None) if Instant::now() < end => std::thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Failure::Late);
            }
        }
    }
}

fn read_all(mut pipe: impl std::io::Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = pipe.read_to_end(&mut bytes);
    bytes
}

/// The history of the repository at `root`: the production adapter of the
/// History seam.
#[derive(Debug, Clone)]
pub struct GitHistory {
    root: PathBuf,
    failed: Cell<bool>,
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
            failed: Cell::new(false),
        };
        let shallow = history.ask(&["rev-parse", "--is-shallow-repository"], String::new())?;
        (shallow.trim() == "false").then_some(history)
    }

    fn ask(&self, args: &[&str], query: String) -> Option<String> {
        let answer = answered(
            Command::new("git").current_dir(&self.root).args(args),
            query,
        )
        .and_then(|bytes| String::from_utf8(bytes).ok());
        if answer.is_none() {
            self.failed.set(true);
        }
        answer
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

    fn none_failed(&self) -> bool {
        !self.failed.get()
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
    fn a_command_asked_with_no_end_answers_however_late_it_finishes() {
        let bytes = answered_by(
            Command::new("sh").args(["-c", "sleep 1.5; echo late"]),
            String::new(),
            None,
        )
        .unwrap();
        assert_eq!(String::from_utf8(bytes).unwrap(), "late\n");
    }

    #[test]
    fn a_command_still_running_at_the_end_is_killed_and_answers_nothing() {
        let asked = Instant::now();
        assert_eq!(
            answered_by(
                Command::new("sh").args(["-c", "sleep 30"]),
                String::new(),
                Some(asked + Duration::from_millis(100)),
            ),
            None
        );
        assert!(
            asked.elapsed() < Duration::from_secs(5),
            "{:?}",
            asked.elapsed()
        );
    }

    #[test]
    fn a_command_runs_with_git_s_terminal_prompt_switched_off() {
        let bytes = answered_by(
            Command::new("sh").args(["-c", "printf %s \"$GIT_TERMINAL_PROMPT\""]),
            String::new(),
            None,
        )
        .unwrap();
        assert_eq!(String::from_utf8(bytes).unwrap(), "0");
    }
}
