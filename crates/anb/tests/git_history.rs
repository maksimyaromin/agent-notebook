//! The history of a git repository as the check asks it: several paths in
//! one question, each answered as if it had been asked alone.

use anb::git::GitHistory;
use anb_core::history::History;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", root)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// Commits every change with `subject` and answers its abbreviated hash.
fn commit(root: &Path, subject: &str) -> String {
    git(root, &["add", "--all"]);
    git(
        root,
        &[
            "-c",
            "user.name=Alice Baker",
            "-c",
            "user.email=alice@example.com",
            "commit",
            "--quiet",
            "--no-gpg-sign",
            "--message",
            subject,
        ],
    );
    git(root, &["log", "-1", "--format=%h"]).trim().to_owned()
}

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// A repository whose first commit writes `a.rs`, `b.rs` and `c.rs`, and
/// whose later commits change `a.rs` twice and `b.rs` once.
fn three_files() -> (TempDir, Vec<String>) {
    let directory = TempDir::new().unwrap();
    let root = directory.path();
    git(root, &["init", "--quiet", "--initial-branch=main"]);
    for name in ["a.rs", "b.rs", "c.rs"] {
        write(root, name, "first\n");
    }
    let start = commit(root, "start");
    write(root, "a.rs", "second\n");
    let a1 = commit(root, "change a");
    write(root, "b.rs", "second\n");
    let b1 = commit(root, "change b");
    write(root, "a.rs", "third\n");
    let a2 = commit(root, "change a again");
    (directory, vec![start, a1, b1, a2])
}

#[test]
fn the_commits_since_a_commit_are_answered_for_each_path() {
    let (directory, commits) = three_files();
    let history = GitHistory::open(directory.path()).unwrap();
    let answer = history.commits_since(&commits[0], &paths(&["a.rs", "b.rs", "c.rs"]));
    let ids = |path: &str| -> Vec<String> {
        answer
            .get(path)
            .map(|found| found.iter().map(|commit| commit.id.clone()).collect())
            .unwrap_or_default()
    };
    assert_eq!(
        (ids("a.rs"), ids("b.rs"), ids("c.rs")),
        (
            vec![commits[3].clone(), commits[1].clone()],
            vec![commits[2].clone()],
            vec![]
        )
    );
}

#[test]
fn the_last_commit_is_answered_for_each_path() {
    let (directory, commits) = three_files();
    let history = GitHistory::open(directory.path()).unwrap();
    let answer = history.last_commits(&paths(&["a.rs", "b.rs", "c.rs", "never.rs"]));
    let ids: Vec<(&str, &str)> = answer
        .iter()
        .map(|(path, commit)| (path.as_str(), commit.id.as_str()))
        .collect();
    assert_eq!(
        ids,
        [
            ("a.rs", commits[3].as_str()),
            ("b.rs", commits[2].as_str()),
            ("c.rs", commits[0].as_str())
        ]
    );
}

#[test]
fn a_renamed_and_a_deleted_path_are_answered_together() {
    let (directory, _) = three_files();
    let root = directory.path();
    git(root, &["mv", "b.rs", "d.rs"]);
    git(root, &["rm", "--quiet", "c.rs"]);
    let removed = commit(root, "rename b and delete c");
    let history = GitHistory::open(root).unwrap();
    let answer = history.removals(&paths(&["b.rs", "c.rs", "a.rs"]));
    let renamed = |path: &str| -> Option<(String, Vec<(String, String)>)> {
        let removal = answer.get(path)?;
        let renames = removal
            .renames
            .iter()
            .map(|rename| (rename.from.clone(), rename.to.clone()))
            .collect();
        Some((removal.commit.id.clone(), renames))
    };
    let pair = vec![("b.rs".to_owned(), "d.rs".to_owned())];
    assert_eq!(
        (renamed("b.rs"), renamed("c.rs"), renamed("a.rs")),
        (
            Some((removed.clone(), pair.clone())),
            Some((removed, pair)),
            None
        )
    );
}

#[test]
fn a_shallow_clone_has_no_history() {
    let (directory, _) = three_files();
    let target = TempDir::new().unwrap();
    let url = format!("file://{}", directory.path().display());
    git(
        target.path(),
        &["clone", "--quiet", "--depth", "1", &url, "shallow"],
    );
    assert!(GitHistory::open(&target.path().join("shallow")).is_none());
}

#[test]
fn a_question_git_fails_to_answer_leaves_the_history_not_answered_in_full() {
    let (directory, _) = three_files();
    let history = GitHistory::open(directory.path()).unwrap();
    history.last_commits(&paths(&["a.rs"]));
    assert!(history.answered_all());
    history.commits_since("0000000", &paths(&["a.rs"]));
    assert!(!history.answered_all());
}
