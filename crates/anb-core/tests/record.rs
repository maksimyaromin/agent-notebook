//! A format 2 record read from its file and printed back.

use anb_core::binding::Item;
use anb_core::message::{Form, Message, Span};
use anb_core::record::{Name, Record};

fn name(text: &str) -> Name {
    Name::parse(text).expect("a valid name")
}

fn record(record_name: &str, text: &str) -> Record {
    Record::parse(name(record_name), text).expect("the record parses")
}

const RULE_FOR_EVERY_SESSION: &str = "\
---
title: Never ship an order before its payment is captured
author: Maksim Yaromin
agent: claude-code
created: 2026-09-08
tags: payments, shipping
links:
  - docs/payments.md
  - docs/shipping.md
---
An order leaves the warehouse only after its payment is captured. An authorized payment is not enough.

Why: an authorization can still be declined at capture, and a parcel that has left cannot be called back.
";

const RULE_FOR_ONE_FILE: &str = "\
---
title: A price changed in the catalog leaves the totals of placed orders as they were
author: Bob Carter
created: 2026-10-26
tags: shipping
paths:
  - src/catalog/price-list.service.ts
links:
  - decision.order-snapshot-origins
  - docs/order-model.md
---
A price the shop owner changes, one item or the whole catalog, applies from the next order on. The frozen total of an order already placed stays as it was.

Why: shops that keep prices this way make a change apply to every order from then on, not to the ones already placed.
";

const DECISION_BOUND_TO_LINES: &str = "\
---
title: A git call that does not answer in two seconds is abandoned
author: Maksim Yaromin
agent: claude-code
created: 2026-12-03
task: task.check-asks-git-for-renames
paths:
  - path: crates/anb/src/git.rs#L29-L35
    checksum: 0e574e0c0e6a14d3
---
Every git subprocess runs under one deadline of two seconds and is polled every two milliseconds. A call that misses the deadline is killed and counts as no answer.

Why: git reads a local disk, so a slow answer means a wedged process. A session hook must never hang on it.
";

const NOTE: &str = "\
---
title: Guest checkout option
author: Bob Carter
created: 2026-11-03
tags: checkout-flow, domain-model, term
---
Checkout has three layers: the guest checkout, the account checkout and the business checkout. An option with the guest switch on belongs to the guest checkout and applies to every order.
";

const TASK: &str = "\
---
title: The cart stock warning follows the current warehouse alone
author: Bob Carter
agent: claude-code
assignee: Bob Carter
created: 2026-11-12
branch: fix/cart-stock-warning-for-the-current-warehouse
tags: stock, warehouse
priority: 2
links:
  - decision.stock-alert-is-per-warehouse
  - https://tracker.example.com/shop/issues/4821
  - src/inventory/warehouse-stock.controller.ts
---
The cart's low-stock warning still speaks for a sum. The shop owner settled the correction on 10 November 2026: the cart warning is per current warehouse, also when the preferred warehouse is \"auto\".

Done when the cart view warns exactly when the current warehouse's own stock is at ten items or fewer.

- [x] isStockWarningReached judges one warehouse
- [x] the controller's cart view answers for the current warehouse
- [ ] the order view keeps the summed rule, and its test says so

- 2026-11-12 Bob Carter/claude-code: Built on the fix branch off main. Tests state the auto case and the nearest-warehouse-over-chosen case. Uncommitted pending the developer's word.
- 2026-11-12 Bob Carter/claude-code: Committed, rebased on main; pull request #128 open against main with reviewers.
";

const SAMPLES: [(&str, &str); 5] = [
    ("decision.ship-only-paid-orders", RULE_FOR_EVERY_SESSION),
    (
        "decision.price-change-leaves-placed-orders",
        RULE_FOR_ONE_FILE,
    ),
    (
        "decision.git-answers-in-two-seconds",
        DECISION_BOUND_TO_LINES,
    ),
    ("note.guest-checkout-option", NOTE),
    ("task.cart-stock-warning-follows-the-current-warehouse", TASK),
];

#[test]
fn a_rule_for_every_session_reads_its_built_in_fields() {
    let rule = record("decision.ship-only-paid-orders", RULE_FOR_EVERY_SESSION);
    assert_eq!(
        rule.title(),
        "Never ship an order before its payment is captured"
    );
    assert_eq!(rule.author(), "Maksim Yaromin");
    assert_eq!(rule.agent(), Some("claude-code"));
    assert_eq!(rule.created(), "2026-09-08");
    assert_eq!(rule.tags(), ["payments", "shipping"]);
    let links: Vec<&str> = rule.links().iter().map(|(link, _)| *link).collect();
    assert_eq!(
        links,
        [
            "docs/payments.md",
            "docs/shipping.md"
        ]
    );
    assert!(rule.paths().is_empty());
    assert!(rule.body().starts_with("Write the code, then stop."));
}

#[test]
fn a_decision_bound_to_lines_reads_its_binding_as_a_mapping_of_path_and_checksum() {
    let decision = record(
        "decision.git-answers-in-two-seconds",
        DECISION_BOUND_TO_LINES,
    );
    assert_eq!(
        decision.task(),
        Some(name("task.check-asks-git-for-renames"))
    );
    let items: Vec<&Item> = decision.paths().iter().map(|(item, _)| item).collect();
    assert_eq!(
        items,
        [&Item::Mapping(vec![
            (
                "path".to_owned(),
                "crates/anb/src/git.rs#L29-L35".to_owned()
            ),
            ("checksum".to_owned(), "0e574e0c0e6a14d3".to_owned()),
        ])]
    );
}

#[test]
fn a_rule_for_one_file_reads_its_pattern_as_a_bare_string() {
    let rule = record(
        "decision.price-change-leaves-placed-orders",
        RULE_FOR_ONE_FILE,
    );
    let items: Vec<&Item> = rule.paths().iter().map(|(item, _)| item).collect();
    assert_eq!(
        items,
        [&Item::String(
            "src/catalog/price-list.service.ts".to_owned()
        )]
    );
    assert_eq!(rule.links()[0].0, "decision.order-snapshot-origins");
}

#[test]
fn a_task_reads_its_assignee_branch_and_declared_field() {
    let task = record("task.cart-stock-warning-follows-the-current-warehouse", TASK);
    assert_eq!(task.assignee(), Some("Bob Carter"));
    assert_eq!(
        task.branch(),
        Some("fix/cart-stock-warning-for-the-current-warehouse")
    );
    assert_eq!(task.declared_fields(), [("priority", "2")]);
    assert_eq!(task.agent(), Some("claude-code"));
}

#[test]
fn a_note_without_optional_fields_reads_them_as_absent() {
    let note = record("note.guest-checkout-option", NOTE);
    assert_eq!(note.agent(), None);
    assert_eq!(note.task(), None);
    assert_eq!(note.supersedes(), None);
    assert_eq!(
        note.tags(),
        ["checkout-flow", "domain-model", "term"]
    );
    assert!(note.links().is_empty());
    assert!(note.declared_fields().is_empty());
}

#[test]
fn every_sample_record_prints_back_to_its_own_text() {
    for (record_name, text) in SAMPLES {
        assert_eq!(record(record_name, text).print(), text, "{record_name}");
    }
}

#[test]
fn a_record_with_crlf_line_endings_prints_back_to_its_own_text() {
    let text = NOTE.replace('\n', "\r\n");
    assert_eq!(record("note.guest-checkout-option", &text).print(), text);
}

/// The file the notebook read every record of these tests from.
const FILE: &str = ".agent-notebook/notes/note.example.md";

fn problems(record_name: &str, text: &str) -> Vec<Message> {
    match Record::parse(name(record_name), text) {
        Ok(_) => panic!("the record parsed"),
        Err(unplaced) => unplaced.place(FILE),
    }
}

fn span(line: usize, column: usize, length: usize) -> Span {
    Span {
        file: FILE.to_owned(),
        line,
        column,
        length,
    }
}

fn note(fields: &str) -> String {
    format!("---\n{fields}---\nThe body.\n")
}

const WELL_FORMED: &str =
    "title: Guest checkout option\nauthor: Bob Carter\ncreated: 2026-11-03\n";

#[test]
fn a_title_continued_on_a_second_line_is_not_a_field_on_one_line() {
    let text = note(
        "title: The cart stock warning\n  follows the current warehouse\nauthor: Bob Carter\ncreated: 2026-11-12\n",
    );
    assert_eq!(
        problems("note.stock", &text),
        [Message::BadFrontmatter {
            record: name("note.stock"),
            at: span(3, 3, 25),
            form: Form::OneLine
        }]
    );
}

#[test]
fn a_title_whose_quoted_value_holds_a_line_break_is_not_one_line() {
    let text = note(
        "title: \"The cart stock warning\\nfollows the warehouse\"\nauthor: Bob Carter\ncreated: 2026-11-12\n",
    );
    assert_eq!(
        problems("note.stock", &text),
        [Message::BadValue {
            record: name("note.stock"),
            at: span(2, 8, 45),
            field: "title".to_owned(),
            value: "The chat stock warning\nfollows the quota".to_owned(),
            form: Form::OneLine,
            values: Vec::new(),
            settings: None,
        }]
    );
}

#[test]
fn a_built_in_field_spelled_with_a_capital_is_an_unknown_field_near_the_built_in() {
    let text =
        note("Title: Guest checkout option\nauthor: Bob Carter\ncreated: 2026-11-03\n");
    let messages = problems("note.guest-checkout-option", &text);
    assert!(messages.contains(&Message::UnknownField {
        record: name("note.guest-checkout-option"),
        at: span(2, 1, 5),
        field: "Title".to_owned(),
        near: Some("title".to_owned()),
        settings: None,
    }));
}

#[test]
fn a_title_with_a_colon_and_a_space_outside_quotes_is_broken_yaml() {
    let text = note(
        "title: Report: the coupon is per cart\nauthor: Bob Carter\ncreated: 2026-11-03\n",
    );
    assert_eq!(
        problems("note.report", &text),
        [Message::BadFrontmatter {
            record: name("note.report"),
            at: span(2, 8, 29),
            form: Form::Quoted
        }]
    );
}

#[test]
fn a_pattern_that_begins_with_a_star_outside_quotes_is_broken_yaml() {
    let text = note(&format!("{WELL_FORMED}paths:\n  - *.md\n"));
    assert_eq!(
        problems("note.markdown", &text),
        [Message::BadFrontmatter {
            record: name("note.markdown"),
            at: span(6, 5, 4),
            form: Form::Quoted
        }]
    );
}

#[test]
fn a_frontmatter_without_its_closing_line_is_not_a_frontmatter() {
    let text = format!("---\n{WELL_FORMED}The body.\n");
    assert_eq!(
        problems("note.open", &text),
        [Message::BadFrontmatter {
            record: name("note.open"),
            at: span(5, 1, 9),
            form: Form::Field
        }]
    );
}

#[test]
fn a_file_that_does_not_begin_with_three_hyphens_has_no_frontmatter() {
    assert_eq!(
        problems("note.plain", "# A heading\n"),
        [Message::NoFrontmatter {
            record: name("note.plain"),
            file: FILE.to_owned(),
        }]
    );
}

#[test]
fn a_record_without_author_and_created_misses_both_fields() {
    let text = note("title: Guest checkout option\n");
    assert_eq!(
        problems("note.bare", &text),
        [
            Message::MissingField {
                record: name("note.bare"),
                file: FILE.to_owned(),
                field: "author".to_owned()
            },
            Message::MissingField {
                record: name("note.bare"),
                file: FILE.to_owned(),
                field: "created".to_owned()
            },
        ]
    );
}

#[test]
fn a_field_written_twice_is_reported_on_its_second_line() {
    let text = note(&format!("{WELL_FORMED}author: Maksim Yaromin\n"));
    assert_eq!(
        problems("note.twice", &text),
        [Message::BadFrontmatter {
            record: name("note.twice"),
            at: span(5, 1, 6),
            form: Form::UniqueField
        }]
    );
}

#[test]
fn built_in_values_out_of_their_form_are_bad_values() {
    let text = note(
        "title: Guest checkout option\nauthor: Bob Carter\ncreated: 03.11.2026\ntags: Domain Model\ntask: the-cart-task\n",
    );
    let record_name = name("note.forms");
    assert_eq!(
        problems("note.forms", &text),
        [
            Message::BadValue {
                record: record_name.clone(),
                at: span(4, 10, 10),
                field: "created".to_owned(),
                value: "03.11.2026".to_owned(),
                form: Form::Date,
                values: Vec::new(),
                settings: None,
            },
            Message::BadValue {
                record: record_name.clone(),
                at: span(5, 7, 12),
                field: "tags".to_owned(),
                value: "Domain Model".to_owned(),
                form: Form::Tags,
                values: Vec::new(),
                settings: None,
            },
            Message::BadValue {
                record: record_name,
                at: span(6, 7, 14),
                field: "task".to_owned(),
                value: "the-cart-task".to_owned(),
                form: Form::Name,
                values: Vec::new(),
                settings: None,
            },
        ]
    );
}

#[test]
fn a_date_that_no_calendar_has_is_a_bad_value() {
    let text =
        note("title: Guest checkout option\nauthor: Bob Carter\ncreated: 2026-02-30\n");
    assert!(matches!(
        problems("note.date", &text)[..],
        [Message::BadValue {
            form: Form::Date,
            ..
        }]
    ));
}

#[test]
fn list_fields_take_lists_and_other_fields_take_one_value() {
    let text = note(&format!(
        "{WELL_FORMED}agent:\n  - claude-code\npaths: src/main.rs\nlinks:\n  - path: docs/index.md\n"
    ));
    let record_name = name("note.shapes");
    assert_eq!(
        problems("note.shapes", &text),
        [
            Message::BadFrontmatter {
                record: record_name.clone(),
                at: span(6, 5, 11),
                form: Form::OneLine
            },
            Message::BadFrontmatter {
                record: record_name.clone(),
                at: span(7, 8, 11),
                form: Form::List
            },
            Message::BadFrontmatter {
                record: record_name,
                at: span(9, 5, 19),
                form: Form::BareString
            },
        ]
    );
}

#[test]
fn a_name_is_a_type_word_a_dot_and_a_slug() {
    assert!(Name::parse("decision.ship-only-paid-orders").is_ok());
    for bad in [
        "ship-only-paid-orders",
        "decisions.wait",
        "decision.Wait",
        "decision.",
        "decision.wait_before",
        "chore.wait",
    ] {
        assert!(Name::parse(bad).is_err(), "{bad}");
    }
}

fn frontmatter_as_yaml(text: &str) -> yaml_rust2::Yaml {
    let frontmatter = text
        .strip_prefix("---\n")
        .unwrap()
        .split_once("\n---\n")
        .unwrap()
        .0;
    yaml_rust2::YamlLoader::load_from_str(frontmatter)
        .expect("the frontmatter is YAML")
        .remove(0)
}

#[test]
fn setting_the_title_changes_the_title_line_and_no_other_byte() {
    let mut rule = record("decision.ship-only-paid-orders", RULE_FOR_EVERY_SESSION);
    rule.set("title", "Ship an order only once it is paid")
        .unwrap();
    assert_eq!(
        rule.print(),
        RULE_FOR_EVERY_SESSION.replace(
            "title: Never ship an order before its payment is captured",
            "title: Ship an order only once it is paid"
        )
    );
}

#[test]
fn a_value_that_yaml_would_misread_is_written_in_double_quotes() {
    let mut note = record("note.guest-checkout-option", NOTE);
    let title = "Report: the # of coupons is \"per chat\"";
    note.set("title", title).unwrap();
    assert_eq!(
        frontmatter_as_yaml(&note.print())["title"].as_str(),
        Some(title)
    );
    assert_eq!(note.title(), title);
}

#[test]
fn a_field_the_record_lacks_is_added_in_its_place_among_the_built_in_fields() {
    let mut note = record("note.guest-checkout-option", NOTE);
    note.set("agent", "codex").unwrap();
    assert_eq!(
        note.print(),
        NOTE.replace(
            "author: Bob Carter\n",
            "author: Bob Carter\nagent: codex\n"
        )
    );
}

#[test]
fn a_value_out_of_its_field_form_is_refused_and_the_record_is_unchanged() {
    let mut note = record("note.guest-checkout-option", NOTE);
    let refused = note
        .set("created", "3 November 2026")
        .map_err(|unplaced| unplaced.place(FILE));
    assert!(matches!(
        refused.as_ref().map_err(Vec::as_slice),
        Err([Message::BadValue {
            form: Form::Date,
            ..
        }])
    ));
    assert_eq!(note.print(), NOTE);
}

#[test]
fn setting_the_paths_rewrites_the_items_and_no_other_byte() {
    let mut decision = record(
        "decision.git-answers-in-two-seconds",
        DECISION_BOUND_TO_LINES,
    );
    decision
        .set_items(
            "paths",
            &[Item::Mapping(vec![
                (
                    "path".to_owned(),
                    "crates/anb/src/git.rs#L31-L37".to_owned(),
                ),
                ("checksum".to_owned(), "0e574e0c0e6a14d3".to_owned()),
            ])],
        )
        .unwrap();
    assert_eq!(
        decision.print(),
        DECISION_BOUND_TO_LINES.replace("#L29-L35", "#L31-L37")
    );
}

#[test]
fn a_pattern_that_begins_with_a_star_is_written_in_double_quotes() {
    let mut rule = record(
        "decision.price-change-leaves-placed-orders",
        RULE_FOR_ONE_FILE,
    );
    rule.set_items("paths", &[Item::String("*.md".to_owned())])
        .unwrap();
    assert!(rule.print().contains("paths:\n  - \"*.md\"\n"));
    assert_eq!(
        frontmatter_as_yaml(&rule.print())["paths"][0].as_str(),
        Some("*.md")
    );
}

#[test]
fn the_dated_items_at_the_end_of_a_task_are_its_log() {
    let task = record("task.cart-stock-warning-follows-the-current-warehouse", TASK);
    let log = task.log();
    assert_eq!(log.len(), 2);
    assert_eq!(log[1].date, "2026-11-12");
    assert_eq!(log[1].author, "Bob Carter");
    assert_eq!(log[1].agent.as_deref(), Some("claude-code"));
    assert_eq!(
        log[1].text,
        "Committed, rebased on main; pull request #128 open against main with reviewers."
    );
}

#[test]
fn a_log_entry_continues_on_lines_indented_by_two_spaces_and_may_name_no_agent() {
    let text = note(WELL_FORMED)
        + "- 2026-11-13 Maksim Yaromin: Reviewed: the auto case holds.\n  The order view is next.\n";
    let log = record("task.stock", &text).log();
    let entry = &log[0];
    assert_eq!(entry.author, "Maksim Yaromin");
    assert_eq!(entry.agent, None);
    assert_eq!(
        entry.text,
        "Reviewed: the auto case holds.\nThe order view is next."
    );
}

#[test]
fn a_dated_item_followed_by_a_paragraph_is_not_in_the_log() {
    let text =
        note(WELL_FORMED) + "- 2026-11-13 Maksim Yaromin: Reviewed.\n\nA closing paragraph.\n";
    assert!(record("task.stock", &text).log().is_empty());
}

#[test]
fn the_task_list_items_of_a_task_are_its_steps_in_order() {
    let task = record("task.cart-stock-warning-follows-the-current-warehouse", TASK);
    let steps = task.steps();
    let steps: Vec<(bool, &str)> = steps
        .iter()
        .map(|step| (step.done, step.text.as_str()))
        .collect();
    assert_eq!(
        steps,
        [
            (true, "isStockWarningReached judges one warehouse"),
            (
                true,
                "the controller's cart view answers for the current warehouse"
            ),
            (
                false,
                "the order view keeps the summed rule, and its test says so"
            ),
        ]
    );
}

#[test]
fn a_task_list_item_inside_a_fenced_code_block_is_a_quotation_and_no_step() {
    let text = note(WELL_FORMED)
        + "- [x] write the parser\n\n```markdown\n- [ ] an item the parser reads\n```\n\n- [ ] test the parser\n";
    let steps: Vec<String> = record("task.parser", &text)
        .steps()
        .into_iter()
        .map(|step| step.text)
        .collect();
    assert_eq!(steps, ["write the parser", "test the parser"]);
}

#[test]
fn a_fence_indented_under_a_list_item_quotes_its_lines_as_well() {
    let text = note(WELL_FORMED)
        + "- [ ] write the parser, which reads\n\n  ```markdown\n  - [ ] an item\n  ```\n\n- [ ] test the parser\n";
    let steps: Vec<String> = record("task.parser", &text)
        .steps()
        .into_iter()
        .map(|step| step.text)
        .collect();
    assert_eq!(steps, ["write the parser, which reads", "test the parser"]);
}

#[test]
fn a_fence_with_an_info_string_inside_a_fence_does_not_close_it() {
    let text = note(WELL_FORMED)
        + "```markdown\n```rust\n- [ ] still quoted\n```\n- [ ] test the parser\n";
    let steps: Vec<String> = record("task.parser", &text)
        .steps()
        .into_iter()
        .map(|step| step.text)
        .collect();
    assert_eq!(steps, ["test the parser"]);
}

#[test]
fn a_record_without_task_list_items_or_dated_items_has_no_steps_and_no_log() {
    let note = record("note.guest-checkout-option", NOTE);
    assert!(note.steps().is_empty());
    assert!(note.log().is_empty());
}

#[test]
fn the_twenty_ninth_of_february_is_a_date_in_a_leap_year() {
    let text =
        note("title: Guest checkout option\nauthor: Bob Carter\ncreated: 2028-02-29\n");
    assert_eq!(record("note.leap", &text).created(), "2028-02-29");
}

#[test]
fn the_twenty_ninth_of_february_is_a_bad_value_outside_a_leap_year() {
    let text =
        note("title: Guest checkout option\nauthor: Bob Carter\ncreated: 2027-02-29\n");
    assert!(matches!(
        problems("note.leap", &text)[..],
        [Message::BadValue {
            form: Form::Date,
            ..
        }]
    ));
}

#[test]
fn a_declared_field_is_added_after_tags_and_before_paths() {
    let mut rule = record(
        "decision.price-change-leaves-placed-orders",
        RULE_FOR_ONE_FILE,
    );
    rule.set("review-by", "spring").unwrap();
    assert_eq!(
        rule.print(),
        RULE_FOR_ONE_FILE.replace("tags: shipping\n", "tags: shipping\nreview-by: spring\n")
    );
}

#[test]
fn a_title_that_yaml_would_read_as_a_number_a_boolean_or_null_is_written_in_double_quotes() {
    for title in ["00", "true", "null"] {
        let mut note = record("note.guest-checkout-option", NOTE);
        note.set("title", title).unwrap();
        let printed = note.print();
        assert!(
            printed.contains(&format!("title: \"{title}\"\n")),
            "{title}"
        );
        assert_eq!(frontmatter_as_yaml(&printed)["title"].as_str(), Some(title));
        assert_eq!(
            record("note.guest-checkout-option", &printed).title(),
            title
        );
    }
}

#[test]
fn an_item_of_paths_placed_in_its_file_is_the_span_a_diagnostic_underlines() {
    let rule = record(
        "decision.price-change-leaves-placed-orders",
        RULE_FOR_ONE_FILE,
    );
    assert_eq!(rule.paths()[0].1.in_file(FILE), span(7, 5, 45));
}
