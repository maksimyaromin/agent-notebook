use super::*;

/// Five records of three types written on different days.
fn notebook() -> Repository {
    let repository = Repository::new();
    repository.write("src/shipping/parcel-weight.utils.ts", "export {};\n");
    repository.write(
        ".agent-notebook/config.toml",
        "format = 2\n\n[fields.priority]\non = [\"task\"]\n",
    );
    repository.record(
        ".agent-notebook/rules/decision.shipping-follows-parcel-weight.md",
        "Shipping follows what the parcel weighs, anchored at the standard box",
        "2026-11-02",
        "tags: stock\npaths:\n  - src/shipping/**\n",
        "",
    );
    repository.record(
        ".agent-notebook/rules/rule.ship-only-paid-orders.md",
        "Never ship an order before it is paid",
        "2026-09-08",
        "tags: payments, shipping\n",
        "",
    );
    repository.record(
        ".agent-notebook/tasks/task.cart-stock-warning-follows-the-current-warehouse.md",
        "The cart stock warning follows the current warehouse alone",
        "2026-11-12",
        "assignee: Bob Carter\ntags: stock\npriority: \"0\"\n",
        "",
    );
    repository.record(
        ".agent-notebook/notes/note.guest-checkout-option.md",
        "Guest checkout option",
        "2026-11-03",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/archive/tasks/task.stock-warning-email.md",
        "The stock warning email is sent per warehouse",
        "2026-10-01",
        "",
        "",
    );
    repository
}

fn lines(output: &Output) -> Vec<String> {
    stdout(output).lines().map(str::to_owned).collect()
}

#[test]
fn prints_every_record_of_the_working_set_newest_first_and_counts_them() {
    let listed = notebook().anb(&["list"]);
    assert_eq!(
        lines(&listed),
        [
            "task.cart-stock-warning-follows-the-current-warehouse  The cart stock warning follows the current warehouse alone",
            "note.guest-checkout-option  Guest checkout option",
            "decision.shipping-follows-parcel-weight  Shipping follows what the parcel weighs, anchored at the standard box",
            "rule.ship-only-paid-orders  Never ship an order before it is paid",
            "4 records",
        ]
    );
}

#[test]
fn selects_one_type_and_counts_it_by_its_noun() {
    let listed = notebook().anb(&["list", "rules"]);
    assert_eq!(lines(&listed).last().unwrap(), "2 rules");
}

#[test]
fn selects_the_records_whose_name_or_title_has_a_word_that_each_part_of_the_text_begins() {
    let listed = notebook().anb(&["list", "cart", "WARN"]);
    assert_eq!(
        lines(&listed),
        [
            "task.cart-stock-warning-follows-the-current-warehouse  The cart stock warning follows the current warehouse alone",
            "1 record",
        ]
    );
}

#[test]
fn selects_the_records_bound_to_a_path_as_the_first_touch_would() {
    let listed = notebook().anb(&[
        "list",
        "rules",
        "--path",
        "src/shipping/parcel-weight.utils.ts",
    ]);
    assert_eq!(
        lines(&listed),
        [
            "decision.shipping-follows-parcel-weight  Shipping follows what the parcel weighs, anchored at the standard box",
            "1 rule",
        ]
    );
}

#[test]
fn selects_the_records_bound_to_the_files_under_a_directory() {
    let listed = notebook().anb(&["list", "rules", "--path", "src/shipping"]);
    assert_eq!(
        lines(&listed),
        [
            "decision.shipping-follows-parcel-weight  Shipping follows what the parcel weighs, anchored at the standard box",
            "1 rule",
        ]
    );
}

#[test]
fn selects_by_a_tag_a_person_and_a_declared_field() {
    let repository = notebook();
    let tagged = repository.anb(&["list", "--tag", "payments"]);
    assert_eq!(
        lines(&tagged)[0],
        "rule.ship-only-paid-orders  Never ship an order before it is paid"
    );
    let assigned = repository.anb(&["list", "--assignee", "Bob Carter"]);
    assert_eq!(lines(&assigned).last().unwrap(), "1 record");
    let urgent = repository.anb(&["list", "tasks", "--field", "priority=0"]);
    assert_eq!(lines(&urgent).last().unwrap(), "1 task");
    let other = repository.anb(&["list", "tasks", "--field", "priority=1"]);
    assert_eq!(lines(&other), ["0 tasks"]);
    let carried = repository.anb(&["list", "--field", "priority"]);
    assert_eq!(lines(&carried).last().unwrap(), "1 record");
}

#[test]
fn adds_the_archive_with_archive_and_marks_its_lines() {
    let listed = notebook().anb(&["list", "tasks", "--archive"]);
    assert_eq!(
        lines(&listed),
        [
            "task.cart-stock-warning-follows-the-current-warehouse  The cart stock warning follows the current warehouse alone",
            "task.stock-warning-email  The stock warning email is sent per warehouse (archived)",
            "2 tasks",
        ]
    );
}

#[test]
fn prints_everything_without_a_limit() {
    let repository = Repository::new();
    for number in 1..=60 {
        repository.record(
            &format!(".agent-notebook/notes/note.filler-{number:02}.md"),
            &format!("Filler note {number}"),
            "2026-10-01",
            "",
            "",
        );
    }
    let listed = repository.anb(&["list"]);
    assert_eq!(lines(&listed).len(), 61);
    assert_eq!(lines(&listed).last().unwrap(), "60 records");
}

#[test]
fn counts_what_the_limit_left_out() {
    let listed = notebook().anb(&["list", "--limit", "1"]);
    assert_eq!(
        lines(&listed),
        [
            "task.cart-stock-warning-follows-the-current-warehouse  The cart stock warning follows the current warehouse alone",
            "1 record, 3 more: pass --limit",
        ]
    );
}

#[test]
fn with_json_prints_one_object_per_record_with_its_typed_fields() {
    let listed = notebook().anb(&["list", "rules", "--json"]);
    let records: Vec<serde_json::Value> = stdout(&listed)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(records.len(), 2);
    assert_eq!(
        records[0]["name"],
        "decision.shipping-follows-parcel-weight"
    );
    assert_eq!(records[0]["type"], "rule");
    assert_eq!(records[0]["created"], "2026-11-02");
    assert_eq!(records[0]["tags"][0], "stock");
    assert_eq!(records[0]["paths"][0], "src/shipping/**");
}
