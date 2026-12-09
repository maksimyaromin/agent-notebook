//! Every command in a repository where git fails: a damaged index, a
//! repository of another owner, or no git on `PATH`.

use super::*;
use serde_json::Value;

/// What the `git` of [`failing_git`] prints before it exits with 128.
pub const GIT_LINE: &str = "fatal: detected dubious ownership in repository";

const DECISION: &str = "decision.amounts-are-whole-cents";
const TASK: &str = "task.round-the-totals";
const NOTE: &str = "note.totals-were-rounded-down";

/// A directory holding one program, a `git` that prints [`GIT_LINE`] and
/// exits with 128, as git does in a repository another user owns.
#[cfg(unix)]
pub fn failing_git() -> TempDir {
    use std::os::unix::fs::PermissionsExt as _;
    let programs = TempDir::new().unwrap();
    let git = programs.path().join("git");
    fs::write(
        &git,
        format!("#!/bin/sh\necho '{GIT_LINE}' >&2\nexit 128\n"),
    )
    .unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    // The first run of a newly written executable can take most of a second
    // while the system checks it; that run is this one, not the command's.
    let _ = Command::new(&git).output();
    programs
}

/// A committed repository with a decision bound to `src/a.rs` and a task.
fn committed() -> Repository {
    let repository = Repository::new();
    repository.write("src/a.rs", "pub const CENTS: u32 = 100;\n");
    repository.record(
        &format!(".agent-notebook/decisions/{DECISION}.md"),
        "Amounts are whole cents",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        &format!(".agent-notebook/tasks/{TASK}.md"),
        "Round the totals",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        &format!(".agent-notebook/notes/{NOTE}.md"),
        "Totals were rounded down",
        "2026-11-20",
        "",
        "",
    );
    for args in [&["bind", DECISION, "src/a.rs"][..], &["archive", NOTE][..]] {
        let done = repository.anb(args);
        assert_eq!(done.status.code(), Some(0), "{args:?}: {done:?}");
    }
    repository.commit("Alice Baker", "2026-12-01", "start the shop");
    repository
}

impl Repository {
    /// `anb args` with [`failing_git`] the only program on `PATH`.
    #[cfg(unix)]
    fn with_failing_git(&self, args: &[&str]) -> Output {
        self.with_failing_git_and(args, &[])
    }

    /// [`Repository::with_failing_git`] with the variables `vars` set.
    #[cfg(unix)]
    fn with_failing_git_and(&self, args: &[&str], vars: &[(&str, &Path)]) -> Output {
        let programs = failing_git();
        let mut command = self.command(args);
        command.env("PATH", programs.path());
        for (name, value) in vars {
            command.env(name, value);
        }
        command.output().expect("the binary runs")
    }

    /// The canonical path of the repository, as a refusal names it.
    fn directory(&self) -> String {
        self.root().canonicalize().unwrap().display().to_string()
    }

    /// Every file outside `.git`, with its bytes.
    fn contents(&self) -> Vec<(String, Vec<u8>)> {
        let mut files = Vec::new();
        let mut directories = vec![self.root().to_path_buf()];
        while let Some(directory) = directories.pop() {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    if path.file_name().unwrap() != ".git" {
                        directories.push(path);
                    }
                } else {
                    let name = path
                        .strip_prefix(self.root())
                        .unwrap()
                        .display()
                        .to_string();
                    files.push((name, fs::read(&path).unwrap()));
                }
            }
        }
        files.sort();
        files
    }
}

/// The object a refusal printed with `--json`, after checking it exited 2.
fn refused(output: &Output) -> Value {
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[cfg(unix)]
mod where_git_fails {
    use super::*;

    #[test]
    fn check_refuses_with_git_s_line_and_reports_nothing() {
        let repository = committed();
        let checked = repository.with_failing_git(&["--json", "check"]);
        let refusal = refused(&checked);
        assert_eq!(refusal["code"], "git-failed", "{refusal}");
        assert_eq!(refusal["level"], "error", "{refusal}");
        assert_eq!(refusal["directory"], repository.directory(), "{refusal}");
        assert_eq!(refusal["detail"], GIT_LINE, "{refusal}");
        assert!(refusal.get("records").is_none(), "{refusal}");
    }

    #[test]
    fn check_refuses_where_the_index_is_damaged() {
        let repository = committed();
        fs::write(repository.root().join(".git/index"), b"not an index").unwrap();
        let refusal = refused(&repository.anb(&["--json", "check"]));
        assert_eq!(refusal["code"], "git-failed", "{refusal}");
        assert!(refusal["detail"].is_string(), "{refusal}");
    }

    #[test]
    fn check_fix_refuses_and_repairs_nothing() {
        let repository = committed();
        repository.git(&["mv", "src/a.rs", "src/cents.rs"]);
        repository.commit(
            "Alice Baker",
            "2026-12-02",
            "name the file after its constant",
        );
        let before = repository.contents();
        let refusal = refused(&repository.with_failing_git(&["--json", "check", "--fix"]));
        assert_eq!(refusal["code"], "git-failed", "{refusal}");
        assert_eq!(repository.contents(), before);
    }

    #[test]
    fn every_command_that_writes_refuses_and_writes_nothing() {
        let repository = committed();
        repository.write("src/b.rs", "pub const PER_EURO: u32 = 100;\n");
        let before = repository.contents();
        let author = Path::new("Alice Baker");
        for (command, vars) in [
            (vec!["bind", DECISION, "src/b.rs"], vec![]),
            (vec!["add", "note", "Totals round half up"], vec![]),
            (vec!["start", TASK], vec![]),
            (
                vec!["log", "Rounded the first total.", "--task", TASK],
                vec![],
            ),
            (
                vec!["log", "Rounded the first total."],
                vec![("ANB_AUTHOR", author)],
            ),
            (vec!["close", TASK, "--outcome", "Rounded."], vec![]),
            (vec!["archive", DECISION], vec![]),
            (vec!["restore", NOTE], vec![]),
            (vec!["move", DECISION, "--local"], vec![]),
        ] {
            let mut args = vec!["--json"];
            args.extend(&command);
            let refusal = refused(&repository.with_failing_git_and(&args, &vars));
            assert_eq!(refusal["code"], "git-failed", "{command:?}: {refusal}");
            assert_eq!(repository.contents(), before, "{command:?}");
        }
    }

    #[test]
    fn a_command_on_the_global_notebook_runs_as_without_git() {
        let repository = committed();
        let home = TempDir::new().unwrap();
        fs::create_dir_all(home.path().join(".agent-notebook")).unwrap();
        fs::write(
            home.path().join(".agent-notebook/config.toml"),
            "format = 2\n",
        )
        .unwrap();
        let added = repository.with_failing_git_and(
            &["add", "note", "Receipts are kept for ten years", "--global"],
            &[
                ("HOME", home.path()),
                ("ANB_AUTHOR", Path::new("Alice Baker")),
            ],
        );
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(
            home.path()
                .join(".agent-notebook/notes/note.receipts-are-kept-for-ten-years.md")
                .is_file()
        );
    }

    #[test]
    fn list_answers_as_with_git() {
        let repository = committed();
        let with_git = repository.anb(&["list"]);
        let without = repository.with_failing_git(&["list"]);
        assert_eq!(without.status.code(), Some(0), "{without:?}");
        assert_eq!(stdout(&without), stdout(&with_git));
    }

    #[test]
    fn setup_refuses_and_keeps_the_pre_push_hook_it_wrote() {
        let repository = committed();
        let set_up = repository.anb(&[
            "setup",
            "--yes",
            "--agent",
            "claude-code",
            "--ci",
            "none",
            "--git-hook",
        ]);
        assert_eq!(set_up.status.code(), Some(0), "{set_up:?}");
        let hook = repository.read(".git/hooks/pre-push");
        let before = repository.contents();
        for command in [
            vec!["setup", "--yes", "--agent", "claude-code", "--ci", "none"],
            vec!["setup", "--remove"],
        ] {
            let mut args = vec!["--json"];
            args.extend(&command);
            let refusal = refused(&repository.with_failing_git(&args));
            assert_eq!(refusal["code"], "git-failed", "{command:?}: {refusal}");
            assert_eq!(refusal["detail"], GIT_LINE, "{command:?}: {refusal}");
            assert_eq!(repository.contents(), before, "{command:?}");
            assert_eq!(repository.read(".git/hooks/pre-push"), hook, "{command:?}");
        }
    }

    #[test]
    fn context_answers_as_with_git_after_a_warning() {
        let repository = committed();
        let with_git = repository.anb(&["context", "src/a.rs"]);
        let without = repository.with_failing_git(&["context", "src/a.rs"]);
        assert_eq!(without.status.code(), Some(0), "{without:?}");
        assert_eq!(stdout(&without), stdout(&with_git));
        assert!(
            stderr(&without).starts_with("warning[git-failed-reading]: "),
            "{without:?}"
        );
    }

    #[test]
    fn context_with_json_answers_as_with_git_and_warns_with_an_object() {
        let repository = committed();
        let with_git = repository.anb(&["--json", "context", "src/a.rs"]);
        let without = repository.with_failing_git(&["--json", "context", "src/a.rs"]);
        assert_eq!(without.status.code(), Some(0), "{without:?}");
        let answer: Value = serde_json::from_slice(&without.stdout).unwrap();
        let expected: Value = serde_json::from_slice(&with_git.stdout).unwrap();
        assert_eq!(answer, expected);
        let warning: Value = serde_json::from_slice(&without.stderr).unwrap();
        assert_eq!(warning["code"], "git-failed-reading", "{warning}");
        assert_eq!(warning["level"], "warning", "{warning}");
        assert_eq!(warning["detail"], GIT_LINE, "{warning}");
    }

    #[test]
    fn show_answers_after_a_warning() {
        let repository = committed();
        let shown = repository.with_failing_git(&["show", DECISION]);
        assert_eq!(shown.status.code(), Some(0), "{shown:?}");
        assert!(
            stderr(&shown).starts_with("warning[git-failed-reading]: "),
            "{shown:?}"
        );
    }

    #[test]
    fn a_command_that_reads_reads_no_file_of_git_s_own_directory() {
        let repository = committed();
        repository.record(
            ".agent-notebook/decisions/decision.settings-live-in-config.md",
            "Settings live in a file named config",
            "2026-12-01",
            "paths:\n  - \"**/config\"\n",
            "",
        );
        let with_git = repository.anb(&["context"]);
        assert!(
            stdout(&with_git).contains("Check: 1 error."),
            "{with_git:?}"
        );
        let without = repository.with_failing_git(&["context"]);
        assert_eq!(stdout(&without), stdout(&with_git));
    }

    #[test]
    fn a_setting_that_allows_the_warning_silences_it() {
        let repository = committed();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[check]\nallow = [\"git-failed-reading\"]\n",
        );
        let answered = repository.with_failing_git(&["context", "src/a.rs"]);
        assert_eq!(answered.status.code(), Some(0), "{answered:?}");
        assert_eq!(stderr(&answered), "");
    }
}

mod where_git_is_not_on_the_path {
    use super::*;

    #[test]
    fn check_refuses_and_says_git_did_not_start() {
        let repository = committed();
        let no_programs = TempDir::new().unwrap();
        let checked = repository
            .command(&["--json", "check"])
            .env("PATH", no_programs.path())
            .output()
            .unwrap();
        let refusal = refused(&checked);
        assert_eq!(refusal["code"], "git-failed", "{refusal}");
        assert!(
            refusal["detail"]
                .as_str()
                .is_some_and(|detail| detail.starts_with("git did not start: ")),
            "{refusal}"
        );
    }
}

mod where_there_is_no_repository {
    use super::*;

    #[test]
    fn check_reads_every_file_ignored_ones_too_and_warns_of_nothing() {
        let repository = Repository::new();
        fs::remove_dir_all(repository.root().join(".git")).unwrap();
        repository.write(".gitignore", "build/\n");
        repository.write("build/totals.txt", "120 cents\n");
        repository.record(
            &format!(".agent-notebook/decisions/{DECISION}.md"),
            "Amounts are whole cents",
            "2026-12-01",
            "",
            "",
        );
        let bound = repository
            .command(&["bind", DECISION, "build/totals.txt"])
            .env("ANB_AUTHOR", "Alice Baker")
            .output()
            .unwrap();
        assert_eq!(bound.status.code(), Some(0), "{bound:?}");
        let checked = repository.anb(&["check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
        assert_eq!(stderr(&checked), "");
    }
}
