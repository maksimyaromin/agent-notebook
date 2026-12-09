use super::*;

#[test]
fn with_global_in_a_project_without_a_notebook_reads_the_global_notebook() {
    let home = Repository::new();
    home.record(
        ".agent-notebook/rules/decision.write-prompts-in-english.md",
        "Write prompts in English only",
        "2026-11-02",
        "",
        "",
    );
    let project = home.root().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let initialized = std::process::Command::new("git")
        .current_dir(&project)
        .args(["init", "--quiet"])
        .output()
        .unwrap();
    assert!(initialized.status.success());
    let shown = home
        .command(&["show", "decision.write-prompts-in-english", "--global"])
        .current_dir(&project)
        .output()
        .unwrap();
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    assert!(
        stdout(&shown).starts_with(
            "decision.write-prompts-in-english\n  type: rule\n  file: ~/.agent-notebook/rules/decision.write-prompts-in-english.md\n"
        ),
        "{}",
        stdout(&shown)
    );
}

#[test]
fn with_global_keeps_the_refusal_of_a_project_notebook_of_format_1() {
    let home = Repository::new();
    let project = home.root().join("project");
    std::fs::create_dir_all(project.join(".agent-notebook")).unwrap();
    std::fs::write(project.join(".agent-notebook/config.toml"), "format = 1\n").unwrap();
    let initialized = std::process::Command::new("git")
        .current_dir(&project)
        .args(["init", "--quiet"])
        .output()
        .unwrap();
    assert!(initialized.status.success());
    let shown = home
        .command(&["show", "note.cart-total", "--global"])
        .current_dir(&project)
        .output()
        .unwrap();
    assert_eq!(
        refusal(&shown),
        "error[older-format]: this notebook is format 1"
    );
}

const OLD: &str = "src/catalog/price-list.service.ts";
const NEW: &str = "src/pricing/price-catalog.service.ts";
const RULE: &str = ".agent-notebook/rules/decision.price-change-leaves-placed-orders.md";

/// A rule bound to a file a later commit renamed, with a link to an
/// archived decision and an archived note that names it.
fn a_renamed_rule() -> Repository {
    let repository = Repository::new();
    repository.write(OLD, "export class PriceListService {}\n");
    repository.record(
        RULE,
        "A price changed in the catalog leaves the totals of placed orders as they were",
        "2026-10-26",
        &format!("paths:\n  - {OLD}\nlinks:\n  - decision.order-snapshot-origins\n"),
        "A price the shop owner changes applies from the next order on.\n",
    );
    repository.record(
        ".agent-notebook/archive/decisions/decision.order-snapshot-origins.md",
        "An order snapshot keeps where each price came from",
        "2026-09-14",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/archive/notes/decision.refund-review-keeps-the-receipt.md",
        "A refund review keeps the receipt",
        "2026-09-20",
        "",
        "It applies decision.price-change-leaves-placed-orders.\n",
    );
    repository.commit("Bob Carter", "2026-10-26", "remember the rule");
    std::fs::create_dir_all(repository.root().join("src/pricing")).unwrap();
    repository.git(&["mv", OLD, NEW]);
    repository.commit("Alice Baker", "2026-10-27", "move prices into pricing");
    repository
}

#[test]
fn prints_the_record_under_what_its_file_cannot_say_about_itself() {
    let repository = a_renamed_rule();
    let shown = repository.anb(&["show", "decision.price-change-leaves-placed-orders"]);
    assert_eq!(
        stdout(&shown),
        format!(
            "decision.price-change-leaves-placed-orders
  type: rule
  file: {RULE}
  bound to: {OLD} (moved to {NEW})
  links to: decision.order-snapshot-origins (archived)
  named by: decision.refund-review-keeps-the-receipt (archived)

{}",
            repository.read(RULE)
        )
    );
}

#[test]
fn prints_a_task_with_its_records_and_its_working_files() {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/tasks/task.weigh-every-parcel.md",
        "Weigh every parcel",
        "2026-11-20",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/notes/note.a-parcel-is-one-box.md",
        "A parcel is one box",
        "2026-11-21",
        "task: task.weigh-every-parcel\n",
        "",
    );
    repository.write(
        ".agent-notebook/local/files/task.weigh-every-parcel/stock-research.md",
        "Twelve bytes",
    );
    let shown = repository.anb(&["show", "task.weigh-every-parcel"]);
    let text = stdout(&shown);
    let header: Vec<&str> = text.lines().take(5).collect();
    assert_eq!(
        header,
        [
            "task.weigh-every-parcel",
            "  type: task",
            "  file: .agent-notebook/tasks/task.weigh-every-parcel.md",
            "  records: note.a-parcel-is-one-box",
            "  files: .agent-notebook/local/files/task.weigh-every-parcel/stock-research.md (12 bytes)",
        ]
    );
}

#[test]
fn of_a_name_no_record_has_is_refused_with_the_nearest_names() {
    let repository = a_renamed_rule();
    let shown = repository.anb(&["show", "decision.price-change"]);
    assert_eq!(
        refusal(&shown),
        "error[no-record]: no record is named decision.price-change"
    );
}

#[test]
fn of_a_name_no_record_has_offers_as_many_nearest_names_as_the_settings_allow() {
    let repository = a_renamed_rule();
    repository.write(
        ".agent-notebook/local/config.toml",
        "[messages]\nmax-nearest-names = 1\n",
    );
    let shown = repository.anb(&["show", "decision.price-change", "--json"]);
    let refusal: serde_json::Value = serde_json::from_str(&stdout(&shown)).unwrap();
    assert_eq!(refusal["code"], "no-record", "{refusal}");
    assert_eq!(
        refusal["nearest"].as_array().map(Vec::len),
        Some(1),
        "{refusal}"
    );
}

#[test]
fn with_json_prints_the_typed_fields() {
    let repository = a_renamed_rule();
    let shown = repository.anb(&[
        "show",
        "decision.price-change-leaves-placed-orders",
        "--json",
    ]);
    let record: serde_json::Value = serde_json::from_str(&stdout(&shown)).unwrap();
    assert_eq!(record["name"], "decision.price-change-leaves-placed-orders");
    assert_eq!(record["type"], "rule");
    assert_eq!(record["bindings"][0]["status"], "moved");
    assert_eq!(record["bindings"][0]["to"][0], NEW);
    assert_eq!(
        record["named_by"][0]["record"],
        "decision.refund-review-keeps-the-receipt"
    );
    assert_eq!(record["text"], repository.read(RULE));
}
