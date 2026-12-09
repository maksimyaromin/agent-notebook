use super::*;

/// A git repository whose notebook is written in format 1, every file
/// committed.
fn format_1(files: &[(&str, &str)]) -> Repository {
    let repository = Repository::new();
    fs::remove_file(repository.root().join(".agent-notebook/config.toml")).unwrap();
    repository.write(".agent-notebook/config", "budget: 2000\n");
    repository.write(
        ".agent-notebook/.gitignore",
        "# A run's leavings, not the project's history.\n.lock\n*.tmp\n",
    );
    for (path, text) in files {
        repository.write(&format!(".agent-notebook/{path}"), text);
    }
    repository.commit("Alice Baker", "2026-11-19", "the notebook in format 1");
    repository
}

const OPEN_TASK: &str = "---
id: task.parse-the-fences
type: task
state: open
title: Parse the fences
by: Alice Baker
priority: 2
created: 2026-11-19
---
";

const CLOSED_TASK: &str = "---
id: task.lex-the-fences
type: task
state: closed
title: Lex the fences
by: Alice Baker
created: 2026-11-18
---
";

const OPEN_QUESTION: &str = "---
id: question.who-pays
type: question
state: open
title: Who pays?
by: Alice Baker
created: 2026-11-19
---
";

const RULE: &str = "---
id: decision.fences-once
type: decision
state: active
kind: rule
title: Fences are parsed once
by: Alice Baker
link: code src/fences
created: 2026-11-19
---
Two parsers disagreed on a fence.
";

/// 0.10's line between its markers, as 0.10's setup set it into an
/// instruction file.
const LINE_OF_0_10: &str =
    "<!-- anb:begin -->Project working memory lives in .agent-notebook/.<!-- anb:end -->\n";

/// The project settings of Claude Code with the one hook entry 0.10's setup
/// wrote.
const CLAUDE_SETTINGS_OF_0_10: &str = "{\n  \"hooks\": {\n    \"SessionStart\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"anb hook\", \"timeout\": 15 } ] } ]\n  }\n}\n";

/// A committed notebook of format 1 beside what 0.10's setup installed
/// for Claude Code: its hook entry, a `CLAUDE.md` that holds only its line,
/// and `agents_md` as `AGENTS.md`.
fn installed_by_0_10(agents_md: &str) -> Repository {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    repository.write("CLAUDE.md", LINE_OF_0_10);
    repository.write("AGENTS.md", agents_md);
    repository.write(".claude/settings.json", CLAUDE_SETTINGS_OF_0_10);
    repository.commit("Alice Baker", "2026-11-19", "the setup of 0.10");
    repository
}

/// The installed parts a migration's JSON reply lists.
fn parts(output: &Output) -> serde_json::Value {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let reply: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    reply["parts"].clone()
}

mod beside_the_setup_of_0_10 {
    use super::*;

    const TEAM_TEXT: &str = "# Gift cards\n\nRun the tests before a push.\n";

    #[test]
    fn the_dry_run_lists_the_files_the_run_changes() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        let planned = parts(&repository.anb(&["--json", "migrate", "--dry-run"]));
        let done = parts(&repository.anb(&["--json", "migrate"]));
        assert_eq!(planned, done);
    }

    #[test]
    fn a_claude_md_that_held_only_the_line_goes_and_agents_md_takes_the_block() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        let migrated = repository.anb(&["migrate"]);
        assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
        assert!(!repository.exists("CLAUDE.md"));
        let agents_md = repository.read("AGENTS.md");
        assert!(agents_md.starts_with(TEAM_TEXT), "{agents_md}");
        assert!(
            agents_md.contains("<!-- agent-notebook:begin -->"),
            "{agents_md}"
        );
        assert!(!agents_md.contains("anb:begin"), "{agents_md}");
    }

    #[test]
    fn an_uncommitted_edit_of_a_file_the_migration_rewrites_refuses_it_and_writes_nothing() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        let edited = format!("{TEAM_TEXT}Deploy on Fridays only.\n\n{LINE_OF_0_10}");
        repository.write("AGENTS.md", &edited);
        let refused = repository.anb(&["migrate"]);
        assert_eq!(refused.status.code(), Some(2), "{refused:?}");
        assert!(stderr(&refused).starts_with("error[uncommitted-changes]"));
        assert!(
            stderr(&refused).contains(" = note: AGENTS.md\n"),
            "{refused:?}"
        );
        assert_eq!(repository.read("AGENTS.md"), edited);
        assert!(!repository.exists(".agent-notebook/config.toml"));
    }

    /// 0.10's hook file with a line appended that is not JSON.
    fn broken_settings() -> String {
        format!("{CLAUDE_SETTINGS_OF_0_10}x\n")
    }

    #[test]
    fn a_hook_file_that_does_not_parse_refuses_the_migration_before_anything_is_written() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        repository.write(".claude/settings.json", &broken_settings());
        let before = project_files(&repository);
        let refusal = json_refusal(&repository.anb(&["--json", "migrate"]));
        assert_eq!(refusal["code"], "not-managed", "{refusal}");
        assert_eq!(refusal["file"], ".claude/settings.json", "{refusal}");
        assert_eq!(project_files(&repository), before);
    }

    #[test]
    fn the_dry_run_refuses_an_unparsable_hook_file_the_same_way() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        repository.write(".claude/settings.json", &broken_settings());
        let refusal = json_refusal(&repository.anb(&["--json", "migrate", "--dry-run"]));
        assert_eq!(refusal["code"], "not-managed", "{refusal}");
        assert_eq!(refusal["file"], ".claude/settings.json", "{refusal}");
    }

    #[test]
    fn a_committed_hook_file_that_does_not_parse_is_refused_by_its_own_refusal() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        repository.write(".claude/settings.json", &broken_settings());
        repository.commit("Alice Baker", "2026-11-20", "a broken hook file");
        let before = project_files(&repository);
        let refusal = json_refusal(&repository.anb(&["--json", "migrate"]));
        assert_eq!(refusal["code"], "not-managed", "{refusal}");
        assert_eq!(project_files(&repository), before);
    }

    #[test]
    fn once_the_hook_file_is_restored_the_migration_runs() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        repository.write(".claude/settings.json", &broken_settings());
        json_refusal(&repository.anb(&["--json", "migrate"]));
        repository.git(&["restore", ".claude/settings.json"]);
        let migrated = repository.anb(&["migrate"]);
        assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
        let settings: serde_json::Value =
            serde_json::from_str(&repository.read(".claude/settings.json")).unwrap();
        assert_eq!(
            settings["hooks"]["SessionStart"],
            serde_json::json!([{ "hooks": [{ "type": "command", "command": "anb hook --agent claude-code" }] }])
        );
    }

    #[test]
    fn the_refusal_names_the_uncommitted_files_in_the_order_git_lists_them() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        repository.write(
            "AGENTS.md",
            &format!("{TEAM_TEXT}Deploy on Fridays only.\n\n{LINE_OF_0_10}"),
        );
        repository.write(".claude/settings.json", "{}\n");
        repository.write(
            ".agent-notebook/tasks/task.parse-the-fences.md",
            &OPEN_TASK.replace("priority: 2", "priority: 1"),
        );
        let refused = repository.anb(&["migrate"]);
        assert_eq!(refused.status.code(), Some(2), "{refused:?}");
        assert_eq!(
            stderr(&refused),
            "error[uncommitted-changes]: migration would change files that have uncommitted changes
 |
 = note: .agent-notebook/tasks/task.parse-the-fences.md
 = note: .claude/settings.json
 = note: AGENTS.md
 = help: commit these files first, so that git can undo what the migration changes in them
"
        );
    }

    #[test]
    fn an_uncommitted_file_the_migration_does_not_touch_lets_it_run() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        repository.write("src/app.ts", "export const app = 1;\n");
        let migrated = repository.anb(&["migrate"]);
        assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    }

    #[test]
    fn a_dry_run_beside_an_uncommitted_edit_runs_and_writes_nothing() {
        let repository = installed_by_0_10(&format!("{TEAM_TEXT}\n{LINE_OF_0_10}"));
        let edited = format!("{TEAM_TEXT}Deploy on Fridays only.\n\n{LINE_OF_0_10}");
        repository.write("AGENTS.md", &edited);
        let planned = repository.anb(&["migrate", "--dry-run"]);
        assert_eq!(planned.status.code(), Some(0), "{planned:?}");
        assert_eq!(
            repository.git(&["status", "--porcelain", "--untracked-files=all"]),
            " M AGENTS.md\n"
        );
    }

    #[test]
    fn where_agents_md_also_held_only_the_line_both_runs_write_claude_md() {
        let repository = installed_by_0_10(LINE_OF_0_10);
        let file_of = |parts: &serde_json::Value, file: &str| {
            parts
                .as_array()
                .unwrap()
                .iter()
                .find(|part| part["file"] == file)
                .map(|part| part["action"].clone())
        };
        // A home directory apart from the repository: where they are one
        // directory, a reply names the repository's files from `~`.
        let home = TempDir::new().unwrap();
        let run = |args: &[&str]| {
            repository
                .command(args)
                .env("HOME", home.path())
                .output()
                .unwrap()
        };
        let planned = parts(&run(&["--json", "migrate", "--dry-run"]));
        assert_eq!(
            file_of(&planned, "CLAUDE.md"),
            Some("wrote".into()),
            "{planned}"
        );
        let done = parts(&run(&["--json", "migrate"]));
        assert_eq!(file_of(&done, "CLAUDE.md"), Some("wrote".into()), "{done}");
        assert!(
            repository
                .read("CLAUDE.md")
                .contains("<!-- agent-notebook:begin -->")
        );
    }
}

#[test]
fn migrates_a_committed_notebook_and_counts_its_records_by_place_and_type() {
    let repository = format_1(&[
        ("tasks/task.parse-the-fences.md", OPEN_TASK),
        ("tasks/task.lex-the-fences.md", CLOSED_TASK),
        ("decisions/decision.fences-once.md", RULE),
    ]);
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert_eq!(
        stdout(&migrated),
        format!(
            "    Migrated 3 records to format 2
             working set: 1 task, 1 rule, 0 decisions, 0 notes
             archive: 1 task, 0 rules, 0 decisions, 0 notes
       Wrote .agent-notebook/config.toml
             min-version = \"{}\"
             1 field declared: priority
        Next anb check
",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(
        repository.read(".agent-notebook/archive/tasks/task.lex-the-fences.md"),
        "---\ntitle: Lex the fences\nauthor: Alice Baker\ncreated: 2026-11-18\n---\n"
    );
}

#[test]
fn a_migrated_notebook_passes_the_check_once_its_bound_paths_exist() {
    let repository = format_1(&[
        ("tasks/task.parse-the-fences.md", OPEN_TASK),
        ("decisions/decision.fences-once.md", RULE),
    ]);
    repository.write("src/fences/open.rs", "fn open() {}\n");
    repository.commit("Alice Baker", "2026-11-19", "the fences");
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    let checked = repository.anb(&["check"]);
    assert_eq!(checked.status.code(), Some(0), "{checked:?}");
}

#[test]
fn a_dry_run_says_every_move_and_field_change_and_writes_nothing() {
    let repository = format_1(&[("decisions/decision.fences-once.md", RULE)]);
    repository.write("src/fences/open.rs", "fn open() {}\n");
    repository.commit("Alice Baker", "2026-11-19", "the fences");
    let planned = repository.anb(&["migrate", "--dry-run"]);
    assert_eq!(planned.status.code(), Some(0), "{planned:?}");
    assert_eq!(
        stdout(&planned),
        format!(
            "   Migrating every record
             id, type: dropped
             state: dropped where the directory or the assignee says it
             by: now author
   Migrating decision.fences-once
             from: .agent-notebook/decisions/decision.fences-once.md
             to: .agent-notebook/rules/decision.fences-once.md
             kind: dropped
             link: now the binding src/fences/**
    Removing 1 directory
             .agent-notebook/decisions
     Writing .agent-notebook/config
             format: 2
     Writing .agent-notebook/.gitignore
             local/
     Writing .agent-notebook/config.toml
             min-version = \"{}\"
     Summary 1 record to migrate to format 2
             working set: 0 tasks, 1 rule, 0 decisions, 0 notes
warning: --dry-run: nothing was written
",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(
        repository.git(&["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
}

#[test]
fn a_dry_run_names_on_a_record_only_what_differs_from_every_record_and_ends_with_the_totals() {
    let repository = format_1(&[
        ("tasks/task.parse-the-fences.md", OPEN_TASK),
        ("tasks/task.lex-the-fences.md", CLOSED_TASK),
        ("questions/question.who-pays.md", OPEN_QUESTION),
    ]);
    let planned = repository.anb(&["migrate", "--dry-run"]);
    assert_eq!(planned.status.code(), Some(0), "{planned:?}");
    assert_eq!(
        stdout(&planned),
        format!(
            "   Migrating every record
             id, type: dropped
             state: dropped where the directory or the assignee says it
             by: now author
   Migrating task.lex-the-fences
             from: .agent-notebook/tasks/task.lex-the-fences.md
             to: .agent-notebook/archive/tasks/task.lex-the-fences.md
   Migrating task.parse-the-fences
             .agent-notebook/tasks/task.parse-the-fences.md
   Migrating question.who-pays
             from: .agent-notebook/questions/question.who-pays.md
             to: .agent-notebook/notes/question.who-pays.md
             type: now the tag question
    Removing 1 directory
             .agent-notebook/questions
     Writing .agent-notebook/config
             format: 2
     Writing .agent-notebook/.gitignore
             local/
     Writing .agent-notebook/config.toml
             min-version = \"{}\"
             1 field declared: priority
     Summary 3 records to migrate to format 2
             working set: 1 task, 0 rules, 0 decisions, 1 note
             archive: 1 task, 0 rules, 0 decisions, 0 notes
warning: --dry-run: nothing was written
",
            env!("CARGO_PKG_VERSION")
        )
    );
}

#[test]
fn the_check_after_a_migration_passes_over_the_bindings_of_the_archive() {
    let retired = "---
id: decision.fences-twice
type: decision
state: retired
kind: shape
title: Fences are parsed twice
by: Alice Baker
link: code src/gone.rs
created: 2026-08-01
---
";
    let repository = format_1(&[("decisions/decision.fences-twice.md", retired)]);
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert!(
        repository
            .read(".agent-notebook/archive/decisions/decision.fences-twice.md")
            .contains("paths:\n  - src/gone.rs\n")
    );
    let checked = repository.anb(&["check"]);
    assert_eq!(
        stdout(&checked),
        "     Summary 0 records, 0 bindings: no errors\n"
    );
}

#[test]
fn refuses_a_notebook_with_uncommitted_changes_and_writes_nothing() {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    let edited = OPEN_TASK.replace("priority: 2", "priority: 1");
    repository.write(".agent-notebook/tasks/task.parse-the-fences.md", &edited);
    let refused = repository.anb(&["migrate"]);
    assert_eq!(
        refusal(&refused),
        "error[uncommitted-changes]: migration would change files that have uncommitted changes"
    );
    assert_eq!(
        repository.read(".agent-notebook/tasks/task.parse-the-fences.md"),
        edited
    );
    assert!(!repository.exists(".agent-notebook/config.toml"));
}

#[test]
fn refuses_a_notebook_outside_a_git_repository() {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    fs::remove_dir_all(repository.root().join(".git")).unwrap();
    let refused = repository.anb(&["migrate"]);
    assert_eq!(
        stderr(&refused),
        "error[no-repository]: .agent-notebook is not in a git repository
 |
 = help: put the project in a git repository and commit it first, so that git can undo what the migration changes in the committed files
"
    );
    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
}

/// Every file under the notebook of `repository` with its bytes.
fn notebook_files(repository: &Repository) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut directories = vec![repository.root().join(".agent-notebook")];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                files.push((path, bytes));
            }
        }
    }
    files.sort();
    files
}

/// Every file of `repository` outside `.git` with its bytes.
fn project_files(repository: &Repository) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut directories = vec![repository.root().to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                directories.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                files.push((path, bytes));
            }
        }
    }
    files.sort();
    files
}

/// The JSON refusal of `anb --json migrate`, after checking that it exited 2.
fn json_refusal(output: &Output) -> serde_json::Value {
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

mod where_git_gives_no_answer {
    use super::*;

    #[test]
    fn a_git_that_cannot_start_refuses_the_migration_and_nothing_is_written() {
        let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
        let before = notebook_files(&repository);
        let no_programs = TempDir::new().unwrap();
        let refused = repository
            .command(&["--json", "migrate"])
            .env("PATH", no_programs.path())
            .output()
            .unwrap();
        let refusal = json_refusal(&refused);
        assert_eq!(refusal["code"], "git-unanswered");
        assert!(
            refusal["detail"]
                .as_str()
                .is_some_and(|detail| detail.starts_with("git did not start: ")),
            "{refusal}"
        );
        assert_eq!(notebook_files(&repository), before);
    }

    #[cfg(unix)]
    #[test]
    fn a_git_that_fails_without_a_line_gets_a_refusal_without_a_note() {
        use std::os::unix::fs::PermissionsExt as _;
        let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
        let programs = TempDir::new().unwrap();
        let git = programs.path().join("git");
        fs::write(&git, "#!/bin/sh\nexit 1\n").unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
        let refused = repository
            .command(&["migrate"])
            .env("PATH", programs.path())
            .output()
            .unwrap();
        assert_eq!(refused.status.code(), Some(2), "{refused:?}");
        assert!(
            stderr(&refused).starts_with("error[git-unanswered]"),
            "{refused:?}"
        );
        assert!(!stderr(&refused).contains(" = note:"), "{refused:?}");
        let refusal = json_refusal(
            &repository
                .command(&["--json", "migrate"])
                .env("PATH", programs.path())
                .output()
                .unwrap(),
        );
        assert_eq!(refusal["detail"], serde_json::Value::Null);
    }

    #[test]
    fn a_repository_git_refuses_to_read_refuses_the_migration_with_git_s_line() {
        let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
        fs::write(repository.root().join(".git/index"), b"not an index").unwrap();
        let before = notebook_files(&repository);
        let refusal = json_refusal(&repository.anb(&["--json", "migrate"]));
        assert_eq!(refusal["code"], "git-unanswered");
        assert!(
            refusal["detail"]
                .as_str()
                .is_some_and(|detail| !detail.is_empty()),
            "{refusal}"
        );
        assert_eq!(notebook_files(&repository), before);
    }

    #[test]
    fn a_project_with_no_git_directory_is_outside_a_repository() {
        let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
        fs::remove_dir_all(repository.root().join(".git")).unwrap();
        let refusal = json_refusal(&repository.anb(&["--json", "migrate"]));
        assert_eq!(refusal["code"], "no-repository");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_name_that_is_not_utf_8_counts_as_an_uncommitted_file() {
        use std::os::unix::ffi::OsStrExt as _;
        let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
        let notes = repository.root().join(".agent-notebook/notes");
        fs::create_dir_all(&notes).unwrap();
        let name = std::ffi::OsStr::from_bytes(b"caf\xe9.md");
        fs::write(notes.join(name), "Café.\n").unwrap();
        let refusal = json_refusal(&repository.anb(&["--json", "migrate"]));
        assert_eq!(refusal["code"], "uncommitted-changes");
        assert_eq!(refusal["files"].as_array().unwrap().len(), 1, "{refusal}");
    }
}

#[test]
fn git_undoes_the_whole_migration() {
    let repository = format_1(&[
        ("tasks/task.parse-the-fences.md", OPEN_TASK),
        ("tasks/task.lex-the-fences.md", CLOSED_TASK),
        ("decisions/decision.fences-once.md", RULE),
    ]);
    repository.anb(&["migrate"]);
    repository.git(&["restore", "."]);
    repository.git(&["clean", "--force", "-d", "--quiet"]);
    assert_eq!(
        repository.git(&["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
    assert_eq!(
        repository.read(".agent-notebook/tasks/task.parse-the-fences.md"),
        OPEN_TASK
    );
}

#[test]
fn a_migration_that_began_is_finished_by_running_it_again() {
    let repository = format_1(&[
        ("tasks/task.parse-the-fences.md", OPEN_TASK),
        ("tasks/task.lex-the-fences.md", CLOSED_TASK),
    ]);
    repository.write(".agent-notebook/config", "format: 2\n");
    repository.write(
        ".agent-notebook/archive/tasks/task.lex-the-fences.md",
        "---\ntitle: Lex the fences\nauthor: Alice Baker\ncreated: 2026-11-18\n---\n",
    );
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert!(!repository.exists(".agent-notebook/tasks/task.lex-the-fences.md"));
    assert_eq!(
        repository.read(".agent-notebook/config.toml"),
        format!(
            "format = 2\nmin-version = \"{}\"\n\n[fields.priority]\non = [\"task\"]\nvalues = [\"0\", \"1\", \"2\", \"3\", \"4\"]\n",
            env!("CARGO_PKG_VERSION")
        )
    );
}

#[test]
fn a_notebook_in_format_2_is_refused() {
    let repository = Repository::new();
    let refused = repository.anb(&["migrate"]);
    assert_eq!(
        refusal(&refused),
        "error[current-format]: this notebook is format 2 already"
    );
}

#[test]
fn personal_records_of_the_project_move_under_local() {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    let home = TempDir::new().unwrap();
    let store =
        anb::fs_storage::personal_root(repository.root(), &home.path().join(".agent-notebook"))
            .unwrap();
    fs::create_dir_all(store.join("notes")).unwrap();
    fs::write(
        store.join("notes/note.my-shortcuts.md"),
        "---\nid: note.my-shortcuts\ntype: note\nstate: active\ntitle: My shortcuts\nby: Alice Baker\ncreated: 2026-11-19\n---\n",
    )
    .unwrap();
    let migrated = repository
        .command(&["migrate"])
        .env("HOME", home.path())
        .output()
        .unwrap();
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert_eq!(
        repository.read(".agent-notebook/local/notes/note.my-shortcuts.md"),
        "---\ntitle: My shortcuts\nauthor: Alice Baker\ncreated: 2026-11-19\n---\n"
    );
    assert!(!store.join("notes/note.my-shortcuts.md").exists());
    assert_eq!(
        repository.git(&[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            ".agent-notebook/local"
        ]),
        ""
    );
}

#[test]
fn a_directory_the_migration_empties_is_removed() {
    let repository = format_1(&[("questions/question.who-pays.md", OPEN_QUESTION)]);
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert!(!repository.exists(".agent-notebook/questions"));
}

#[test]
fn a_directory_that_still_holds_a_file_stays() {
    let repository = format_1(&[
        ("questions/question.who-pays.md", OPEN_QUESTION),
        ("questions/README.md", "Questions wait here.\n"),
    ]);
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert_eq!(
        repository.read(".agent-notebook/questions/README.md"),
        "Questions wait here.\n"
    );
}

#[test]
fn a_directory_of_personal_records_the_migration_empties_is_removed() {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    let home = TempDir::new().unwrap();
    let store =
        anb::fs_storage::personal_root(repository.root(), &home.path().join(".agent-notebook"))
            .unwrap();
    fs::create_dir_all(store.join("notes")).unwrap();
    fs::write(
        store.join("notes/note.my-shortcuts.md"),
        "---\nid: note.my-shortcuts\ntype: note\nstate: active\ntitle: My shortcuts\nby: Alice Baker\ncreated: 2026-11-19\n---\n",
    )
    .unwrap();
    let migrated = repository
        .command(&["migrate"])
        .env("HOME", home.path())
        .output()
        .unwrap();
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert!(!store.join("notes").exists());
}

#[test]
fn refuses_a_notebook_holding_an_unfinished_migration_of_0_10_and_writes_nothing() {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    repository.write(
        ".agent-notebook/.migrations.tmp/00000001.json",
        "{\"tasks/task.parse-the-fences.md\": \"the original\"}",
    );
    let refused = repository.anb(&["migrate"]);
    assert_eq!(
        refusal(&refused),
        "error[unfinished-migration]: .agent-notebook holds a migration of 0.10 that did not finish"
    );
    assert!(stderr(&refused).contains("note: .agent-notebook/.migrations.tmp/00000001.json"));
    assert!(repository.exists(".agent-notebook/.migrations.tmp/00000001.json"));
    assert!(!repository.exists(".agent-notebook/config.toml"));
}

#[test]
fn a_finished_migration_of_0_10_is_removed_with_its_directory() {
    let repository = format_1(&[("tasks/task.parse-the-fences.md", OPEN_TASK)]);
    repository.write(".agent-notebook/.migrations.tmp/00000001.json", "{}");
    repository.write(
        ".agent-notebook/.migrations.tmp/00000001.json.done",
        "complete\n",
    );
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert!(!repository.exists(".agent-notebook/.migrations.tmp"));
}

mod the_global_notebook {
    use super::*;

    const RULE_IN_HOME: &str = "---
id: decision.answer-in-english
type: decision
state: active
kind: rule
title: Answer in English
by: Alice Baker
created: 2026-11-19
---
";

    const NOTE_IN_HOME: &str = "---
id: note.shortcuts
type: note
state: active
title: Shortcuts
by: Alice Baker
created: 2026-11-19
---
";

    const PERSONAL_NOTE: &str = "---
id: note.my-draft
type: note
state: active
title: My draft
by: Alice Baker
created: 2026-11-19
---
";

    /// A home directory outside any git repository whose global notebook
    /// is written in format 1, with one project's personal store.
    fn home() -> TempDir {
        let home = TempDir::new().unwrap();
        for (path, text) in [
            ("config", "budget: 2000\n"),
            ("decisions/decision.answer-in-english.md", RULE_IN_HOME),
            ("notes/note.shortcuts.md", NOTE_IN_HOME),
            ("projects/0123abcd/notes/note.my-draft.md", PERSONAL_NOTE),
        ] {
            let file = home.path().join(".agent-notebook").join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        home
    }

    fn anb(home: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_anb"))
            .current_dir(home)
            .args(args)
            .env("HOME", home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CEILING_DIRECTORIES", home.parent().unwrap())
            .env_remove("ANB_NOTEBOOK")
            .env_remove("NO_COLOR")
            .output()
            .unwrap()
    }

    fn read(home: &Path, path: &str) -> String {
        fs::read_to_string(home.join(path)).unwrap()
    }

    #[test]
    fn is_copied_beside_itself_and_then_migrated() {
        let home = home();
        let migrated = anb(home.path(), &["migrate", "--global"]);
        assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
        assert_eq!(
            stdout(&migrated),
            "      Copied ~/.agent-notebook to ~/.agent-notebook.format-1
             undo: replace ~/.agent-notebook with the copy
    Migrated 2 records to format 2
             working set: 0 tasks, 1 rule, 0 decisions, 1 note
       Wrote ~/.agent-notebook/config.toml
        Next anb check --notebook ~/.agent-notebook
"
        );
        assert_eq!(
            read(
                home.path(),
                ".agent-notebook/rules/decision.answer-in-english.md"
            ),
            "---\ntitle: Answer in English\nauthor: Alice Baker\ncreated: 2026-11-19\n---\n"
        );
        for (path, text) in [
            ("decisions/decision.answer-in-english.md", RULE_IN_HOME),
            ("notes/note.shortcuts.md", NOTE_IN_HOME),
            ("projects/0123abcd/notes/note.my-draft.md", PERSONAL_NOTE),
            ("config", "budget: 2000\n"),
        ] {
            assert_eq!(
                read(home.path(), &format!(".agent-notebook.format-1/{path}")),
                text
            );
        }
        assert_eq!(
            read(
                home.path(),
                ".agent-notebook/projects/0123abcd/notes/note.my-draft.md"
            ),
            PERSONAL_NOTE
        );
    }

    #[test]
    fn is_refused_while_an_earlier_copy_is_in_the_way() {
        let home = home();
        fs::create_dir_all(home.path().join(".agent-notebook.format-1/notes")).unwrap();
        let refused = anb(home.path(), &["migrate", "--global"]);
        assert_eq!(
            refusal(&refused),
            "error[copy-exists]: ~/.agent-notebook.format-1 exists already"
        );
        assert_eq!(
            read(
                home.path(),
                ".agent-notebook/decisions/decision.answer-in-english.md"
            ),
            RULE_IN_HOME
        );
        assert!(!home.path().join(".agent-notebook/config.toml").exists());
    }

    #[test]
    fn a_migration_that_began_is_finished_beside_the_copy_it_made() {
        let home = home();
        let first = anb(home.path(), &["migrate", "--global"]);
        assert_eq!(first.status.code(), Some(0), "{first:?}");
        fs::remove_file(home.path().join(".agent-notebook/config.toml")).unwrap();
        fs::write(
            home.path().join(".agent-notebook/notes/note.late.md"),
            NOTE_IN_HOME.replace("note.shortcuts", "note.late"),
        )
        .unwrap();
        let again = anb(home.path(), &["migrate", "--global"]);
        assert_eq!(again.status.code(), Some(0), "{again:?}");
        assert!(home.path().join(".agent-notebook/config.toml").exists());
        assert!(!read(home.path(), ".agent-notebook/notes/note.late.md").contains("id:"));
        assert_eq!(
            read(
                home.path(),
                ".agent-notebook.format-1/notes/note.shortcuts.md"
            ),
            NOTE_IN_HOME
        );
    }
}
