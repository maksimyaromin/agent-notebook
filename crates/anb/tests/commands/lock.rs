use super::*;
use std::io::{BufRead, BufReader};
use std::process::Stdio;

const LOCK: &str = ".agent-notebook/local/state/lock";

/// The notebook's lock, taken by this test as another writer would hold it.
fn held(repository: &Repository) -> fs::File {
    let path = repository.root().join(LOCK);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = fs::File::create(path).unwrap();
    file.lock().unwrap();
    file
}

/// Starts `args` while the lock is held, waits for the line that says the
/// command waits, then releases the lock and lets the command finish.
fn run_behind_the_lock(repository: &Repository, args: &[&str]) -> (String, Output) {
    let lock = held(repository);
    let mut child = repository
        .command(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut waiting = String::new();
    BufReader::new(child.stderr.take().unwrap())
        .read_line(&mut waiting)
        .unwrap();
    drop(lock);
    let output = child.wait_with_output().unwrap();
    (waiting, output)
}

#[test]
fn a_writer_waits_for_the_lock_and_says_so() {
    let repository = Repository::new();
    let (waiting, added) =
        run_behind_the_lock(&repository, &["add", "note", "Written after the wait"]);
    assert_eq!(waiting, "    Blocking waiting for the notebook lock\n");
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    assert!(repository.exists(".agent-notebook/notes/note.written-after-the-wait.md"));
}

#[test]
fn check_with_fix_waits_for_the_lock_as_well() {
    let repository = Repository::new();
    let (waiting, checked) = run_behind_the_lock(&repository, &["check", "--fix"]);
    assert_eq!(waiting, "    Blocking waiting for the notebook lock\n");
    assert_eq!(checked.status.code(), Some(0), "{checked:?}");
}

#[test]
fn two_writers_at_once_both_succeed_one_after_the_other() {
    let repository = Repository::new();
    repository.write("README.md", "The repository.\n");
    repository.record(
        ".agent-notebook/notes/note.readme.md",
        "The readme",
        "2026-12-03",
        "",
        "",
    );
    let writers: Vec<_> = ["one", "two"]
        .iter()
        .map(|word| {
            repository
                .command(&[
                    "add",
                    "note",
                    &format!("Note {word}"),
                    "--link",
                    "note.readme",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut writer in writers {
        assert!(writer.wait().unwrap().success());
    }
    assert!(repository.exists(".agent-notebook/notes/note.note-one.md"));
    assert!(repository.exists(".agent-notebook/notes/note.note-two.md"));
}
