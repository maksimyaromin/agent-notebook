//! `anb context`: the texts a session is told, printed whole at a terminal.

use super::*;

/// A repository with two rules that name no path, a decision bound to
/// `src/shipping.rs` and that file.
fn with_rules() -> Repository {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/rules/decision.ship-only-paid-orders.md",
        "Never ship an order before it is paid",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/rules/decision.one-test-file-per-module.md",
        "Test a module in the one test file that carries its name",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/decisions/decision.parcels-are-weighed-per-order.md",
        "Parcels are weighed per order",
        "2026-12-02",
        "paths:\n  - src/shipping.rs\n",
        "",
    );
    repository.write("src/shipping.rs", "pub fn weigh() {}\n");
    repository
}

const SESSION_START: &str = "agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Test a module in the one test file that carries its name
  Never ship an order before it is paid
";

#[test]
fn prints_the_session_start_text() {
    let printed = with_rules().anb(&["context"]);
    assert_eq!(printed.status.code(), Some(0), "{printed:?}");
    assert_eq!(stdout(&printed), SESSION_START);
}

mod a_global_notebook_of_format_1 {
    use super::*;

    /// The context run in `repository` for a person whose global notebook
    /// 0.10 wrote.
    fn context_beside_global_of_format_1(repository: &Repository, args: &[&str]) -> Output {
        let home = TempDir::new().unwrap();
        fs::create_dir_all(home.path().join(".agent-notebook")).unwrap();
        fs::write(home.path().join(".agent-notebook/config"), "budget: 2000\n").unwrap();
        repository
            .command(args)
            .env("HOME", home.path())
            .output()
            .unwrap()
    }

    #[test]
    fn is_named_after_the_rules_with_the_command_that_shows_its_migration() {
        let printed = context_beside_global_of_format_1(&with_rules(), &["context"]);
        assert_eq!(
            stdout(&printed),
            format!(
                "{SESSION_START}\nThe global notebook, ~/.agent-notebook/, is format 1, so its rules are not listed. `anb migrate --global --dry-run` shows what migration changes.\n"
            ),
            "{printed:?}"
        );
    }

    #[test]
    fn is_listed_by_its_place_in_the_json() {
        let printed = context_beside_global_of_format_1(&with_rules(), &["context", "--json"]);
        let session: serde_json::Value = serde_json::from_slice(&printed.stdout).unwrap();
        assert_eq!(
            session["older_format"],
            serde_json::json!(["~/.agent-notebook"])
        );
    }
}

#[test]
fn prints_the_same_text_with_every_delivery_setting_off() {
    let repository = with_rules();
    repository.write(
        ".agent-notebook/config.toml",
        "format = 2\n\n[delivery]\nrules = \"off\"\nsession-start = false\nfirst-touch = false\nprompt = false\n",
    );
    let printed = repository.anb(&["context"]);
    assert_eq!(stdout(&printed), SESSION_START, "{printed:?}");
}

#[test]
fn names_the_task_the_working_tree_started() {
    let repository = with_rules();
    repository.record(
        ".agent-notebook/tasks/task.weigh-every-parcel.md",
        "Weigh every parcel",
        "2026-12-03",
        "",
        "",
    );
    assert_eq!(
        repository
            .anb(&["start", "task.weigh-every-parcel"])
            .status
            .code(),
        Some(0)
    );
    let printed = stdout(&repository.anb(&["context"]));
    assert!(
        printed.starts_with(
            "agent-notebook: the current task is task.weigh-every-parcel\n  Title: Weigh every parcel\n  File: .agent-notebook/tasks/task.weigh-every-parcel.md\n\n"
        ),
        "{printed}"
    );
}

#[test]
fn names_the_open_tasks_when_several_name_the_branch() {
    let repository = with_rules();
    repository.git(&["checkout", "--quiet", "-b", "fix/weighing"]);
    for task in ["task.weigh-every-parcel", "task.weigh-cancelled-orders"] {
        repository.record(
            &format!(".agent-notebook/tasks/{task}.md"),
            "Meter",
            "2026-12-03",
            "branch: fix/weighing\n",
            "",
        );
    }
    let printed = stdout(&repository.anb(&["context"]));
    assert!(
        printed.starts_with(
            "agent-notebook: two tasks name this branch, task.weigh-cancelled-orders and task.weigh-every-parcel; `anb start <name>` chooses\n"
        ),
        "{printed}"
    );
}

#[test]
fn with_a_path_from_a_subdirectory_prints_what_is_bound_to_that_file() {
    let repository = with_rules();
    let mut command = repository.command(&["context", "shipping.rs"]);
    command.current_dir(repository.root().join("src"));
    let printed = command.output().unwrap();
    assert_eq!(
        stdout(&printed),
        "agent-notebook: 1 decision is bound to src/shipping.rs
  decision  decision.parcels-are-weighed-per-order: Parcels are weighed per order
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.parcels-are-weighed-per-order.md
",
        "{printed:?}"
    );
}

#[test]
fn with_a_directory_prints_what_is_bound_to_the_files_under_it() {
    let printed = with_rules().anb(&["context", "src"]);
    assert_eq!(
        stdout(&printed),
        "agent-notebook: 1 decision is bound to src
  decision  decision.parcels-are-weighed-per-order: Parcels are weighed per order
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.parcels-are-weighed-per-order.md
",
        "{printed:?}"
    );
}

#[test]
fn with_a_path_outside_the_repository_refuses() {
    let printed = with_rules().anb(&["context", "../elsewhere.rs"]);
    assert_eq!(
        refusal(&printed),
        "error[outside]: ../elsewhere.rs is outside the repository"
    );
}

#[test]
fn with_a_message_prints_the_records_it_names() {
    let printed = with_rules().anb(&[
        "context",
        "--prompt",
        "are parcels weighed for every order?",
    ]);
    assert_eq!(
        stdout(&printed),
        "agent-notebook: 1 record matches this message
  decision.parcels-are-weighed-per-order: Parcels are weighed per order
`anb show <name>` prints a record.
",
        "{printed:?}"
    );
}

#[test]
fn with_json_and_several_paths_prints_one_array() {
    let repository = with_rules();
    repository.write("src/scale.rs", "pub fn parcel() {}\n");
    let printed = repository.anb(&["context", "--json", "src/shipping.rs", "src/scale.rs"]);
    let facts: serde_json::Value = serde_json::from_slice(&printed.stdout).unwrap();
    assert_eq!(
        facts
            .as_array()
            .unwrap()
            .iter()
            .map(|touch| touch["path"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["src/shipping.rs", "src/scale.rs"],
        "{printed:?}"
    );
}

#[test]
fn with_json_prints_the_facts() {
    let printed = with_rules().anb(&["context", "--json"]);
    let facts: serde_json::Value = serde_json::from_slice(&printed.stdout).unwrap();
    assert_eq!(
        facts["rules"],
        serde_json::json!([
            "Test a module in the one test file that carries its name",
            "Never ship an order before it is paid",
        ])
    );
    assert_eq!(facts["task"]["current"], "none");
}
