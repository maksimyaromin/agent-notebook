//! The current task, found in the three ways of the format: by the
//! session, by the working tree, by the branch.

use super::*;

fn with_two_tasks() -> Repository {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/tasks/task.weigh-every-parcel.md",
        "Weigh every parcel",
        "2026-11-20",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/tasks/task.price-rounding.md",
        "Price rounding",
        "2026-11-21",
        "",
        "",
    );
    repository
}

/// The task a new note names when `session`, if any, adds it.
fn task_of_a_new_note(repository: &Repository, session: Option<&str>) -> Option<String> {
    let mut command = repository.command(&["add", "note", "A parcel is one box", "--json"]);
    command.env_remove("ANB_SESSION");
    if let Some(session) = session {
        command.env("ANB_SESSION", session);
    }
    let added = command.output().unwrap();
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    fs::remove_file(
        repository
            .root()
            .join(".agent-notebook/notes/note.a-parcel-is-one-box.md"),
    )
    .unwrap();
    let reply: serde_json::Value = serde_json::from_str(&stdout(&added)).unwrap();
    reply["task"].as_str().map(str::to_owned)
}

fn start_in(repository: &Repository, session: &str, task: &str) {
    let started = repository
        .command(&["start", task])
        .env("ANB_SESSION", session)
        .output()
        .unwrap();
    assert_eq!(started.status.code(), Some(0), "{started:?}");
}

#[test]
fn of_a_session_is_the_task_that_session_started() {
    let repository = with_two_tasks();
    start_in(&repository, "export", "task.weigh-every-parcel");
    start_in(&repository, "pricing", "task.price-rounding");
    assert_eq!(
        task_of_a_new_note(&repository, Some("export")).as_deref(),
        Some("task.weigh-every-parcel")
    );
    assert_eq!(
        task_of_a_new_note(&repository, Some("pricing")).as_deref(),
        Some("task.price-rounding")
    );
}

#[test]
fn of_a_new_session_is_the_task_of_the_working_tree() {
    let repository = with_two_tasks();
    start_in(&repository, "export", "task.weigh-every-parcel");
    assert_eq!(
        task_of_a_new_note(&repository, Some("review")).as_deref(),
        Some("task.weigh-every-parcel")
    );
}

#[test]
fn on_a_fresh_clone_is_the_one_open_task_that_names_the_branch() {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/tasks/task.weigh-every-parcel.md",
        "Weigh every parcel",
        "2026-11-20",
        "branch: fix/scale\n",
        "",
    );
    repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
    assert_eq!(
        task_of_a_new_note(&repository, None).as_deref(),
        Some("task.weigh-every-parcel")
    );
}

#[test]
fn is_never_a_closed_task() {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/archive/tasks/task.weigh-every-parcel.md",
        "Weigh every parcel",
        "2026-11-20",
        "",
        "",
    );
    repository.write(
        ".agent-notebook/local/state/task",
        "task.weigh-every-parcel\nmain\n",
    );
    assert_eq!(task_of_a_new_note(&repository, None), None);
}

#[test]
fn of_a_session_whose_id_is_not_a_plain_file_name_is_the_task_of_the_working_tree() {
    let repository = with_two_tasks();
    start_in(&repository, "export", "task.weigh-every-parcel");
    start_in(&repository, "../escaped", "task.price-rounding");
    assert!(!repository.exists(".agent-notebook/local/state/escaped"));
    assert_eq!(
        repository.read(".agent-notebook/local/state/task"),
        "task.price-rounding\nmain\n"
    );
    assert_eq!(
        task_of_a_new_note(&repository, Some("export")).as_deref(),
        Some("task.weigh-every-parcel")
    );
}
