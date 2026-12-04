use super::*;

const METER: &str = ".agent-notebook/tasks/task.weigh-every-parcel.md";
const CLOSED: &str = ".agent-notebook/archive/tasks/task.weigh-every-parcel.md";
const DECISION: &str = ".agent-notebook/decisions/decision.a-parcel-is-one-box.md";

fn today() -> String {
    jiff::Zoned::now().date().to_string()
}

/// A repository whose current task is task.weigh-every-parcel, with a
/// decision that names it.
fn with_current_task() -> Repository {
    let repository = Repository::new();
    repository.record(
        METER,
        "Weigh every parcel",
        "2026-11-20",
        "",
        "Every parcel is weighed.\n",
    );
    repository.record(
        DECISION,
        "A parcel is one box",
        "2026-11-21",
        "task: task.weigh-every-parcel\n",
        "",
    );
    repository.write(
        ".agent-notebook/local/state/task",
        "task.weigh-every-parcel\nmain\n",
    );
    repository
}

fn task_of_a_new_note(repository: &Repository) -> Option<String> {
    let added = repository.anb(&["add", "note", "Weighed", "--json"]);
    let reply: serde_json::Value = serde_json::from_str(&stdout(&added)).unwrap();
    reply["task"].as_str().map(str::to_owned)
}

#[test]
fn appends_the_outcome_moves_the_task_to_the_archive_and_ends_the_current_task() {
    let repository = with_current_task();
    let before = repository.read(METER);
    let closed = repository.anb(&["close", "--outcome", "Every parcel is weighed."]);
    assert!(
        stdout(&closed).starts_with(&format!(
            "      Closed task.weigh-every-parcel\n             {CLOSED}\n"
        )),
        "{closed:?}"
    );
    assert_eq!(
        repository.read(CLOSED),
        format!(
            "{before}- {} Alice Baker: Every parcel is weighed.\n",
            today()
        )
    );
    assert!(!repository.exists(METER));
    assert_eq!(task_of_a_new_note(&repository), None);
}

#[test]
fn ends_the_task_of_the_session_too() {
    let repository = with_current_task();
    let in_session = |args: &[&str]| {
        repository
            .command(args)
            .env("ANB_SESSION", "export")
            .output()
            .unwrap()
    };
    in_session(&["start", "task.weigh-every-parcel"]);
    in_session(&["close", "--outcome", "Done."]);
    let added = in_session(&["add", "note", "Weighed", "--json"]);
    let reply: serde_json::Value = serde_json::from_str(&stdout(&added)).unwrap();
    assert_eq!(reply["task"], serde_json::Value::Null);
}

#[test]
fn without_an_outcome_is_refused() {
    let repository = with_current_task();
    let closed = repository.anb(&["close"]);
    assert_eq!(
        refusal(&closed),
        "error[no-outcome]: a task is closed with an outcome"
    );
    assert!(repository.exists(METER));
}

#[test]
fn without_an_outcome_closes_where_close_outcome_is_off() {
    let repository = with_current_task();
    repository.write(
        ".agent-notebook/config.toml",
        "format = 2\n\n[close]\noutcome = false\n",
    );
    let before = repository.read(METER);
    let closed = repository.anb(&["close"]);
    assert_eq!(closed.status.code(), Some(0), "{closed:?}");
    assert_eq!(repository.read(CLOSED), before);
}

#[test]
fn a_named_task_closes_that_task() {
    let repository = with_current_task();
    repository.record(
        ".agent-notebook/tasks/task.price-rounding.md",
        "Price rounding",
        "2026-11-21",
        "",
        "",
    );
    repository.anb(&["close", "task.price-rounding", "--outcome", "Dropped."]);
    assert!(repository.exists(".agent-notebook/archive/tasks/task.price-rounding.md"));
    assert!(repository.exists(METER));
}

#[test]
fn removes_the_branch_from_the_task() {
    let repository = Repository::new();
    repository.record(
        METER,
        "Weigh every parcel",
        "2026-11-20",
        "branch: fix/scale\n",
        "",
    );
    repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
    repository.anb(&["close", "--outcome", "Done."]);
    assert!(!repository.read(CLOSED).contains("branch:"));
}

mod the_records_that_name_the_task {
    use super::*;

    #[test]
    fn stay_in_the_working_set_by_default() {
        let repository = with_current_task();
        let closed = repository.anb(&["close", "--outcome", "Done."]);
        assert!(
            stdout(&closed).contains(
                "        Kept decision.a-parcel-is-one-box\n             it names this task and stays in the working set\n"
            ),
            "{closed:?}"
        );
        assert!(repository.exists(DECISION));
    }

    #[test]
    fn move_to_the_archive_where_close_records_is_archive() {
        let repository = with_current_task();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[close]\nrecords = \"archive\"\n",
        );
        let closed = repository.anb(&["close", "--outcome", "Done."]);
        assert!(
            stdout(&closed).contains("    Archived decision.a-parcel-is-one-box\n"),
            "{closed:?}"
        );
        assert!(
            repository
                .exists(".agent-notebook/archive/decisions/decision.a-parcel-is-one-box.md")
        );
    }

    #[test]
    fn move_to_the_archive_where_an_extended_file_sets_close_records_to_archive() {
        let repository = with_current_task();
        repository.write(
            ".claude/skills/our-method/anb.toml",
            "[close]\nrecords = \"archive\"\n",
        );
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nextends = [\".claude/skills/our-method/anb.toml\"]\n",
        );
        repository.anb(&["close", "--outcome", "Done."]);
        assert!(!repository.exists(DECISION));
    }

    #[test]
    fn move_to_the_archive_with_with_records() {
        let repository = with_current_task();
        repository.anb(&["close", "--outcome", "Done.", "--with-records"]);
        assert!(!repository.exists(DECISION));
    }

    #[test]
    fn stay_with_keep_records_where_close_records_is_archive() {
        let repository = with_current_task();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[close]\nrecords = \"archive\"\n",
        );
        repository.anb(&["close", "--outcome", "Done.", "--keep-records"]);
        assert!(repository.exists(DECISION));
    }
}

#[test]
fn a_local_task_moves_to_the_archive_under_local() {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/local/tasks/task.compare-search-vendors.md",
        "Compare search vendors",
        "2026-12-01",
        "",
        "",
    );
    let closed = repository.anb(&["close", "task.compare-search-vendors", "--outcome", "Done."]);
    assert_eq!(closed.status.code(), Some(0), "{closed:?}");
    assert!(
        repository.exists(".agent-notebook/local/archive/tasks/task.compare-search-vendors.md")
    );
    assert!(!repository.exists(".agent-notebook/archive/tasks/task.compare-search-vendors.md"));
}

#[test]
fn keeps_the_working_files_and_counts_them() {
    let repository = with_current_task();
    let files = ".agent-notebook/local/files/task.weigh-every-parcel";
    repository.write(&format!("{files}/stock-research.md"), "12345");
    repository.write(&format!("{files}/review.md"), "1234567890");
    let closed = repository.anb(&["close", "--outcome", "Done."]);
    assert!(
        stdout(&closed).contains(&format!(
            "        Kept {files}/\n             2 files, 15B\n"
        )),
        "{closed:?}"
    );
    assert!(repository.exists(&format!("{files}/review.md")));
}

#[test]
fn warns_of_the_steps_left_unchecked() {
    let repository = Repository::new();
    repository.record(
        METER,
        "Weigh every parcel",
        "2026-11-20",
        "",
        "- [x] weigh the parcel\n- [ ] weigh the return\n",
    );
    let closed = repository.anb(&["close", "task.weigh-every-parcel", "--outcome", "Done."]);
    assert!(
        stdout(&closed).ends_with("warning: 1 step is unchecked\n"),
        "{closed:?}"
    );
}
