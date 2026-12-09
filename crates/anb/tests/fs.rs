//! The fs adapter against a real directory: the Storage contract the
//! in-memory twin already specifies, plus what only a filesystem can pose —
//! bytes outside UTF-8 and leftover temp files.

use anb::fs_storage::FsStorage;
use anb_core::{Storage, StorageError};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn storage_in(dir: &TempDir) -> FsStorage {
    FsStorage::new(dir.path().to_owned())
}

#[test]
fn write_then_read_round_trips_bytes() {
    let dir = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    let content = "---\nid: task.demo\n---\nbody\n";
    storage.write("tasks/task.demo.md", content).unwrap();
    assert_eq!(storage.read("tasks/task.demo.md").unwrap(), content);
}

#[test]
fn a_write_replaces_and_leaves_no_temp_file_behind() {
    let dir = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    storage.write("tasks/task.demo.md", "first").unwrap();
    storage.write("tasks/task.demo.md", "second").unwrap();
    assert_eq!(storage.read("tasks/task.demo.md").unwrap(), "second");
    assert_eq!(
        storage.list("tasks").unwrap(),
        vec!["tasks/task.demo.md"],
        "the temp file of the atomic write must be gone"
    );
}

#[cfg(unix)]
#[test]
fn replacing_a_record_preserves_its_permissions() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    storage.write("notes/note.private.md", "first").unwrap();
    let path = dir.path().join("notes/note.private.md");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    storage.write("notes/note.private.md", "second").unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[cfg(unix)]
#[test]
fn an_existing_temporary_symlink_is_never_opened_or_removed() {
    let dir = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    fs::create_dir(dir.path().join("notes")).unwrap();
    let victim = outside.path().join("untouched.txt");
    fs::write(&victim, "original").unwrap();
    let stale = dir
        .path()
        .join(format!("notes/.note.private.md.{}.tmp", std::process::id()));
    std::os::unix::fs::symlink(&victim, &stale).unwrap();
    storage.write("notes/note.private.md", "record").unwrap();
    assert_eq!(fs::read_to_string(&victim).unwrap(), "original");
    assert!(fs::symlink_metadata(&stale).unwrap().is_symlink());
    assert_eq!(storage.read("notes/note.private.md").unwrap(), "record");
}

#[test]
fn list_is_non_recursive_sorted_and_prefixed() {
    let dir = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    storage.write("tasks/task.b.md", "b").unwrap();
    storage.write("tasks/task.a.md", "a").unwrap();
    storage.write("tasks/nested/task.c.md", "c").unwrap();
    assert_eq!(
        storage.list("tasks").unwrap(),
        vec!["tasks/task.a.md", "tasks/task.b.md"],
        "directories are not entries"
    );
}

/// The root is the seam's whole universe, so a link out of it is not a
/// record however sound its target: a file a project commits could
/// otherwise decide what a later `show` prints.
#[cfg(unix)]
#[test]
fn a_symlink_is_no_record_of_the_notebook() {
    let dir = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    storage.write("tasks/task.here.md", "here").unwrap();
    storage.write("elsewhere/task.there.md", "there").unwrap();
    let tasks = dir.path().join("tasks");
    std::os::unix::fs::symlink(
        dir.path().join("elsewhere/task.there.md"),
        tasks.join("task.linked.md"),
    )
    .unwrap();

    assert_eq!(storage.list("tasks").unwrap(), vec!["tasks/task.here.md"]);
    assert_eq!(
        storage.read("tasks/task.linked.md"),
        Err(StorageError::NotFound {
            path: "tasks/task.linked.md".to_owned()
        })
    );
    assert_eq!(storage.exists("tasks/task.linked.md"), Ok(false));
    assert!(storage.write("tasks/task.linked.md", "written").is_err());
    assert_eq!(
        fs::read_to_string(dir.path().join("elsewhere/task.there.md")).unwrap(),
        "there",
        "a write must not travel down a link to a file outside the root"
    );
}

#[cfg(unix)]
#[test]
fn a_symlinked_type_directory_is_no_part_of_the_notebook() {
    let dir = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    fs::write(outside.path().join("task.there.md"), "there").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("tasks")).unwrap();

    assert_eq!(storage.list("tasks").unwrap(), Vec::<String>::new());
    assert_eq!(
        storage.read("tasks/task.there.md"),
        Err(StorageError::NotFound {
            path: "tasks/task.there.md".to_owned()
        })
    );
    assert_eq!(storage.exists("tasks/task.there.md"), Ok(false));
    assert!(storage.write("tasks/task.new.md", "written").is_err());
    assert!(storage.write("tasks/task.there.md", "written").is_err());
    assert!(storage.remove("tasks/task.there.md").is_err());
    let mut behind: Vec<String> = fs::read_dir(outside.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    behind.sort();
    assert_eq!(
        behind,
        vec!["task.there.md"],
        "nothing is added behind the link"
    );
    assert_eq!(
        fs::read_to_string(outside.path().join("task.there.md")).unwrap(),
        "there"
    );
}

/// The temp file is the atomic write's own business: when the rename cannot
/// land, the failure is the caller's to see and the leftover is not.
#[test]
fn a_write_that_cannot_land_leaves_no_temp_file_behind() {
    let dir = TempDir::new().unwrap();
    let mut storage = storage_in(&dir);
    // A directory standing where the record's file belongs: the temp file
    // is written, and no rename can replace a directory with it.
    fs::create_dir_all(dir.path().join("tasks/task.demo.md/inside")).unwrap();
    assert!(storage.write("tasks/task.demo.md", "body").is_err());
    assert_eq!(
        storage.list("tasks").unwrap(),
        Vec::<String>::new(),
        "the temp file of the failed write must be gone"
    );
}

#[test]
fn a_missing_directory_lists_empty() {
    let dir = TempDir::new().unwrap();
    assert_eq!(
        storage_in(&dir).list("tasks").unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn reading_a_missing_path_is_not_found() {
    let dir = TempDir::new().unwrap();
    assert_eq!(
        storage_in(&dir).read("tasks/task.absent.md"),
        Err(StorageError::NotFound {
            path: "tasks/task.absent.md".to_owned()
        })
    );
}

#[test]
fn removing_a_missing_path_is_not_found() {
    let dir = TempDir::new().unwrap();
    assert!(matches!(
        storage_in(&dir).remove("tasks/task.absent.md"),
        Err(StorageError::NotFound { .. })
    ));
}

#[test]
fn bytes_outside_utf8_read_as_the_not_utf8_error() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("tasks")).unwrap();
    fs::write(dir.path().join("tasks/task.demo.md"), [0xFF, 0xFE, 0x00]).unwrap();
    assert_eq!(
        storage_in(&dir).read("tasks/task.demo.md"),
        Err(StorageError::NotUtf8 {
            path: "tasks/task.demo.md".to_owned(),
        })
    );
}

/// `setup` through the real binary: the files an agent reads at session
/// start, written into the project, patched in place, and taken out again
/// leaving no trace of their own.
mod setup {
    use super::*;
    use std::process::{Command, Output};

    fn anb(project: &Path, line: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_anb"))
            .args(line)
            .current_dir(project)
            .env("HOME", project)
            .env_remove("ANB_NOTEBOOK")
            .output()
            .expect("the binary runs")
    }

    fn ok(project: &Path, line: &[&str]) -> String {
        let output = anb(project, line);
        assert!(
            output.status.success(),
            "`anb {}` failed: {}",
            line.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("output is UTF-8")
    }

    fn read(project: &Path, file: &str) -> String {
        fs::read_to_string(project.join(file)).unwrap_or_else(|_| panic!("{file} is there"))
    }

    #[test]
    fn setup_never_changes_the_project_workflow_extension() {
        let project = TempDir::new().unwrap();
        fs::create_dir_all(project.path().join(".agents")).unwrap();
        let workflow = "# Project workflow\n\nKeep external issue status in the issue tracker.\n";
        fs::write(project.path().join(".agents/anb.md"), workflow).unwrap();

        for remove in [false, false, true] {
            let mut args = vec![
                "setup",
                "--agent",
                "claude-code",
                "--agent",
                "codex",
                "--agent",
                "agents-md",
            ];
            if remove {
                args.push("--remove");
            }
            ok(project.path(), &args);
            assert_eq!(read(project.path(), ".agents/anb.md"), workflow);
        }
    }
}

/// The skill through the real binary: rendered into a directory, checked
/// against it, and installed by setup where each agent looks.
mod skill {
    use super::*;
    use std::process::{Command, Output};

    fn anb(project: &Path, line: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_anb"))
            .args(line)
            .current_dir(project)
            .env("HOME", project)
            .env_remove("ANB_NOTEBOOK")
            .output()
            .expect("the binary runs")
    }

    #[test]
    fn removal_takes_only_the_directories_it_emptied() {
        let project = TempDir::new().unwrap();
        anb(
            project.path(),
            &["setup", "--agent", "claude-code", "--agent", "codex"],
        );
        let in_references = project.path().join(".claude/skills/anb/references/mine.md");
        let in_skill = project.path().join(".agents/skills/anb/mine.md");
        fs::write(&in_references, "mine\n").unwrap();
        fs::write(&in_skill, "mine\n").unwrap();

        let removed = anb(
            project.path(),
            &[
                "setup",
                "--agent",
                "claude-code",
                "--agent",
                "codex",
                "--agent",
                "agents-md",
                "--remove",
            ],
        );
        assert!(removed.status.success());
        assert!(in_references.exists(), "a stray file keeps its directory");
        assert!(in_skill.exists(), "a stray file keeps the skill directory");
        assert!(
            !project
                .path()
                .join(".agents/skills/anb/references")
                .exists()
        );
        assert!(
            !project
                .path()
                .join(".claude/skills/anb/references/commands.md")
                .exists(),
            "the generated files are gone around the stray one"
        );
    }
}
