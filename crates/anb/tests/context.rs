//! The texts a session is told, worded from the Core's facts: the samples
//! of the format, character for character.

use anb::catalog;
use anb_core::MemoryStorage;
use anb_core::binding::{Lines, checksum};
use anb_core::config::Config;
use anb_core::context::{self, CurrentTask, Session, SessionTask};
use anb_core::message::Titled;
use anb_core::notebook::Notebook;
use anb_core::record::Name;
use anb_core::tree::MemoryTree;
use std::collections::BTreeSet;

const DIRECTORY: &str = ".agent-notebook";

/// Eleven rules without paths, as their records name them.
const RULES: [(&str, &str); 11] = [
    (
        "decision.a-cart-expires-after-a-day",
        "A cart expires after a day without a visit",
    ),
    (
        "decision.a-coupon-applies-once",
        "A coupon applies once per order, whatever the cart holds",
    ),
    (
        "decision.a-price-is-stored-in-cents",
        "A price is stored in cents",
    ),
    (
        "decision.a-refund-goes-to-the-paying-card",
        "A refund goes back to the card that paid",
    ),
    (
        "decision.carriers-are-chosen-by-weight",
        "The carrier is chosen by the parcel's weight, and the cheapest one wins a tie",
    ),
    (
        "decision.each-service-owns-its-tables",
        "A new service is one module that owns its tables",
    ),
    (
        "decision.every-sale-gets-an-end-date",
        "Every sale gets its end date when it is announced",
    ),
    (
        "decision.no-emails-without-consent",
        "Do not send a marketing email without the customer's consent",
    ),
    (
        "decision.no-stock-held-for-unpaid-carts",
        "No stock is held for a cart that is not paid",
    ),
    (
        "decision.one-test-file-per-module",
        "Test a module in the one test file that carries its name",
    ),
    (
        "decision.ship-only-paid-orders",
        "Never ship an order before its payment is captured",
    ),
];

const TASK_NAME: &str = "task.cart-stock-warning-follows-the-current-warehouse";

/// The task of the samples. Its link to a decision that is not in the
/// notebook is the one error the check finds.
const TASK: &str = "---
title: The cart stock warning follows the current warehouse alone
author: Bob Carter
agent: claude-code
assignee: Bob Carter
created: 2026-11-12
branch: fix/cart-stock-warning-for-the-current-warehouse
tags: stock, warehouse
links:
  - decision.stock-alert-is-per-warehouse
---
The cart's low-stock warning still speaks for a sum.

- [x] isStockWarningReached judges one warehouse
- [x] the controller's cart view answers for the current warehouse
- [ ] the order view keeps the summed rule, and its test says so

- 2026-11-12 Bob Carter/claude-code: Built on the fix branch off main. Tests state the auto case and the nearest-warehouse-over-chosen case. Uncommitted pending the developer's word.
- 2026-11-12 Bob Carter/claude-code: Committed as 'fix(cart): read the low-stock warning from the warehouse that ships' on fix/cart-stock-warning-for-the-current-warehouse, rebased on main; pull request #128 open against main with reviewers, the link pinned on the ticket.
";

fn rule(title: &str, extra: &str) -> String {
    format!("---\ntitle: \"{title}\"\nauthor: Alice Baker\ncreated: 2026-09-08\n{extra}---\n")
}

fn rule_files() -> Vec<(String, String)> {
    RULES
        .iter()
        .map(|(name, title)| (format!("rules/{name}.md"), rule(title, "")))
        .collect()
}

fn load(files: Vec<(String, String)>) -> Notebook {
    Notebook::load(&MemoryStorage::from_files(files), DIRECTORY).expect("the storage answers")
}

fn session_text(files: Vec<(String, String)>, current: &CurrentTask) -> String {
    let notebook = load(files);
    let session = context::session(
        &notebook,
        None,
        &MemoryTree::new(),
        current,
        Some("Bob Carter"),
        &Config::default(),
    )
    .expect("the tree answers");
    text(&catalog::session_start(&session, DIRECTORY, None))
}

fn text(lines: &[String]) -> String {
    lines
        .iter()
        .flat_map(|line| [line.as_str(), "\n"])
        .collect()
}

mod the_session_start_text {
    use super::*;

    #[test]
    fn with_the_current_task_and_one_error_is_the_sample() {
        let mut files = rule_files();
        files.push((format!("tasks/{TASK_NAME}.md"), TASK.to_owned()));
        let current = CurrentTask::One(Name::parse(TASK_NAME).unwrap());
        assert_eq!(
            session_text(files, &current),
            "agent-notebook: the current task is task.cart-stock-warning-follows-the-current-warehouse
  Title: The cart stock warning follows the current warehouse alone
  Next step (3 of 3): the order view keeps the summed rule, and its test says so
  Last log entry (2026-11-12, Bob Carter/claude-code): Committed as 'fix(cart): read the low-stock warning from the warehouse that ships' on fix/cart-stock-warning-for-the-current-warehouse, rebased on main; pull request #128 open against main with reviewers, the link pinned on the ticket.
  File: .agent-notebook/tasks/task.cart-stock-warning-follows-the-current-warehouse.md

Rules of this repository (11). Each is a file in .agent-notebook/rules/ that gives its reason.
  A cart expires after a day without a visit
  A coupon applies once per order, whatever the cart holds
  A price is stored in cents
  A refund goes back to the card that paid
  The carrier is chosen by the parcel's weight, and the cheapest one wins a tie
  A new service is one module that owns its tables
  Every sale gets its end date when it is announced
  Do not send a marketing email without the customer's consent
  No stock is held for a cart that is not paid
  Test a module in the one test file that carries its name
  Never ship an order before its payment is captured

Check: 1 error. Run `anb check`.
"
        );
    }

    #[test]
    fn without_a_task_and_with_a_clean_check_is_the_sample() {
        assert_eq!(
            session_text(rule_files(), &CurrentTask::None),
            "agent-notebook: no current task

Rules of this repository (11). Each is a file in .agent-notebook/rules/ that gives its reason.
  A cart expires after a day without a visit
  A coupon applies once per order, whatever the cart holds
  A price is stored in cents
  A refund goes back to the card that paid
  The carrier is chosen by the parcel's weight, and the cheapest one wins a tie
  A new service is one module that owns its tables
  Every sale gets its end date when it is announced
  Do not send a marketing email without the customer's consent
  No stock is held for a cart that is not paid
  Test a module in the one test file that carries its name
  Never ship an order before its payment is captured
"
        );
    }

    #[test]
    fn prints_the_rule_lines_in_as_many_characters_as_the_check_holds_to_the_limit() {
        let session = Session {
            task: SessionTask::None,
            rules: RULES.iter().map(|(_, title)| (*title).to_owned()).collect(),
            local: Vec::new(),
            global: Vec::new(),
            older_format: Vec::new(),
            errors: None,
        };
        let lines = catalog::session_start(&session, DIRECTORY, None);
        let printed: usize = lines[3..].iter().map(|line| line.chars().count() + 1).sum();
        assert_eq!(printed, 581);
        assert_eq!(
            printed,
            context::rule_lines_size(RULES.iter().map(|(_, title)| *title))
        );
    }

    #[test]
    fn names_the_tasks_when_several_open_tasks_name_the_branch() {
        let current = CurrentTask::Several {
            branch: "fix/low-stock-warning".to_owned(),
            tasks: vec![
                Name::parse("task.a").unwrap(),
                Name::parse("task.b").unwrap(),
            ],
        };
        assert_eq!(
            session_text(Vec::new(), &current),
            "agent-notebook: two tasks name this branch, task.a and task.b; `anb start <name>` chooses\n"
        );
    }

    #[test]
    fn lists_this_machine_s_rules_under_their_own_heading() {
        let session = Session {
            task: SessionTask::None,
            rules: Vec::new(),
            local: Vec::new(),
            global: vec!["Never push without a green test run".to_owned()],
            older_format: Vec::new(),
            errors: None,
        };
        assert_eq!(
            text(&catalog::session_start(&session, DIRECTORY, None)),
            "agent-notebook: no current task

Your rules (1), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Never push without a green test run
"
        );
    }
}

mod the_first_touch_text {
    use super::*;

    const FILE: &str = "src/shipping/parcel-weight.utils.ts";

    #[test]
    fn of_a_rule_and_a_decision_bound_to_the_file_is_the_sample() {
        let notebook = load(vec![
            (
                "rules/decision.shipping-follows-parcel-weight.md".to_owned(),
                rule(
                    "Shipping follows what the parcel weighs, anchored at the standard box",
                    &format!("paths:\n  - {FILE}\n"),
                ),
            ),
            (
                "decisions/decision.payment-authorized-before-packing.md".to_owned(),
                rule(
                    "Payment is authorized before packing and captured afterwards; the first release accepts a failed capture",
                    "paths:\n  - src/shipping/**\n",
                ),
            ),
        ]);
        let code = MemoryTree::from_files([(FILE, b"export const weight = 1;\n".to_vec())]);
        let touch = context::touch(&notebook, &code, FILE, &BTreeSet::new()).unwrap();
        assert_eq!(
            text(&catalog::first_touch(&touch)),
            "agent-notebook: 2 records are bound to src/shipping/parcel-weight.utils.ts
  rule      decision.shipping-follows-parcel-weight: Shipping follows what the parcel weighs, anchored at the standard box
  decision  decision.payment-authorized-before-packing: Payment is authorized before packing and captured afterwards; the first release accepts a failed capture
Read them before you change or explain what they describe: .agent-notebook/rules/decision.shipping-follows-parcel-weight.md, .agent-notebook/decisions/decision.payment-authorized-before-packing.md
"
        );
    }

    #[test]
    fn of_a_decision_whose_lines_changed_says_so_under_it() {
        let git_rs = "crates/anb/src/git.rs";
        let before = "fn deadline() -> Duration {\n    Duration::from_secs(2)\n}\n";
        let bound = checksum(before.as_bytes(), Lines::new(1, 3).unwrap()).unwrap();
        let notebook = load(vec![(
            "decisions/decision.git-answers-in-two-seconds.md".to_owned(),
            rule(
                "A git call that does not answer in two seconds is abandoned",
                &format!("paths:\n  - path: {git_rs}#L1-L3\n    checksum: {bound}\n"),
            ),
        )]);
        let code = MemoryTree::from_files([(
            git_rs,
            before.replace("from_secs(2)", "from_secs(5)").into_bytes(),
        )]);
        let touch = context::touch(&notebook, &code, git_rs, &BTreeSet::new()).unwrap();
        assert_eq!(
            catalog::first_touch(&touch)[2],
            "    Its lines in crates/anb/src/git.rs have changed since it was written. Read it as history until it is bound again."
        );
    }
}

mod the_prompt_text {
    use super::*;

    fn titled(name: &str, title: &str) -> Titled {
        Titled {
            name: Name::parse(name).unwrap(),
            title: title.to_owned(),
        }
    }

    #[test]
    fn of_two_records_is_the_sample() {
        let records = [
            titled(
                "decision.shipping-follows-parcel-weight",
                "Shipping follows what the parcel weighs, anchored at the standard box",
            ),
            titled(
                "decision.payment-authorized-before-packing",
                "Payment is authorized before packing and captured afterwards; the first release accepts a failed capture",
            ),
        ];
        assert_eq!(
            text(&catalog::prompt(&records)),
            "agent-notebook: 2 records match this message
  decision.shipping-follows-parcel-weight: Shipping follows what the parcel weighs, anchored at the standard box
  decision.payment-authorized-before-packing: Payment is authorized before packing and captured afterwards; the first release accepts a failed capture
`anb show <name>` prints a record.
"
        );
    }

    #[test]
    fn of_one_record_is_the_sample() {
        let records = [titled(
            "decision.price-change-leaves-placed-orders",
            "A price changed in the catalog leaves the totals of placed orders as they were",
        )];
        assert_eq!(
            text(&catalog::prompt(&records)),
            "agent-notebook: 1 record matches this message
  decision.price-change-leaves-placed-orders: A price changed in the catalog leaves the totals of placed orders as they were
`anb show <name>` prints a record.
"
        );
    }

    #[test]
    fn of_no_record_is_nothing() {
        assert_eq!(catalog::prompt(&[]), Vec::<String>::new());
    }
}
