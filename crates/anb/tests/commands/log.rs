use super::*;

const METER: &str = ".agent-notebook/tasks/task.weigh-every-parcel.md";

fn today() -> String {
    jiff::Zoned::now().date().to_string()
}

/// A repository whose current task, task.weigh-every-parcel, has a goal and
/// one log entry.
fn with_current_task() -> Repository {
    let repository = Repository::new();
    repository.record(
        METER,
        "Weigh every parcel",
        "2026-11-20",
        "",
        "Every parcel is weighed.\n\n- 2026-11-21 Maksim Yaromin: The scale reads the parcel.\n",
    );
    repository.write(
        ".agent-notebook/local/state/task",
        "task.weigh-every-parcel\nmain\n",
    );
    repository
}

#[test]
fn appends_one_dated_entry_and_changes_no_other_byte() {
    let repository = with_current_task();
    let before = repository.read(METER);
    let logged = repository.anb(&["log", "Committed, rebased on main."]);
    assert_eq!(logged.status.code(), Some(0), "{logged:?}");
    assert_eq!(
        repository.read(METER),
        format!(
            "{before}- {} Maksim Yaromin: Committed, rebased on main.\n",
            today()
        )
    );
}

#[test]
fn names_the_agent_after_the_author_and_replies_with_the_entry() {
    let repository = with_current_task();
    let logged = repository
        .command(&[
            "log",
            "The order view keeps the summed rule; its test states it.",
        ])
        .env("ANB_AGENT", "claude-code")
        .output()
        .unwrap();
    assert_eq!(
        stdout(&logged),
        format!(
            "      Logged task.weigh-every-parcel
             {} Maksim Yaromin/claude-code: The order view keeps the summed rule; its test states it.
",
            today()
        )
    );
}

#[test]
fn indents_the_continuation_lines_of_a_text_by_two_spaces() {
    let repository = with_current_task();
    repository.anb(&[
        "log",
        "Two findings:\nthe meter double counts\nthe cache hides it",
    ]);
    assert!(
        repository.read(METER).ends_with(&format!(
            "- {} Maksim Yaromin: Two findings:\n  the meter double counts\n  the cache hides it\n",
            today()
        )),
        "{}",
        repository.read(METER)
    );
}

#[test]
fn to_a_named_task_leaves_the_current_task_alone() {
    let repository = with_current_task();
    let rounding = ".agent-notebook/tasks/task.price-rounding.md";
    repository.record(rounding, "Price rounding", "2026-11-21", "", "");
    let before = repository.read(METER);
    repository.anb(&["log", "Rounded half up.", "--task", "task.price-rounding"]);
    assert!(
        repository
            .read(rounding)
            .ends_with("Maksim Yaromin: Rounded half up.\n")
    );
    assert_eq!(repository.read(METER), before);
}

#[test]
fn without_a_current_task_is_refused() {
    let repository = Repository::new();
    let logged = repository.anb(&["log", "Committed."]);
    assert_eq!(refusal(&logged), "error[no-task]: no current task");
}

#[test]
fn to_a_closed_task_is_refused() {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/archive/tasks/task.weigh-every-parcel.md",
        "Weigh every parcel",
        "2026-11-20",
        "",
        "",
    );
    let logged = repository.anb(&["log", "Committed.", "--task", "task.weigh-every-parcel"]);
    assert_eq!(
        refusal(&logged),
        "error[closed-task]: task.weigh-every-parcel is closed"
    );
}

#[test]
fn on_a_branch_two_open_tasks_name_is_refused() {
    let repository = Repository::new();
    for name in ["weigh-every-parcel", "price-rounding"] {
        repository.record(
            &format!(".agent-notebook/tasks/task.{name}.md"),
            name,
            "2026-11-20",
            "branch: fix/scale\n",
            "",
        );
    }
    repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
    let logged = repository.anb(&["log", "Committed."]);
    assert_eq!(
        refusal(&logged),
        "error[ambiguous-task]: 2 open tasks name the branch fix/scale"
    );
}

#[test]
fn after_a_last_line_without_a_line_end_starts_on_a_line_of_its_own() {
    let repository = Repository::new();
    repository.record(
        METER,
        "Weigh every parcel",
        "2026-11-20",
        "",
        "Every parcel is weighed.",
    );
    repository.anb(&["log", "Committed.", "--task", "task.weigh-every-parcel"]);
    assert!(
        repository.read(METER).ends_with(&format!(
            "Every parcel is weighed.\n- {} Maksim Yaromin: Committed.\n",
            today()
        )),
        "{}",
        repository.read(METER)
    );
}

#[test]
fn in_a_file_with_crlf_line_ends_with_crlf() {
    let repository = Repository::new();
    repository.write(
        METER,
        "---\r\ntitle: Weigh every parcel\r\nauthor: Maksim Yaromin\r\ncreated: 2026-11-20\r\n---\r\nGoal.\r\n",
    );
    let before = repository.read(METER);
    repository.anb(&["log", "One\ntwo", "--task", "task.weigh-every-parcel"]);
    assert_eq!(
        repository.read(METER),
        format!("{before}- {} Maksim Yaromin: One\r\n  two\r\n", today())
    );
}
