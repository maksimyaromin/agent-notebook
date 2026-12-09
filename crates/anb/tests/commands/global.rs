//! `--global`: a command opens the global notebook in the home directory
//! in place of the project's.

use super::*;
use std::path::PathBuf;

/// A home directory whose global notebook holds a task, a note and a
/// decision with a binding, and a project in it with a notebook of its own.
struct Home {
    home: Repository,
    project: PathBuf,
}

const TASK: &str = ".agent-notebook/tasks/task.compare-parcel-carriers.md";
const NOTE: &str = ".agent-notebook/notes/note.carrier-rates.md";
const DECISION: &str = ".agent-notebook/decisions/decision.weigh-in-grams.md";

impl Home {
    fn new() -> Home {
        let home = Repository::new();
        home.record(TASK, "Compare parcel carriers", "2026-11-20", "", "");
        home.record(NOTE, "Carrier rates", "2026-11-21", "", "");
        home.record(
            DECISION,
            "Weigh in grams",
            "2026-11-22",
            "paths:\n  - src/parcel.rs\n",
            "",
        );
        let project = home.root().join("project");
        fs::create_dir_all(project.join(".agent-notebook")).unwrap();
        fs::write(project.join(".agent-notebook/config.toml"), "format = 2\n").unwrap();
        let initialized = Command::new("git")
            .current_dir(&project)
            .args(["init", "--quiet"])
            .output()
            .unwrap();
        assert!(initialized.status.success());
        Home { home, project }
    }

    /// `args` run in the project.
    fn anb(&self, args: &[&str]) -> Output {
        self.home
            .command(args)
            .current_dir(&self.project)
            .env("ANB_AUTHOR", "Alice Baker")
            .output()
            .unwrap()
    }
}

#[test]
fn check_checks_the_global_notebook() {
    let home = Home::new();
    home.home
        .record(NOTE, "Carrier rates", "2026-11-21", "task: task.gone\n", "");
    let checked = home.anb(&["check", "--global"]);
    assert_eq!(checked.status.code(), Some(1), "{checked:?}");
    assert!(
        stdout(&checked).contains(
            " --> ~/.agent-notebook/notes/note.carrier-rates.md:5:7\n  |\n5 | task: task.gone\n"
        ),
        "{checked:?}"
    );
}

#[test]
fn context_prints_the_session_start_text_of_the_global_notebook() {
    let home = Home::new();
    home.home.record(
        ".agent-notebook/rules/decision.ship-only-paid-orders.md",
        "Never ship an order before it is paid",
        "2026-12-01",
        "",
        "",
    );
    let printed = home.anb(&["context", "--global"]);
    assert_eq!(printed.status.code(), Some(0), "{printed:?}");
    assert!(
        stdout(&printed).contains("  Never ship an order before it is paid\n"),
        "{printed:?}"
    );
}

#[test]
fn start_makes_a_task_of_the_global_notebook_current() {
    let home = Home::new();
    let started = home.anb(&["start", "--global", "task.compare-parcel-carriers"]);
    assert_eq!(started.status.code(), Some(0), "{started:?}");
    let logged = home.anb(&["log", "--global", "Two carriers quoted"]);
    assert_eq!(logged.status.code(), Some(0), "{logged:?}");
    assert!(
        home.home
            .read(TASK)
            .ends_with("Alice Baker: Two carriers quoted\n")
    );
}

#[test]
fn log_appends_to_a_task_of_the_global_notebook() {
    let home = Home::new();
    let logged = home.anb(&[
        "log",
        "--global",
        "Two carriers quoted",
        "--task",
        "task.compare-parcel-carriers",
    ]);
    assert_eq!(logged.status.code(), Some(0), "{logged:?}");
    assert!(
        home.home
            .read(TASK)
            .ends_with("Alice Baker: Two carriers quoted\n")
    );
}

#[test]
fn close_moves_a_task_of_the_global_notebook_to_its_archive() {
    let home = Home::new();
    let closed = home.anb(&[
        "close",
        "--global",
        "task.compare-parcel-carriers",
        "--outcome",
        "DHL won",
    ]);
    assert_eq!(closed.status.code(), Some(0), "{closed:?}");
    assert!(!home.home.exists(TASK));
    assert!(
        home.home
            .exists(".agent-notebook/archive/tasks/task.compare-parcel-carriers.md")
    );
}

#[test]
fn archive_and_restore_move_a_record_of_the_global_notebook() {
    let home = Home::new();
    let archive = ".agent-notebook/archive/notes/note.carrier-rates.md";
    let archived = home.anb(&["archive", "--global", "note.carrier-rates"]);
    assert_eq!(archived.status.code(), Some(0), "{archived:?}");
    assert!(home.home.exists(archive));
    let restored = home.anb(&["restore", "--global", "note.carrier-rates"]);
    assert_eq!(restored.status.code(), Some(0), "{restored:?}");
    assert!(home.home.exists(NOTE));
    assert!(!home.home.exists(archive));
}

#[test]
fn bind_removes_a_binding_from_a_record_of_the_global_notebook() {
    let home = Home::new();
    let unbound = home.anb(&[
        "bind",
        "--global",
        "decision.weigh-in-grams",
        "--remove",
        "src/parcel.rs",
    ]);
    assert_eq!(unbound.status.code(), Some(0), "{unbound:?}");
    assert!(!home.home.read(DECISION).contains("src/parcel.rs"));
}

#[test]
fn leaves_the_notebook_of_the_project_as_it_was() {
    let home = Home::new();
    let archived = home.anb(&["archive", "--global", "note.carrier-rates"]);
    assert_eq!(archived.status.code(), Some(0), "{archived:?}");
    assert!(!home.project.join(".agent-notebook/archive").exists());
}

#[test]
fn check_accepts_claude_s_configuration_directory_in_the_global_notebook_alone() {
    let home = Home::new();
    home.home.write(
        ".agent-notebook/config.toml",
        "format = 2\nclaude-config-dir = \"~/.claude-team\"\n",
    );
    let global = home.anb(&["check", "--global"]);
    assert!(!stdout(&global).contains("bad-config"), "{global:?}");
    fs::write(
        home.project.join(".agent-notebook/config.toml"),
        "format = 2\nclaude-config-dir = \"~/.claude-team\"\n",
    )
    .unwrap();
    let project = home.anb(&["check"]);
    assert!(
        stdout(&project).contains(
            "warning[bad-config]: claude-config-dir is ignored outside ~/.agent-notebook/config.toml"
        ),
        "{project:?}"
    );
}
