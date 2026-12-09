//! A notebook in a directory other than `.agent-notebook`: named for one
//! command by `--notebook`, from the working directory, or for a shell by
//! `ANB_NOTEBOOK`, from the root of the repository.

use super::*;

/// A repository whose only notebook is `project-notes/`, with a note in it
/// and a subdirectory to run commands from.
fn elsewhere() -> Repository {
    let repository = Repository::new();
    fs::remove_dir_all(repository.root().join(".agent-notebook")).unwrap();
    repository.write("project-notes/config.toml", "format = 2\n");
    repository.record(
        "project-notes/notes/note.search-costs.md",
        "What search costs",
        "2026-12-02",
        "",
        "",
    );
    repository.write("src/lib.rs", "pub fn search() {}\n");
    repository
}

fn run(repository: &Repository, from: &str, args: &[&str], variable: Option<&str>) -> Output {
    let mut command = repository.command(args);
    command.current_dir(repository.root().join(from));
    if let Some(value) = variable {
        command.env("ANB_NOTEBOOK", value);
    }
    command.output().unwrap()
}

mod the_variable {
    use super::*;

    #[test]
    fn is_read_from_the_root_of_the_repository_by_add() {
        let repository = elsewhere();
        let added = run(
            &repository,
            "src",
            &["add", "note", "Search is cached"],
            Some("project-notes"),
        );
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(
            stdout(&added).contains("             project-notes/notes/note.search-is-cached.md\n"),
            "{added:?}"
        );
        assert!(repository.exists("project-notes/notes/note.search-is-cached.md"));
    }

    #[test]
    fn names_the_notebook_check_reads() {
        let repository = elsewhere();
        repository.record(
            "project-notes/notes/note.broken.md",
            "Broken",
            "2026-12-02",
            "task: task.gone\n",
            "",
        );
        let checked = run(
            &repository,
            ".",
            &["check", "--output-format", "concise"],
            Some("project-notes"),
        );
        assert_eq!(checked.status.code(), Some(1), "{checked:?}");
        assert!(
            stdout(&checked).contains("project-notes/notes/note.broken.md:"),
            "{checked:?}"
        );
    }

    #[test]
    fn names_the_notebook_move_writes() {
        let repository = elsewhere();
        let moved = run(
            &repository,
            ".",
            &["move", "note.search-costs", "--local"],
            Some("project-notes"),
        );
        assert_eq!(moved.status.code(), Some(0), "{moved:?}");
        assert!(repository.exists("project-notes/local/notes/note.search-costs.md"));
    }
}

mod the_flag {
    use super::*;

    #[test]
    fn is_read_from_the_working_directory_by_show() {
        let repository = elsewhere();
        let shown = run(
            &repository,
            "src",
            &[
                "show",
                "note.search-costs",
                "--notebook",
                "../project-notes",
            ],
            None,
        );
        assert_eq!(shown.status.code(), Some(0), "{shown:?}");
        assert!(
            stdout(&shown).contains("  file: project-notes/notes/note.search-costs.md\n"),
            "{shown:?}"
        );
    }

    #[test]
    fn names_the_notebook_list_reads() {
        let repository = elsewhere();
        let listed = run(
            &repository,
            ".",
            &["--notebook", "project-notes", "list"],
            None,
        );
        assert!(
            stdout(&listed).starts_with("note.search-costs  What search costs\n"),
            "{listed:?}"
        );
    }

    #[test]
    fn names_the_notebook_bind_writes() {
        let repository = elsewhere();
        let bound = run(
            &repository,
            ".",
            &[
                "bind",
                "note.search-costs",
                "src/lib.rs",
                "--notebook",
                "project-notes",
            ],
            None,
        );
        assert_eq!(bound.status.code(), Some(0), "{bound:?}");
        assert!(
            repository
                .read("project-notes/notes/note.search-costs.md")
                .contains("paths:\n  - src/lib.rs\n")
        );
    }

    #[test]
    fn names_its_settings_file_where_add_refuses_an_undeclared_field() {
        let repository = elsewhere();
        let added = run(
            &repository,
            ".",
            &[
                "add",
                "note",
                "Search is cached",
                "--field",
                "priority=2",
                "--notebook",
                "project-notes",
            ],
            None,
        );
        assert!(
            stderr(&added).contains(
                "= help: declare it under [fields.priority] in project-notes/config.toml\n"
            ),
            "{added:?}"
        );
    }

    #[test]
    fn wins_over_the_variable() {
        let repository = elsewhere();
        repository.write("other-notes/config.toml", "format = 2\n");
        let added = run(
            &repository,
            ".",
            &[
                "add",
                "note",
                "Search is cached",
                "--notebook",
                "other-notes",
            ],
            Some("project-notes"),
        );
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(repository.exists("other-notes/notes/note.search-is-cached.md"));
    }

    #[test]
    fn with_global_is_refused() {
        let repository = elsewhere();
        let added = run(
            &repository,
            ".",
            &[
                "add",
                "note",
                "Search is cached",
                "--global",
                "--notebook",
                "project-notes",
            ],
            None,
        );
        assert_eq!(added.status.code(), Some(2), "{added:?}");
        assert!(!repository.exists("project-notes/notes/note.search-is-cached.md"));
    }
}

/// What the messages say of the notebook's files is said of the notebook
/// in use, not of `.agent-notebook`.
mod the_messages {
    use super::*;

    fn checked(repository: &Repository) -> String {
        let output = run(
            repository,
            ".",
            &["--notebook", "project-notes", "check"],
            None,
        );
        stdout(&output)
    }

    #[test]
    fn of_a_missing_notebook_name_the_directory_looked_for() {
        let repository = elsewhere();
        let refused = repository
            .command(&["--notebook", "notes", "list"])
            .current_dir(repository.root().join("src"))
            .output()
            .unwrap();
        let looked_for = repository
            .root()
            .canonicalize()
            .unwrap()
            .join("src")
            .join("notes");
        assert!(
            stderr(&refused).contains(&format!(" = note: looked for {}\n", looked_for.display())),
            "{refused:?}"
        );
    }

    #[test]
    fn of_a_bad_setting_name_the_notebook_s_settings_file() {
        let repository = elsewhere();
        repository.write(
            "project-notes/config.toml",
            "format = 2\n\n[prompt]\nmax-record = 1\n",
        );
        let report = checked(&repository);
        assert!(report.contains("--> project-notes/config.toml"), "{report}");
    }

    #[test]
    fn of_rules_over_the_limit_name_the_notebook_s_settings_file() {
        let repository = elsewhere();
        repository.write(
            "project-notes/config.toml",
            "format = 2\n\n[session-start]\nrules-max-characters = 10\n",
        );
        repository.record(
            "project-notes/rules/decision.ship-only-paid-orders.md",
            "Never ship an order before it is paid",
            "2026-12-02",
            "",
            "",
        );
        let report = checked(&repository);
        assert!(
            report.contains(
                "or raise session-start.rules-max-characters in project-notes/config.toml\n"
            ),
            "{report}"
        );
    }

    #[test]
    fn of_a_value_a_declared_field_does_not_take_name_the_notebook_s_settings_file() {
        let repository = elsewhere();
        repository.write(
            "project-notes/config.toml",
            "format = 2\n\n[fields.priority]\non = [\"note\"]\nvalues = [\"1\", \"2\"]\n",
        );
        repository.record(
            "project-notes/notes/note.priority.md",
            "A note with a priority",
            "2026-12-02",
            "priority: 7\n",
            "",
        );
        let report = checked(&repository);
        assert!(
            report.contains("to the values of [fields.priority] in project-notes/config.toml\n"),
            "{report}"
        );
    }

    #[test]
    fn of_an_unknown_field_name_the_notebook_s_settings_file() {
        let repository = elsewhere();
        repository.record(
            "project-notes/notes/note.colour.md",
            "A note with a colour",
            "2026-12-02",
            "colour: blue\n",
            "",
        );
        let report = checked(&repository);
        assert!(
            report.contains("declare it under [fields.colour] in project-notes/config.toml\n"),
            "{report}"
        );
    }
}
