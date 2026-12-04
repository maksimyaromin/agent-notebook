//! What the host asks git, and the deadline it asks under.
//!
//! Every answer is a convenience: an identity to sign a new record with,
//! whether a cited commit still exists, the commits a check names. None is
//! worth waiting on without end — a writer asks with the notebook locked, and the session
//! hook asks under a contract to fail soft — so a git that does not answer
//! in time is killed and has answered nothing.

use anb_core::history::{Commit, History, Removal, Rename};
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

/// Long enough for any answer git reads off a local disk, short enough that
/// a wedged one is a pause and not a hang.
pub(crate) const DEADLINE: Duration = Duration::from_secs(2);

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

/// A commit's abbreviated hash, author, date and subject, one field each.
const COMMIT_FORMAT: &str = "--format=%h%x00%an%x00%ad%x00%s";

impl GitHistory {
    /// The history of the repository at `root`; `None` where there is none
    /// to ask: no git, or a shallow clone, whose oldest commit stands in for
    /// all that came before it.
    #[must_use]
    pub fn open(root: &Path) -> Option<Self> {
        let history = GitHistory {
            root: root.to_path_buf(),
        };
        let shallow = history.ask(&["rev-parse", "--is-shallow-repository"])?;
        (shallow.trim() == "false").then_some(history)
    }

    fn ask(&self, args: &[&str]) -> Option<String> {
        let bytes = answered(
            Command::new("git").current_dir(&self.root).args(args),
            String::new(),
        )?;
        String::from_utf8(bytes).ok()
    }

    fn commits(&self, args: &[&str]) -> Vec<Commit> {
        let mut command = vec!["log", COMMIT_FORMAT, "--date=short"];
        command.extend_from_slice(args);
        self.ask(&command)
            .map(|answer| answer.lines().filter_map(commit).collect())
            .unwrap_or_default()
    }
}

impl History for GitHistory {
    fn last_commit(&self, path: &str) -> Option<Commit> {
        self.commits(&["-1", "--", path]).into_iter().next()
    }

    fn commits_since(&self, path: &str, since: &str) -> Vec<Commit> {
        self.commits(&[&format!("{since}..HEAD"), "--", path])
    }

    fn removal(&self, path: &str) -> Option<Removal> {
        let last = self
            .commits(&["--full-history", "-1", "--", path])
            .into_iter()
            .next()?;
        let changes = self.ask(&["show", "-M", "--name-status", "-z", "--format=", &last.id])?;
        let inside = format!("{path}/");
        let mut gone = false;
        let mut renames = Vec::new();
        let mut fields = changes.split('\0').filter(|field| !field.is_empty());
        while let Some(status) = fields.next() {
            let (from, to) = match status.as_bytes().first() {
                Some(b'R' | b'C') => (fields.next()?, fields.next()),
                _ => (fields.next()?, None),
            };
            if status.starts_with(['D', 'R']) && (from == path || from.starts_with(&inside)) {
                gone = true;
            }
            if let (Some(to), Some(similarity)) = (to, status.strip_prefix('R')) {
                renames.push(Rename {
                    from: from.to_owned(),
                    to: to.to_owned(),
                    similarity: similarity.parse().unwrap_or_default(),
                });
            }
        }
        gone.then_some(Removal {
            commit: last,
            renames,
        })
    }
}

/// A commit from one line of [`COMMIT_FORMAT`].
fn commit(line: &str) -> Option<Commit> {
    let mut fields = line.splitn(4, '\0');
    Some(Commit {
        id: fields.next()?.to_owned(),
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
