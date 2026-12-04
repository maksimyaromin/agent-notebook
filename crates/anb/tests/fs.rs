//! The fs adapter against a real directory: the Storage contract the
//! in-memory twin already specifies, plus what only a filesystem can pose —
//! bytes outside UTF-8, leftover temp files, and where the root resolves.

use anb::fs_storage::{FsStorage, notebook_root, resolve_root};
use anb_core::{Storage, StorageError};
use std::ffi::OsStr;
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

/// The leaf guard refuses a record that is a link; a directory is walked
/// through without asking. A `tasks` linked out of the root, committed to
/// a project, would have every listing read files the notebook never wrote
/// and every write land outside it — so the root is refused for what it is.
#[cfg(unix)]
#[test]
fn a_root_whose_directory_is_a_link_is_no_notebook() {
    let archive = anb_core::format1::ARCHIVE_DIR;
    for linked in [
        anb_core::format1::RecordType::Task.directory().to_owned(),
        archive.to_owned(),
        format!(
            "{archive}/{}",
            anb_core::format1::RecordType::Note.directory()
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let root = dir.path().join("notebook");
        let outside = dir.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::create_dir_all(root.join(&linked).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&outside, root.join(&linked)).unwrap();

        assert_eq!(
            anb::fs_storage::unusable_root(&root),
            Some(format!(
                "notebook: {} is a link, not a notebook directory",
                root.join(&linked).display()
            )),
            "a linked `{linked}` must not pass as the notebook's own"
        );
    }
}

/// The root itself is the caller's to place — a notebook may be a link
/// into a dotfile tree, and the lock the writers take is per-inode, so it
/// serializes through one either way. Only a directory *inside* the root
/// is the notebook's own.
#[cfg(unix)]
#[test]
fn a_root_that_is_itself_a_link_is_a_notebook_like_any_other() {
    let dir = TempDir::new().unwrap();
    let real = dir.path().join("elsewhere");
    fs::create_dir_all(real.join("tasks")).unwrap();
    let root = dir.path().join("notebook");
    std::os::unix::fs::symlink(&real, &root).unwrap();

    assert_eq!(anb::fs_storage::unusable_root(&root), None);
    let mut storage = FsStorage::new(root.clone());
    storage.write("tasks/task.demo.md", "body").unwrap();
    assert_eq!(storage.read("tasks/task.demo.md").unwrap(), "body");
}

/// A notebook path that names a file is refused for what it is, rather
/// than through the first write's "File exists".
#[test]
fn a_root_that_names_a_file_is_no_notebook() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("notes.md");
    std::fs::write(&file, "not a notebook").unwrap();
    assert_eq!(
        anb::fs_storage::unusable_root(&file),
        Some(format!(
            "notebook: {} is a file, not a notebook directory",
            file.display()
        ))
    );
    assert_eq!(anb::fs_storage::unusable_root(dir.path()), None);
    assert_eq!(
        anb::fs_storage::unusable_root(&dir.path().join("not-yet")),
        None,
        "a notebook that does not exist yet is not a file"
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

mod root_resolution {
    use super::*;

    #[test]
    fn a_notebook_ancestor_inside_the_repository_wins() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".git")).unwrap();
        fs::create_dir_all(dir.path().join("a/.agent-notebook")).unwrap();
        fs::create_dir_all(dir.path().join("a/b")).unwrap();
        assert_eq!(
            resolve_root(&dir.path().join("a/b")),
            dir.path().join("a/.agent-notebook")
        );
    }

    /// A git worktree and a submodule carry `.git` as a file naming the
    /// real directory. It anchors a project exactly as the directory does —
    /// walking past it would put the notebook in whatever sits above.
    #[test]
    fn a_git_file_anchors_the_project_like_a_git_directory() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("a/b")).unwrap();
        fs::write(
            dir.path().join("a/.git"),
            "gitdir: /elsewhere/.git/worktrees/a\n",
        )
        .unwrap();
        assert_eq!(
            resolve_root(&dir.path().join("a/b")),
            dir.path().join("a/.agent-notebook")
        );
    }

    #[test]
    fn without_a_notebook_the_repository_root_hosts_it() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".git")).unwrap();
        fs::create_dir_all(dir.path().join("a/b")).unwrap();
        assert_eq!(
            resolve_root(&dir.path().join("a/b")),
            dir.path().join(".agent-notebook")
        );
    }

    #[test]
    fn the_walk_never_crosses_the_repository_boundary() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".agent-notebook")).unwrap();
        fs::create_dir_all(dir.path().join("a/.git")).unwrap();
        fs::create_dir_all(dir.path().join("a/b")).unwrap();
        assert_eq!(
            resolve_root(&dir.path().join("a/b")),
            dir.path().join("a/.agent-notebook"),
            "a notebook above the repository is another project's"
        );
    }

    #[test]
    fn without_a_repository_the_start_directory_hosts_it() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("a")).unwrap();
        assert_eq!(
            resolve_root(&dir.path().join("a")),
            dir.path().join("a/.agent-notebook")
        );
    }

    #[test]
    fn an_empty_flag_still_outranks_the_environment() {
        let dir = TempDir::new().unwrap();
        assert_eq!(
            notebook_root(
                dir.path(),
                Some(Path::new("")),
                false,
                None,
                Some(OsStr::new("ignored"))
            )
            .unwrap(),
            dir.path(),
            "a named root is the caller's word, however little of it there is"
        );
    }

    #[test]
    fn a_named_root_outranks_the_environment_and_the_default() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".agent-notebook")).unwrap();
        assert_eq!(
            notebook_root(
                dir.path(),
                Some(Path::new("elsewhere/notes")),
                false,
                None,
                Some(OsStr::new("ignored")),
            )
            .unwrap(),
            dir.path().join("elsewhere/notes")
        );
    }

    #[test]
    fn a_relative_environment_root_anchors_on_the_project_not_the_caller() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".git")).unwrap();
        fs::create_dir_all(dir.path().join("a/b")).unwrap();
        assert_eq!(
            notebook_root(
                &dir.path().join("a/b"),
                None,
                false,
                None,
                Some(OsStr::new(".tmp/private"))
            )
            .unwrap(),
            dir.path().join(".tmp/private"),
            "one export names one notebook, wherever it is read from"
        );
    }

    #[test]
    fn the_environment_outranks_the_default() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".agent-notebook")).unwrap();
        assert_eq!(
            notebook_root(
                dir.path(),
                None,
                false,
                None,
                Some(OsStr::new(".tmp/private"))
            )
            .unwrap(),
            dir.path().join(".tmp/private")
        );
    }

    #[test]
    fn an_absolute_choice_is_taken_whole() {
        let dir = TempDir::new().unwrap();
        let away = TempDir::new().unwrap();
        assert_eq!(
            notebook_root(dir.path(), Some(away.path()), false, None, None).unwrap(),
            away.path(),
            "a notebook may live outside the project entirely"
        );
    }

    #[test]
    fn an_empty_choice_is_no_choice() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".git")).unwrap();
        assert_eq!(
            notebook_root(dir.path(), None, false, None, Some(OsStr::new(""))).unwrap(),
            dir.path().join(".agent-notebook"),
            "an unset variable often arrives as an empty one"
        );
    }
}

/// The user's notebook: a second root in the home directory, holding the
/// knowledge that outlives any one repository.
///
/// `HOME` is what `--global` resolves against on this platform, so every
/// case here poses it directly.
#[cfg(unix)]
mod the_users_notebook {
    use super::*;

    #[test]
    fn the_global_scope_names_the_notebook_in_the_users_home() {
        let home = Path::new("/home/reader");
        assert_eq!(
            notebook_root(Path::new("/work/project"), None, true, Some(home), None),
            Ok(home.join(".agent-notebook"))
        );
    }

    /// The flag rung outranks the environment, and `--global` shares it.
    #[test]
    fn the_global_scope_outranks_an_exported_root() {
        let home = Path::new("/home/reader");
        assert_eq!(
            notebook_root(
                Path::new("/work/project"),
                None,
                true,
                Some(home),
                Some(OsStr::new(".tmp/private")),
            ),
            Ok(home.join(".agent-notebook"))
        );
    }

    #[test]
    fn without_the_flag_the_home_decides_nothing() {
        let project = Path::new("/work/project");
        assert_eq!(
            notebook_root(project, None, false, Some(Path::new("/home/reader")), None),
            Ok(project.join(".agent-notebook")),
            "a home is where --global points, not a rung of its own"
        );
    }

    /// Two ways to name one root are one choice made twice, and a caller
    /// who made both is told which two collided rather than given a silent
    /// winner.
    #[test]
    fn naming_a_path_and_the_global_scope_at_once_is_refused() {
        let refused = notebook_root(
            Path::new("/work/project"),
            Some(Path::new("elsewhere")),
            true,
            Some(Path::new("/home/reader")),
            None,
        )
        .expect_err("a contradiction is refused, not ranked");
        assert!(
            refused.contains("--notebook") && refused.contains("--global"),
            "the refusal names both flags: {refused}"
        );
    }

    #[test]
    fn the_global_scope_needs_a_home_to_resolve_against() {
        assert!(
            notebook_root(Path::new("/work/project"), None, true, None, None).is_err(),
            "with no home there is no user's notebook to name"
        );
    }

    /// A home is exported once and outlives every `cd`, exactly like
    /// `ANB_NOTEBOOK`. A relative one read from the working directory would
    /// make `--global` a different notebook in every directory — and would
    /// put the user's private records inside whatever repository they
    /// happened to stand in.
    #[test]
    fn a_relative_home_names_no_users_notebook() {
        assert!(
            notebook_root(
                Path::new("/work/project"),
                None,
                true,
                Some(Path::new("myhome")),
                None,
            )
            .is_err(),
            "one export names one notebook, wherever it is read from"
        );
    }
}

/// Settling proofs against a real repository and a real working tree.
mod reconciliation {
    use super::*;
    use anb::format1::reconcile::lost_proofs;
    use anb_core::format1::CitedProof;
    use std::process::Command;

    fn cited(kind: &str, target: &str) -> CitedProof {
        CitedProof {
            record: "task.shipped".to_owned(),
            kind: kind.to_owned(),
            target: target.to_owned(),
        }
    }

    fn git(dir: &TempDir, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(dir.path())
            .output()
            .expect("git runs");
        String::from_utf8(output.stdout).expect("git speaks UTF-8")
    }

    /// A repository with one commit, and the sha it made. `history` goes
    /// into the commit, so two repositories never coincide on a sha.
    fn a_repository_of(history: &str) -> (TempDir, String) {
        let dir = TempDir::new().unwrap();
        git(&dir, &["init", "-q", "."]);
        git(&dir, &["config", "user.email", "t@e.st"]);
        git(&dir, &["config", "user.name", "T"]);
        fs::write(dir.path().join("f.txt"), history).unwrap();
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-qm", history]);
        let sha = git(&dir, &["rev-parse", "HEAD"]).trim().to_owned();
        (dir, sha)
    }

    fn a_repository() -> (TempDir, String) {
        a_repository_of("one")
    }

    #[test]
    fn a_commit_the_repository_has_is_not_lost() {
        let (dir, sha) = a_repository();
        assert_eq!(lost_proofs(dir.path(), &[cited("sha", &sha)]), vec![]);
    }

    #[test]
    fn a_commit_the_repository_never_had_is_lost() {
        let (dir, _) = a_repository();
        let gone = cited("sha", "f00dfeedf00dfeedf00dfeedf00dfeedf00dfeed");
        assert_eq!(
            lost_proofs(dir.path(), std::slice::from_ref(&gone)),
            vec![gone]
        );
    }

    #[test]
    fn each_answer_stays_with_the_proof_that_asked_it() {
        let (dir, sha) = a_repository();
        let asked = [
            cited("sha", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            cited("sha", &sha),
            cited("sha", "not-a-sha-at-all"),
        ];
        assert_eq!(
            lost_proofs(dir.path(), &asked),
            vec![asked[0].clone(), asked[2].clone()],
            "the present one in the middle must not shift the answers around it"
        );
    }

    #[test]
    fn more_proofs_than_a_pipe_holds_still_answer() {
        let (dir, sha) = a_repository();
        // Well past a pipe buffer: the query cannot be written and the
        // answers read on one thread without both ends blocking.
        let mut asked: Vec<CitedProof> = (0..4000)
            .map(|n| cited("sha", &format!("{n:040}")))
            .collect();
        asked.push(cited("sha", &sha));
        assert_eq!(
            lost_proofs(dir.path(), &asked).len(),
            4000,
            "every absent one is named, and the present one is not"
        );
    }

    #[test]
    fn a_report_is_settled_by_the_working_tree() {
        let (dir, _) = a_repository();
        fs::create_dir_all(dir.path().join("notes")).unwrap();
        fs::write(dir.path().join("notes/there.md"), "the report").unwrap();
        let gone = cited("report", "notes/gone.md");
        assert_eq!(
            lost_proofs(
                &dir.path().join(".agent-notebook"),
                &[cited("report", "notes/there.md"), gone.clone()]
            ),
            vec![gone],
            "a file left where it lies is a claim a stat settles"
        );
    }

    #[test]
    fn a_report_path_is_read_from_the_project_not_the_notebook_directory() {
        let (dir, _) = a_repository();
        fs::create_dir_all(dir.path().join("reports")).unwrap();
        fs::write(dir.path().join("reports/r.md"), "the report").unwrap();
        assert_eq!(
            lost_proofs(
                &dir.path().join("elsewhere/notebook"),
                &[cited("report", "reports/r.md")]
            ),
            vec![],
            "a path in a record outlives the shell that typed it; the project is the base"
        );
    }

    #[test]
    fn a_proof_nothing_here_can_settle_is_left_alone() {
        let (dir, _) = a_repository();
        assert_eq!(
            lost_proofs(dir.path(), &[cited("pr", "https://example.com/pull/7")]),
            vec![],
            "silence means not known to be lost, never verified"
        );
    }

    #[test]
    fn a_notebook_outside_any_repository_diverges_from_nothing() {
        let loose = TempDir::new().unwrap();
        assert_eq!(
            lost_proofs(loose.path(), &[cited("sha", "f00dfeed")]),
            vec![],
            "with no repository to ask, an accusation would be invented"
        );
    }

    #[test]
    fn the_repository_asked_is_the_notebook_s_own() {
        let (home, sha) = a_repository_of("the notebook's own history");
        let (elsewhere, _) = a_repository_of("a different project entirely");
        assert_eq!(
            lost_proofs(home.path(), &[cited("sha", &sha)]),
            vec![],
            "the commit is in the notebook's repository, wherever the caller stands"
        );
        assert_eq!(
            lost_proofs(elsewhere.path(), &[cited("sha", &sha)]).len(),
            1,
            "and another repository genuinely does not have it"
        );
    }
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
