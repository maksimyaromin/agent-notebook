//! What a session is told, computed as data: the session-start facts, the
//! records bound to a file the agent touches, and the records a user's
//! message names.

use anb_core::MemoryStorage;
use anb_core::config::{Config, Content, KeyLines, Table, Value};
use anb_core::context::{
    BindingStatus, BoundRecord, CurrentTask, SessionTask, Vocabulary, prompt, session, touch,
};
use anb_core::message::Titled;
use anb_core::notebook::Notebook;
use anb_core::record::{Name, Type};
use anb_core::tree::MemoryTree;
use anb_core::write::NextStep;
use std::collections::BTreeSet;

const DIRECTORY: &str = ".agent-notebook";

fn name(text: &str) -> Name {
    Name::parse(text).expect("a valid name")
}

/// A record titled `title`, created on `created`, with `extra` lines in its
/// frontmatter and `body` after it.
fn record(title: &str, created: &str, extra: &str, body: &str) -> String {
    format!("---\ntitle: {title}\nauthor: Alice Baker\ncreated: {created}\n{extra}---\n{body}")
}

fn titled(title: &str) -> String {
    record(title, "2026-12-04", "", "")
}

fn bound(title: &str, item: &str) -> String {
    record(title, "2026-12-04", &format!("paths:\n  - {item}\n"), "")
}

fn load(files: &[(&str, String)]) -> Notebook {
    let storage = MemoryStorage::from_files(files.iter().cloned());
    Notebook::load(&storage, DIRECTORY).expect("the storage answers")
}

fn tree(files: &[(&str, &str)]) -> MemoryTree {
    MemoryTree::from_files(
        files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes().to_vec())),
    )
}

fn config(team: &[(&str, Value)]) -> Config {
    let mut table = Table::new();
    for (key, value) in team {
        let (section, setting) = key.split_once('.').expect("a section and a key");
        let Value::Table(inner) = table
            .entry(section.to_owned())
            .or_insert_with(|| Value::Table(Table::new()))
        else {
            unreachable!("a section is a table")
        };
        inner.insert(setting.to_owned(), value.clone());
    }
    Config::from_layers(
        DIRECTORY,
        false,
        Content::Table {
            table,
            lines: KeyLines::new(),
        },
        Content::Missing,
        |_| Content::Missing,
    )
}

fn nothing_delivered() -> BTreeSet<Name> {
    BTreeSet::new()
}

mod the_session_start {
    use super::*;

    fn started(notebook: &Notebook, global: Option<&Notebook>) -> anb_core::context::Session {
        session(
            notebook,
            global,
            &MemoryTree::new(),
            &CurrentTask::None,
            None,
            &Config::default(),
        )
        .expect("the tree answers")
    }

    #[test]
    fn lists_the_titles_of_the_shared_rules_that_name_no_path_in_the_order_of_their_names() {
        let notebook = load(&[
            (
                "rules/decision.ship-only-paid-orders.md",
                titled("Never ship an order before its payment is captured"),
            ),
            (
                "rules/decision.a-price-is-stored-in-cents.md",
                titled("A price is stored in cents"),
            ),
            (
                "rules/decision.shipping-follows-parcel-weight.md",
                bound("Shipping follows what the parcel weighs", "src/shipping/**"),
            ),
            (
                "archive/rules/decision.old-rule.md",
                titled("An archived rule"),
            ),
        ]);
        assert_eq!(
            started(&notebook, None).rules,
            [
                "A price is stored in cents",
                "Never ship an order before its payment is captured",
            ]
        );
    }

    #[test]
    fn lists_the_personal_rules_of_this_project_then_those_of_the_global_notebook_apart() {
        let notebook = load(&[
            ("rules/decision.shared.md", titled("A shared rule")),
            ("local/rules/decision.mine.md", titled("A rule of mine")),
            (
                "local/archive/rules/decision.ended.md",
                titled("A rule of mine that ended"),
            ),
            (
                "local/rules/decision.bound.md",
                bound("A rule of mine for one file", "README.md"),
            ),
        ]);
        let global = load(&[(
            "rules/decision.everywhere.md",
            titled("A rule of mine in every project"),
        )]);
        let started = started(&notebook, Some(&global));
        assert_eq!(started.rules, ["A shared rule"]);
        assert_eq!(started.local, ["A rule of mine"]);
        assert_eq!(started.global, ["A rule of mine in every project"]);
    }

    #[test]
    fn counts_the_errors_the_check_finds() {
        let notebook = load(&[(
            "decisions/decision.gone.md",
            bound("A decision on a file that is gone", "libs/gone.ts"),
        )]);
        assert_eq!(started(&notebook, None).errors, Some(1));
    }

    #[test]
    fn counts_no_errors_when_the_check_is_off_at_session_start() {
        let notebook = load(&[(
            "decisions/decision.gone.md",
            bound("A decision on a file that is gone", "libs/gone.ts"),
        )]);
        let found = session(
            &notebook,
            None,
            &MemoryTree::new(),
            &CurrentTask::None,
            None,
            &config(&[("session-start.run-check", Value::Boolean(false))]),
        )
        .expect("the tree answers");
        assert_eq!(found.errors, None);
    }
}

mod the_current_task {
    use super::*;

    const TASK: &str = "tasks/task.cart-stock-warning-follows-the-current-warehouse.md";
    const BODY: &str = "The cart's low-stock warning still speaks for a sum.

- [x] isStockWarningReached judges one warehouse
- [x] the controller's cart view answers for the current warehouse
- [ ] the order view keeps the summed rule, and its test says so

- 2026-11-12 Bob Carter/claude-code: Built on the fix branch off main.
- 2026-11-12 Bob Carter/claude-code: Committed, rebased on main; pull request #128 open against main with reviewers.
";

    fn notebook() -> Notebook {
        load(&[(
            TASK,
            record(
                "The cart stock warning follows the current warehouse alone",
                "2026-11-12",
                "assignee: Bob Carter\n",
                BODY,
            ),
        )])
    }

    fn task(person: &str, config: &Config) -> anb_core::context::Task {
        let current = CurrentTask::One(name(
            "task.cart-stock-warning-follows-the-current-warehouse",
        ));
        let found = session(
            &notebook(),
            None,
            &MemoryTree::new(),
            &current,
            Some(person),
            config,
        )
        .expect("the tree answers");
        match found.task {
            SessionTask::One(task) => *task,
            other => panic!("expected the current task, found {other:?}"),
        }
    }

    #[test]
    fn is_given_with_its_title_its_first_unchecked_step_and_its_file() {
        let task = task("Bob Carter", &Config::default());
        assert_eq!(
            task.title,
            "The cart stock warning follows the current warehouse alone"
        );
        assert_eq!(
            task.next_step,
            Some(NextStep {
                position: 3,
                count: 3,
                text: "the order view keeps the summed rule, and its test says so".to_owned(),
            })
        );
        assert_eq!(task.file, format!("{DIRECTORY}/{TASK}"));
    }

    #[test]
    fn carries_the_last_entry_of_its_log_by_default() {
        let task = task("Bob Carter", &Config::default());
        let texts: Vec<&str> = task.log.iter().map(|entry| entry.text.as_str()).collect();
        assert_eq!(
            texts,
            ["Committed, rebased on main; pull request #128 open against main with reviewers."]
        );
    }

    #[test]
    fn carries_as_many_entries_as_the_settings_ask_for_oldest_first() {
        let task = task(
            "Bob Carter",
            &config(&[("session-start.log-entries", Value::Integer(2))]),
        );
        let texts: Vec<&str> = task.log.iter().map(|entry| entry.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Built on the fix branch off main.",
                "Committed, rebased on main; pull request #128 open against main with reviewers.",
            ]
        );
    }

    #[test]
    fn names_no_assignee_when_the_task_is_assigned_to_the_person_who_asks() {
        assert_eq!(task("Bob Carter", &Config::default()).assignee, None);
    }

    #[test]
    fn names_the_assignee_when_the_task_is_someone_else_s() {
        assert_eq!(
            task("Alice Baker", &Config::default()).assignee.as_deref(),
            Some("Bob Carter")
        );
    }

    #[test]
    fn several_open_tasks_on_the_branch_are_named_and_none_is_chosen() {
        let current = CurrentTask::Several {
            branch: "fix/low-stock-warning".to_owned(),
            tasks: vec![name("task.a"), name("task.b")],
        };
        let found = session(
            &notebook(),
            None,
            &MemoryTree::new(),
            &current,
            None,
            &Config::default(),
        )
        .expect("the tree answers");
        assert_eq!(
            found.task,
            SessionTask::Several {
                branch: "fix/low-stock-warning".to_owned(),
                tasks: vec![name("task.a"), name("task.b")],
            }
        );
    }
}

mod the_first_touch_of_a_file {
    use super::*;

    const FILE: &str = "src/shipping/parcel-weight.utils.ts";
    const SOURCE: &str = "export const one = 1;\nexport const two = 2;\nexport const three = 3;\n";

    fn names(found: &[BoundRecord]) -> Vec<&str> {
        found.iter().map(|record| record.name.as_str()).collect()
    }

    fn touched(notebook: &Notebook, code: &MemoryTree, path: &str) -> anb_core::context::Touch {
        touch(notebook, code, path, &nothing_delivered()).expect("the tree answers")
    }

    #[test]
    fn returns_rules_before_decisions_and_the_most_specific_binding_first() {
        let notebook = load(&[
            (
                "decisions/decision.payment-authorized-before-packing.md",
                bound("Payment is authorized before packing", FILE),
            ),
            (
                "rules/decision.parcels-are-weighed.md",
                bound("Parcels are weighed", "src/shipping/**"),
            ),
            (
                "rules/decision.shipping-follows-parcel-weight.md",
                bound("Shipping follows what the parcel weighs", FILE),
            ),
            (
                "rules/decision.typescript-is-strict.md",
                bound("TypeScript is strict", "\"*.ts\""),
            ),
        ]);
        let found = touched(&notebook, &tree(&[(FILE, SOURCE)]), FILE);
        assert_eq!(
            names(&found.records),
            [
                "decision.shipping-follows-parcel-weight",
                "decision.parcels-are-weighed",
                "decision.typescript-is-strict",
                "decision.payment-authorized-before-packing",
            ]
        );
    }

    #[test]
    fn returns_a_binding_to_lines_of_the_file_before_a_pattern() {
        let checksum = anb_core::binding::checksum(
            SOURCE.as_bytes(),
            anb_core::binding::Lines::new(1, 2).expect("a range"),
        )
        .expect("the lines exist");
        let notebook = load(&[
            (
                "decisions/decision.a-pattern.md",
                bound("A decision on the file", FILE),
            ),
            (
                "decisions/decision.b-lines.md",
                bound(
                    "A decision on two lines",
                    &format!("path: {FILE}#L1-L2\n    checksum: {checksum}"),
                ),
            ),
        ]);
        let found = touched(&notebook, &tree(&[(FILE, SOURCE)]), FILE);
        assert_eq!(
            names(&found.records),
            ["decision.b-lines", "decision.a-pattern"]
        );
    }

    #[test]
    fn counts_the_notes_bound_to_the_file_without_returning_them() {
        let notebook = load(&[
            (
                "notes/note.parcel-scale.md",
                bound("The parcel scale", FILE),
            ),
            (
                "notes/note.weight-rounding.md",
                bound("Weight is rounded", "src/shipping/**"),
            ),
            (
                "decisions/decision.payment-authorized-before-packing.md",
                bound("Payment is authorized before packing", FILE),
            ),
        ]);
        let found = touched(&notebook, &tree(&[(FILE, SOURCE)]), FILE);
        assert_eq!(
            names(&found.records),
            ["decision.payment-authorized-before-packing"]
        );
        assert_eq!(found.notes, 2);
    }

    #[test]
    fn leaves_out_a_rule_whose_pattern_matches_no_file() {
        let gone = "src/catalog/price-list.service.ts";
        let notebook = load(&[(
            "rules/decision.price-change-leaves-placed-orders.md",
            bound("A price changed in the catalog leaves the totals", gone),
        )]);
        let found = touched(&notebook, &tree(&[(FILE, SOURCE)]), gone);
        assert_eq!(found.records, []);
    }

    #[test]
    fn returns_a_decision_whose_file_is_gone_and_says_so() {
        let gone = "src/catalog/price-list.service.ts";
        let notebook = load(&[(
            "decisions/decision.price-change-leaves-placed-orders.md",
            bound("A price changed in the catalog leaves the totals", gone),
        )]);
        let found = touched(&notebook, &tree(&[(FILE, SOURCE)]), gone);
        assert_eq!(
            found
                .records
                .iter()
                .map(|record| (record.name.as_str(), record.status))
                .collect::<Vec<_>>(),
            [(
                "decision.price-change-leaves-placed-orders",
                BindingStatus::Deleted
            )]
        );
    }

    #[test]
    fn says_that_the_bound_lines_have_changed() {
        let checksum = anb_core::binding::checksum(
            SOURCE.as_bytes(),
            anb_core::binding::Lines::new(1, 2).expect("a range"),
        )
        .expect("the lines exist");
        let notebook = load(&[(
            "decisions/decision.git-answers-in-two-seconds.md",
            bound(
                "A git call that does not answer in two seconds is abandoned",
                &format!("path: {FILE}#L1-L2\n    checksum: {checksum}"),
            ),
        )]);
        let changed = "export const one = 10;\nexport const two = 20;\nexport const three = 3;\n";
        let found = touched(&notebook, &tree(&[(FILE, changed)]), FILE);
        assert_eq!(
            found
                .records
                .iter()
                .map(|record| record.status)
                .collect::<Vec<_>>(),
            [BindingStatus::Modified]
        );
    }

    #[test]
    fn says_that_the_bound_lines_have_moved_to_another_file() {
        let checksum = anb_core::binding::checksum(
            SOURCE.as_bytes(),
            anb_core::binding::Lines::new(1, 2).expect("a range"),
        )
        .expect("the lines exist");
        let notebook = load(&[(
            "decisions/decision.constants.md",
            bound(
                "The constants are exported",
                &format!("path: {FILE}#L1-L2\n    checksum: {checksum}"),
            ),
        )]);
        let code = tree(&[(FILE, "export {};\n"), ("libs/constants.ts", SOURCE)]);
        let found = touched(&notebook, &code, FILE);
        assert_eq!(
            found
                .records
                .iter()
                .map(|record| (record.record_type, record.status))
                .collect::<Vec<_>>(),
            [(Type::Decision, BindingStatus::Moved)]
        );
    }

    #[test]
    fn does_not_return_a_record_already_delivered() {
        let notebook = load(&[
            (
                "rules/decision.shipping-follows-parcel-weight.md",
                bound("Shipping follows what the parcel weighs", FILE),
            ),
            (
                "decisions/decision.payment-authorized-before-packing.md",
                bound("Payment is authorized before packing", FILE),
            ),
        ]);
        let delivered = BTreeSet::from([name("decision.shipping-follows-parcel-weight")]);
        let found =
            touch(&notebook, &tree(&[(FILE, SOURCE)]), FILE, &delivered).expect("the tree answers");
        assert_eq!(
            names(&found.records),
            ["decision.payment-authorized-before-packing"]
        );
    }
}

mod the_records_of_a_directory {
    use super::*;

    const DIRECTORY: &str = "src/billing";
    const SERVICE: &str = "src/billing/credits.service.ts";
    const SOURCE: &str = "export const one = 1;\nexport const two = 2;\n";

    fn found(notebook: &Notebook, code: &MemoryTree) -> Vec<(String, BindingStatus)> {
        touch(notebook, code, DIRECTORY, &nothing_delivered())
            .expect("the tree answers")
            .records
            .into_iter()
            .map(|record| (record.name.to_string(), record.status))
            .collect()
    }

    /// The item that binds a record to the two lines of `SOURCE` in `file`.
    fn both_lines_of(file: &str) -> String {
        let checksum = anb_core::binding::checksum(
            SOURCE.as_bytes(),
            anb_core::binding::Lines::new(1, 2).expect("a range"),
        )
        .expect("the lines exist");
        format!("path: {file}#L1-L2\n    checksum: {checksum}")
    }

    #[test]
    fn include_a_decision_bound_to_lines_of_a_file_under_it() {
        let notebook = load(&[(
            "decisions/decision.credits-are-charged-after-the-turn.md",
            bound(
                "Credits are charged after the turn",
                &both_lines_of(SERVICE),
            ),
        )]);
        assert_eq!(
            found(&notebook, &tree(&[(SERVICE, SOURCE)])),
            [(
                "decision.credits-are-charged-after-the-turn".to_owned(),
                BindingStatus::Unchanged
            )]
        );
    }

    #[test]
    fn include_a_rule_whose_pattern_matches_a_file_under_it_and_leave_out_one_that_matches_none() {
        let notebook = load(&[
            (
                "rules/rule.services-stay-thin.md",
                bound("Services stay thin", "\"src/**/*.service.ts\""),
            ),
            (
                "rules/rule.a-spec-guards-one-behaviour.md",
                bound("A spec guards one behaviour", "\"src/**/*.spec.ts\""),
            ),
        ]);
        let code = tree(&[(SERVICE, SOURCE), ("src/shipping/parcel.spec.ts", SOURCE)]);
        assert_eq!(
            found(&notebook, &code),
            [(
                "rule.services-stay-thin".to_owned(),
                BindingStatus::Unchanged
            )]
        );
    }

    #[test]
    fn leave_out_a_record_bound_in_a_directory_whose_name_only_begins_the_same() {
        let beside = "src/billing-reports/monthly.ts";
        let notebook = load(&[(
            "decisions/decision.reports-are-built-monthly.md",
            bound("Reports are built monthly", &both_lines_of(beside)),
        )]);
        let code = tree(&[(SERVICE, SOURCE), (beside, SOURCE)]);
        assert_eq!(found(&notebook, &code), []);
    }

    #[test]
    fn include_a_decision_bound_to_a_file_under_it_that_is_gone_and_say_so() {
        let notebook = load(&[(
            "decisions/decision.quota-is-reserved-up-front.md",
            bound("Quota is reserved up front", "src/billing/quota.ts"),
        )]);
        assert_eq!(
            found(&notebook, &tree(&[(SERVICE, SOURCE)])),
            [(
                "decision.quota-is-reserved-up-front".to_owned(),
                BindingStatus::Deleted
            )]
        );
    }
}

/// The prompt rule on vectors: a notebook, a message, and the names it
/// returns in order.
mod the_prompt_rule {
    use super::*;

    /// More than three records carry each of the, and, are and decision, so
    /// in a notebook of eight those words are common. The rule without paths
    /// shares four words with the first message and is no candidate.
    fn shop() -> Vec<(&'static str, String)> {
        vec![
            (
                "decisions/decision.shipping-follows-parcel-weight.md",
                record(
                    "Shipping follows what the parcel weighs, anchored at the standard box",
                    "2026-10-01",
                    "",
                    "",
                ),
            ),
            (
                "decisions/decision.payment-authorized-before-packing.md",
                record(
                    "\"Payment is authorized before packing and captured afterwards; the first release accepts a failed capture\"",
                    "2026-11-01",
                    "",
                    "",
                ),
            ),
            (
                "rules/decision.price-change-leaves-placed-orders.md",
                bound(
                    "A price changed in the catalog leaves the totals of placed orders as they were",
                    "src/catalog/price-list.service.ts",
                ),
            ),
            (
                "rules/decision.payment-captured-after-packing.md",
                titled("Payment is captured after the packing"),
            ),
            (
                "notes/note.cart-history-panel.md",
                titled("The cart history panel and its prices are paged"),
            ),
            (
                "notes/note.order-export.md",
                titled("The order export and the price snapshot are separate"),
            ),
            (
                "notes/note.cart-prices.md",
                titled("Prices and the cart sidebar are cached during checkout"),
            ),
            (
                "tasks/task.cart-price-limits.md",
                titled("The cart and price limits are raised"),
            ),
        ]
    }

    fn matched(files: &[(&str, String)], message: &str, config: &Config) -> Vec<String> {
        prompt(&load(files), message, &nothing_delivered(), config)
            .into_iter()
            .map(|Titled { name, .. }| name.to_string())
            .collect()
    }

    #[test]
    fn a_question_on_payment_and_parcels_names_the_two_decisions_the_rarer_words_first() {
        assert_eq!(
            matched(
                &shop(),
                "is the payment captured before or after packing, and does the parcel weight follow the standard box",
                &Config::default(),
            ),
            [
                "decision.shipping-follows-parcel-weight",
                "decision.payment-authorized-before-packing",
            ]
        );
    }

    #[test]
    fn a_message_in_another_language_matches_through_the_words_it_shares() {
        assert_eq!(
            matched(
                &shop(),
                "Wie wirkt sich eine Preisänderung auf bereits aufgegebene Bestellungen aus (price change, placed orders)",
                &Config::default(),
            ),
            ["decision.price-change-leaves-placed-orders"]
        );
    }

    #[test]
    fn the_same_message_without_the_shared_words_matches_nothing() {
        assert_eq!(
            matched(
                &shop(),
                "Wie wirkt sich eine Preisänderung auf bereits aufgegebene Bestellungen aus",
                &Config::default(),
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn one_shared_word_is_not_a_match() {
        assert_eq!(
            matched(
                &shop(),
                "the parcel is chosen per message",
                &Config::default()
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn at_most_prompt_max_records_are_returned() {
        assert_eq!(
            matched(
                &shop(),
                "is the payment captured before or after packing, and does the parcel weight follow the standard box",
                &config(&[("prompt.max-records", Value::Integer(1))]),
            ),
            ["decision.shipping-follows-parcel-weight"]
        );
    }

    #[test]
    fn a_record_already_delivered_is_skipped() {
        let delivered = BTreeSet::from([name("decision.shipping-follows-parcel-weight")]);
        let found: Vec<String> = prompt(
            &load(&shop()),
            "is the payment captured before or after packing, and does the parcel weight follow the standard box",
            &delivered,
            &Config::default(),
        )
        .into_iter()
        .map(|Titled { name, .. }| name.to_string())
        .collect();
        assert_eq!(found, ["decision.payment-authorized-before-packing"]);
    }

    #[test]
    fn a_record_already_delivered_leaves_its_place_under_the_limit_to_the_next() {
        let delivered = BTreeSet::from([name("decision.shipping-follows-parcel-weight")]);
        let found: Vec<String> = prompt(
            &load(&shop()),
            "is the payment captured before or after packing, and does the parcel weight follow the standard box",
            &delivered,
            &config(&[("prompt.max-records", Value::Integer(1))]),
        )
        .into_iter()
        .map(|Titled { name, .. }| name.to_string())
        .collect();
        assert_eq!(found, ["decision.payment-authorized-before-packing"]);
    }

    #[test]
    fn an_archived_record_is_never_returned() {
        let files = vec![
            (
                "archive/decisions/decision.carriers-fall-back-by-price.md",
                titled("The carriers fall back by price"),
            ),
            (
                "local/decisions/decision.carriers-fall-back-by-speed.md",
                titled("The carriers fall back by speed"),
            ),
        ];
        assert_eq!(
            matched(
                &files,
                "how do the carriers fall back, by price or by speed",
                &Config::default()
            ),
            ["decision.carriers-fall-back-by-speed"]
        );
    }

    #[test]
    fn a_word_that_more_than_three_records_carry_is_common_and_ignored_the_archive_counted() {
        let mut files: Vec<(String, String)> = (0..3)
            .map(|index| {
                (
                    format!("archive/notes/note.carrier-case-{index}.md"),
                    titled(&format!("The carriers fall back in case {index}")),
                )
            })
            .collect();
        files.push((
            "decisions/decision.carriers-fall-back-by-speed.md".to_owned(),
            titled("The carriers fall back by speed"),
        ));
        let files: Vec<(&str, String)> = files
            .iter()
            .map(|(path, text)| (path.as_str(), text.clone()))
            .collect();
        assert_eq!(
            matched(
                &files,
                "how do the carriers fall back, by speed",
                &Config::default()
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn records_matched_by_as_many_words_of_the_same_rarity_come_newest_first() {
        let files = vec![
            (
                "decisions/decision.cache-a-tenant.md",
                record("Cache keys hold the tenant", "2026-10-01", "", ""),
            ),
            (
                "decisions/decision.cache-b-region.md",
                record("Cache keys hold the region", "2026-11-01", "", ""),
            ),
        ];
        assert_eq!(
            matched(&files, "which cache keys exist", &Config::default()),
            ["decision.cache-b-region", "decision.cache-a-tenant"]
        );
    }

    #[test]
    fn the_vocabulary_counts_for_each_record_the_words_a_message_shares_with_it_and_the_words_it_has()
     {
        let files = vec![
            (
                "decisions/decision.refunds-go-to-the-card.md",
                titled("Refunds go to the card that paid"),
            ),
            (
                "notes/note.webhooks-retry-for-a-day.md",
                titled("Payment webhooks are retried for a day"),
            ),
        ];
        let notebook = load(&files);
        let found: Vec<(String, usize, usize)> = Vocabulary::of(&notebook)
            .matches("do webhooks retry refunds")
            .into_iter()
            .map(|found| (found.record.name.to_string(), found.shared, found.words))
            .collect();
        assert_eq!(
            found,
            [
                ("note.webhooks-retry-for-a-day".to_owned(), 2, 8),
                ("decision.refunds-go-to-the-card".to_owned(), 1, 6),
            ]
        );
    }
}
