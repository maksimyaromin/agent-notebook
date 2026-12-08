use super::*;

const METER: &str = ".agent-notebook/tasks/task.weigh-every-parcel.md";

fn with_meter_task() -> Repository {
    let repository = Repository::new();
    repository.record(METER, "Weigh every parcel", "2026-11-20", "", "Goal.\n");
    repository
}

mod a_task_named_exactly {
    use super::*;

    #[test]
    fn becomes_the_current_task_that_a_new_record_names() {
        let repository = with_meter_task();
        let started = repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(
            stdout(&started).starts_with(
                "     Started task.weigh-every-parcel\n             .agent-notebook/tasks/task.weigh-every-parcel.md\n"
            ),
            "{started:?}"
        );
        repository.anb(&["add", "note", "A parcel is one box"]);
        let record = repository.read(".agent-notebook/notes/note.a-parcel-is-one-box.md");
        assert!(
            record.contains("task: task.weigh-every-parcel\n"),
            "{record}"
        );
    }
}

mod a_task_named_by_text {
    use super::*;

    fn with_two_stock_tasks() -> Repository {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/tasks/task.cart-stock-warning-follows-the-current-warehouse.md",
            "The cart stock warning follows the current warehouse alone",
            "2026-11-20",
            "",
            "",
        );
        repository.record(
            ".agent-notebook/tasks/task.stock-warning-email-per-warehouse.md",
            "The stock warning email is sent per warehouse",
            "2026-11-21",
            "",
            "",
        );
        repository
    }

    #[test]
    fn starts_the_one_open_task_whose_words_each_part_begins() {
        let repository = with_two_stock_tasks();
        let started = repository.anb(&["start", "Cart", "sto"]);
        assert!(
            stdout(&started).starts_with(
                "     Started task.cart-stock-warning-follows-the-current-warehouse\n"
            ),
            "{started:?}"
        );
    }

    #[test]
    fn that_matches_several_open_tasks_lists_them_and_starts_none() {
        let repository = with_two_stock_tasks();
        let started = repository.anb(&["start", "stock warning"]);
        assert_eq!(
            refusal(&started),
            "error[ambiguous-task]: 2 open tasks match \"stock warning\""
        );
        assert!(!repository.exists(".agent-notebook/local/state/task"));
    }

    #[test]
    fn that_matches_only_a_closed_task_says_it_is_closed() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/archive/tasks/task.stock-warning-email-per-warehouse.md",
            "The stock warning email is sent per warehouse",
            "2026-11-21",
            "",
            "",
        );
        let started = repository.anb(&["start", "stock email"]);
        assert_eq!(
            refusal(&started),
            "error[closed-task]: task.stock-warning-email-per-warehouse is closed"
        );
    }

    #[test]
    fn that_matches_only_a_closed_local_task_says_it_is_closed() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/local/archive/tasks/task.stock-warning-email-per-warehouse.md",
            "The stock warning email is sent per warehouse",
            "2026-11-21",
            "",
            "",
        );
        let started = repository.anb(&["start", "stock email"]);
        assert_eq!(
            refusal(&started),
            "error[closed-task]: task.stock-warning-email-per-warehouse is closed"
        );
    }

    #[test]
    fn that_matches_nothing_is_refused() {
        let repository = with_two_stock_tasks();
        let started = repository.anb(&["start", "invoices"]);
        assert!(
            refusal(&started).starts_with("error[no-record]: "),
            "{started:?}"
        );
    }

    #[test]
    fn naming_a_decision_is_refused() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/decisions/decision.shipping-follows-parcel-weight.md",
            "Shipping follows what the parcel weighs",
            "2026-11-21",
            "",
            "",
        );
        let started = repository.anb(&["start", "decision.shipping-follows-parcel-weight"]);
        assert_eq!(
            refusal(&started),
            "error[not-a-task]: decision.shipping-follows-parcel-weight is a decision"
        );
    }
}

mod a_started_task {
    use super::*;

    #[test]
    fn replies_with_its_assignee_its_branch_and_its_next_step() {
        let repository = Repository::new();
        repository.git(&[
            "switch",
            "--quiet",
            "--create",
            "fix/cart-stock-warning-for-the-current-warehouse",
        ]);
        repository.record(
            ".agent-notebook/tasks/task.cart-stock-warning-follows-the-current-warehouse.md",
            "The cart stock warning follows the current warehouse alone",
            "2026-11-20",
            "assignee: Bob Carter\n",
            "- [x] the warning reads the current warehouse\n- [x] the email keeps its own rule\n- [ ] the order view keeps the summed rule, and its test says so\n",
        );
        let started = repository.anb(&[
            "start",
            "task.cart-stock-warning-follows-the-current-warehouse",
        ]);
        assert_eq!(
            stdout(&started),
            "     Started task.cart-stock-warning-follows-the-current-warehouse
             .agent-notebook/tasks/task.cart-stock-warning-follows-the-current-warehouse.md
             assignee: Bob Carter
             branch: fix/cart-stock-warning-for-the-current-warehouse, written to the task
             next step (3 of 3): the order view keeps the summed rule, and its test says so
"
        );
    }

    #[test]
    fn on_a_branch_records_the_branch_in_the_task() {
        let repository = with_meter_task();
        repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
        repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(repository.read(METER).contains("branch: fix/scale\n"));
    }

    #[test]
    fn on_the_default_branch_records_no_branch() {
        let repository = with_meter_task();
        repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(!repository.read(METER).contains("branch:"));
    }

    #[test]
    fn records_no_branch_when_start_record_branch_is_off() {
        let repository = with_meter_task();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[start]\nrecord-branch = false\n",
        );
        repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
        repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(!repository.read(METER).contains("branch:"));
    }

    #[test]
    fn records_no_branch_when_an_extended_file_turns_start_record_branch_off() {
        let repository = with_meter_task();
        repository.write(
            ".claude/skills/our-method/anb.toml",
            "[start]\nrecord-branch = false\n",
        );
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nextends = [\".claude/skills/our-method/anb.toml\"]\n",
        );
        repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
        repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(!repository.read(METER).contains("branch:"));
    }

    #[test]
    fn without_an_assignee_is_assigned_to_the_person_who_starts_it() {
        let repository = with_meter_task();
        let started = repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(
            stdout(&started).contains("             assignee: Alice Baker\n"),
            "{started:?}"
        );
        assert!(repository.read(METER).contains("assignee: Alice Baker\n"));
    }

    #[test]
    fn assigned_to_someone_else_keeps_its_assignee() {
        let repository = Repository::new();
        repository.record(
            METER,
            "Weigh every parcel",
            "2026-11-20",
            "assignee: Bob Carter\n",
            "",
        );
        repository.anb(&["start", "task.weigh-every-parcel"]);
        assert!(repository.read(METER).contains("assignee: Bob Carter\n"));
    }
}

#[test]
fn with_json_prints_the_typed_fields_of_the_reply_and_no_sentence() {
    let repository = with_meter_task();
    repository.git(&["switch", "--quiet", "--create", "fix/scale"]);
    let started = repository.anb(&["start", "task.weigh-every-parcel", "--json"]);
    let reply: serde_json::Value = serde_json::from_str(&stdout(&started)).unwrap();
    assert_eq!(reply["code"], "started");
    assert_eq!(reply["record"], "task.weigh-every-parcel");
    assert_eq!(reply["branch"], "fix/scale");
    assert_eq!(reply["branch_written"], true);
    assert_eq!(reply["assignee"], "Alice Baker");
}

#[test]
fn on_main_records_main_where_the_remote_names_another_default_branch() {
    let repository = with_meter_task();
    repository.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/develop",
    ]);
    repository.anb(&["start", "task.weigh-every-parcel"]);
    assert!(repository.read(METER).contains("branch: main\n"));
}
