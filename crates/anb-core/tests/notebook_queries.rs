//! A notebook loaded from its files: the records it holds, where each is
//! filed, and what the files say about each other.

use anb_core::MemoryStorage;
use anb_core::message::{Message, Span};
use anb_core::notebook::{Notebook, Place, Reference};
use anb_core::record::{Name, Type};
use anb_core::tree::Scope;

const DIRECTORY: &str = ".agent-notebook";

fn name(text: &str) -> Name {
    Name::parse(text).expect("a valid name")
}

/// The text of a valid record with `extra` lines added to its frontmatter
/// and `body` after it.
fn record(extra: &str, body: &str) -> String {
    format!("---\ntitle: A record\nauthor: Alice Baker\ncreated: 2026-12-04\n{extra}---\n{body}")
}

fn load(files: &[(&str, String)]) -> Notebook {
    let storage = MemoryStorage::from_files(files.iter().cloned());
    Notebook::load(&storage, DIRECTORY).expect("the storage answers")
}

mod lookup {
    use super::*;

    #[test]
    fn a_record_of_the_working_set_is_found_by_name_with_its_type_and_file() {
        let notebook = load(&[("rules/decision.ship-only-paid-orders.md", record("", ""))]);
        let found = notebook
            .find(&name("decision.ship-only-paid-orders"))
            .expect("the record is found");
        assert_eq!(found.place, Place::Shared);
        assert_eq!(found.record_type, Type::Rule);
        assert_eq!(
            found.path,
            ".agent-notebook/rules/decision.ship-only-paid-orders.md"
        );
    }

    #[test]
    fn an_archived_record_is_found_by_name() {
        let notebook = load(&[("archive/tasks/task.parse-the-fences.md", record("", ""))]);
        let found = notebook.find(&name("task.parse-the-fences"));
        assert_eq!(found.map(|file| file.place), Some(Place::Archive));
    }

    #[test]
    fn a_personal_record_under_local_is_found_by_name() {
        let notebook = load(&[(
            "local/notes/note.vendor-quote-for-search.md",
            record("", ""),
        )]);
        let found = notebook.find(&name("note.vendor-quote-for-search"));
        assert_eq!(found.map(|file| file.place), Some(Place::Local));
    }

    #[test]
    fn a_name_no_file_carries_is_not_found() {
        let notebook = load(&[("notes/note.guest-checkout-option.md", record("", ""))]);
        assert!(notebook.find(&name("note.strategy")).is_none());
    }
}

mod problems_of_the_files {
    use super::*;

    #[test]
    fn a_file_not_named_word_dot_slug_md_is_a_bad_name() {
        let notebook = load(&[("notes/Guest checkout.md", record("", ""))]);
        assert_eq!(
            notebook.messages(),
            [Message::BadName {
                file: ".agent-notebook/notes/Guest checkout.md".to_owned()
            }]
        );
    }

    #[test]
    fn a_record_whose_text_is_not_a_record_is_reported_in_its_file() {
        let notebook = load(&[(
            "notes/note.guest-checkout-option.md",
            "Checkout has three layers.\n".to_owned(),
        )]);
        assert_eq!(
            notebook.messages(),
            [Message::NoFrontmatter {
                record: name("note.guest-checkout-option"),
                file: ".agent-notebook/notes/note.guest-checkout-option.md".to_owned(),
            }]
        );
    }

    #[test]
    fn two_files_with_one_name_in_two_places_are_a_duplicate_name() {
        let notebook = load(&[
            ("rules/decision.ship-only-paid-orders.md", record("", "")),
            (
                "local/decisions/decision.ship-only-paid-orders.md",
                record("", ""),
            ),
        ]);
        assert_eq!(
            notebook.messages(),
            [Message::DuplicateName {
                name: name("decision.ship-only-paid-orders"),
                files: vec![
                    ".agent-notebook/rules/decision.ship-only-paid-orders.md".to_owned(),
                    ".agent-notebook/local/decisions/decision.ship-only-paid-orders.md".to_owned(),
                ],
            }]
        );
    }

    #[test]
    fn a_notebook_of_well_formed_records_reports_nothing() {
        let notebook = load(&[
            ("rules/decision.ship-only-paid-orders.md", record("", "")),
            ("archive/tasks/task.parse-the-fences.md", record("", "")),
        ]);
        assert_eq!(notebook.messages(), []);
    }
}

mod bound_to_a_path {
    use super::*;

    const GIT: &str = "crates/anb/src/git.rs";

    fn bound(item: &str) -> String {
        record(&format!("paths:\n  - {item}\n"), "")
    }

    fn names(notebook: &Notebook, path: &str) -> Vec<String> {
        notebook
            .bound_to(&Scope::file(path))
            .iter()
            .map(|file| file.record.name().to_string())
            .collect()
    }

    #[test]
    fn a_record_bound_to_the_exact_path_is_bound_to_it_and_to_no_other() {
        let notebook = load(&[("decisions/decision.git-deadline.md", bound(GIT))]);
        assert_eq!(names(&notebook, GIT), ["decision.git-deadline"]);
        assert_eq!(names(&notebook, "crates/anb/src/main.rs"), [] as [&str; 0]);
    }

    #[test]
    fn a_record_bound_to_lines_is_bound_to_their_file() {
        let notebook = load(&[(
            "decisions/decision.git-deadline.md",
            record(
                "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n",
                "",
            ),
        )]);
        assert_eq!(names(&notebook, GIT), ["decision.git-deadline"]);
    }

    #[test]
    fn a_record_bound_to_a_pattern_is_bound_to_every_path_it_matches() {
        let notebook = load(&[(
            "rules/rule.services-stay-thin.md",
            bound("\"src/**/*.service.ts\""),
        )]);
        assert_eq!(
            names(&notebook, "src/catalog/price-list.service.ts"),
            ["rule.services-stay-thin"]
        );
        assert_eq!(
            names(&notebook, "src/catalog/price-list.module.ts"),
            [] as [&str; 0]
        );
    }

    #[test]
    fn a_record_bound_to_a_directory_is_bound_to_every_file_below_it() {
        let notebook = load(&[(
            "rules/rule.cli-prints-no-english.md",
            bound("crates/anb/**"),
        )]);
        assert_eq!(names(&notebook, GIT), ["rule.cli-prints-no-english"]);
        assert_eq!(
            names(&notebook, "crates/anb-core/src/lib.rs"),
            [] as [&str; 0]
        );
    }

    #[test]
    fn an_archived_record_is_not_bound_and_a_personal_one_is() {
        let notebook = load(&[
            ("archive/decisions/decision.git-deadline.md", bound(GIT)),
            ("local/notes/note.git-on-this-machine.md", bound(GIT)),
        ]);
        assert_eq!(names(&notebook, GIT), ["note.git-on-this-machine"]);
    }
}

mod referrers_of_a_name {
    use super::*;

    const TARGET: &str = "decision.order-snapshot-origins";

    fn target_file() -> (&'static str, String) {
        (
            "decisions/decision.order-snapshot-origins.md",
            record("", ""),
        )
    }

    fn referrers_of(target: &str, files: &[(&str, String)]) -> Vec<(String, Reference)> {
        load(files)
            .referrers(&name(target))
            .iter()
            .map(|referrer| (referrer.file.record.name().to_string(), referrer.reference))
            .collect()
    }

    fn referrers(files: &[(&str, String)]) -> Vec<(String, Reference)> {
        referrers_of(TARGET, files)
    }

    fn referrer(record_name: &str, reference: Reference) -> Vec<(String, Reference)> {
        vec![(record_name.to_owned(), reference)]
    }

    #[test]
    fn a_record_whose_task_field_names_it_refers_to_it() {
        let found = referrers_of(
            "task.cart-stock",
            &[
                ("tasks/task.cart-stock.md", record("", "")),
                (
                    "notes/note.stock-term.md",
                    record("task: task.cart-stock\n", ""),
                ),
            ],
        );
        assert_eq!(found, referrer("note.stock-term", Reference::Task));
    }

    #[test]
    fn a_record_that_supersedes_it_refers_to_it() {
        let found = referrers(&[
            target_file(),
            (
                "decisions/decision.order-snapshot-by-cart.md",
                record(&format!("supersedes: {TARGET}\n"), ""),
            ),
        ]);
        assert_eq!(
            found,
            referrer("decision.order-snapshot-by-cart", Reference::Supersedes)
        );
    }

    #[test]
    fn a_record_that_links_to_it_refers_to_it() {
        let found = referrers(&[
            target_file(),
            (
                "rules/decision.price-change-leaves-placed-orders.md",
                record(
                    &format!("links:\n  - {TARGET}\n  - docs/order-model.md\n"),
                    "",
                ),
            ),
        ]);
        assert_eq!(
            found,
            referrer(
                "decision.price-change-leaves-placed-orders",
                Reference::Link
            )
        );
    }

    #[test]
    fn a_record_whose_body_mentions_it_refers_to_it() {
        let found = referrers(&[
            target_file(),
            (
                "notes/note.frozen-snapshot.md",
                record(
                    "",
                    &format!("A frozen snapshot is the same rule {TARGET} sets.\n"),
                ),
            ),
        ]);
        assert_eq!(found, referrer("note.frozen-snapshot", Reference::Mention));
    }

    #[test]
    fn a_name_quoted_in_code_is_not_a_mention() {
        let found = referrers(&[
            target_file(),
            (
                "notes/note.quoting.md",
                record(
                    "",
                    &format!("Run `anb show {TARGET}`.\n\n```\nanb show {TARGET}\n```\n"),
                ),
            ),
        ]);
        assert_eq!(found, []);
    }

    #[test]
    fn a_name_inside_a_longer_word_is_not_a_mention() {
        let found = referrers(&[
            target_file(),
            (
                "notes/note.symbols.md",
                record(
                    "",
                    &format!("The sub{TARGET} helper and {TARGET}_cache are code.\n"),
                ),
            ),
        ]);
        assert_eq!(found, []);
    }

    #[test]
    fn an_archived_record_still_refers_to_it() {
        let found = referrers(&[
            target_file(),
            (
                "archive/decisions/decision.refund-review.md",
                record(&format!("links:\n  - {TARGET}\n"), ""),
            ),
        ]);
        assert_eq!(found, referrer("decision.refund-review", Reference::Link));
    }
}

mod own_name_and_mentions {
    use super::*;

    const OWN: &str = "task.cart-stock";

    #[test]
    fn a_record_that_names_itself_is_not_its_own_referrer() {
        let notebook = load(&[(
            "tasks/task.cart-stock.md",
            record(
                &format!("task: {OWN}\nlinks:\n  - {OWN}\n"),
                &format!("This is {OWN}.\n"),
            ),
        )]);
        assert_eq!(notebook.referrers(&name(OWN)).len(), 0);
    }

    /// The rules of a mention, each as a body, the names it mentions once
    /// each, and names it holds without mentioning them.
    const MENTIONS: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "a name stands at a word boundary on both sides",
            "The subtask.gone helper and task.goneBar are prose.",
            &[],
            &["task.gone"],
        ),
        (
            "a sentence-final name mentions without its stop",
            "Blocked by task.gone.",
            &["task.gone"],
            &[],
        ),
        (
            "a trailing hyphen falls off",
            "See task.gone- for why.",
            &["task.gone"],
            &[],
        ),
        (
            "a dotted chain mentions up to its first stop",
            "See task.foo.bar here.",
            &["task.foo"],
            &[],
        ),
        (
            "an underscore before joins the word",
            "The _task.gone symbol is code.",
            &[],
            &["task.gone"],
        ),
        (
            "an underscore after runs the name into a symbol",
            "The task.gone_bar handle is code.",
            &[],
            &["task.gone"],
        ),
        (
            "a name mentioned twice is one reference",
            "task.gone above, decision.rule between, task.gone again.",
            &["task.gone", "decision.rule"],
            &[],
        ),
        (
            "a rule is mentioned by its name",
            "Follows rule.no-dashes in prose.",
            &["rule.no-dashes"],
            &[],
        ),
        (
            "a name in a code span is a quotation, a bare one beside it mentions",
            "The corpus case `task.quoted` waits on task.gone.",
            &["task.gone"],
            &["task.quoted"],
        ),
        (
            "a fenced block is a quotation, and the scan resumes after it",
            "```\nanb show task.gone\n```\nthen task.after mentions.",
            &["task.after"],
            &["task.gone"],
        ),
        (
            "a fence closes on a run at least as long as its opener",
            "```\nanb show task.gone\n````\nthen task.after mentions.",
            &["task.after"],
            &["task.gone"],
        ),
        (
            "an unclosed fence quotes to the end",
            "```\nanb show task.gone\nand task.after too.",
            &[],
            &["task.gone", "task.after"],
        ),
        (
            "span backticks pair within one line, never across log entries",
            "- 2026-08-26 Alice Baker: the ` character is special\n- 2026-08-27 Alice Baker: renamed the `task.ghost` case\n",
            &[],
            &["task.ghost"],
        ),
        (
            "an unpaired run quotes nothing, so what follows it mentions",
            "A stray ` backtick, then task.gone.",
            &["task.gone"],
            &[],
        ),
        (
            "a span closes only on a run of its own length",
            "``a `task.inner` chain`` beside task.gone.",
            &["task.gone"],
            &["task.inner"],
        ),
        (
            "multi-byte neighbours leave the scan intact",
            "A café note, task.gone mentions, «`task.quoted`» does not.",
            &["task.gone"],
            &["task.quoted"],
        ),
    ];

    #[test]
    fn a_body_mentions_the_names_the_rules_of_a_mention_leave_standing() {
        let mut broken = Vec::new();
        for (rule, body, mentioned, held) in MENTIONS {
            let notebook = load(&[("notes/note.writer.md", record("", &format!("{body}\n")))]);
            let count = |target: &str| notebook.referrers(&name(target)).len();
            for target in *mentioned {
                if count(target) != 1 {
                    broken.push(format!(
                        "{rule}: {target} is referred to {} times, not once",
                        count(target)
                    ));
                }
            }
            for target in *held {
                if count(target) != 0 {
                    broken.push(format!("{rule}: {target} is mentioned"));
                }
            }
        }
        assert!(broken.is_empty(), "{}", broken.join("\n"));
    }
}

mod committed_records_and_local_ones {
    use super::*;

    const LOCAL_TASK: (&str, &str) = (
        "local/tasks/task.compare-search-vendors.md",
        "task.compare-search-vendors",
    );

    /// The local reference of note.vendor-quote-for-search to `target`,
    /// written at `line` and `column` of its file.
    fn local_reference(target: &str, line: usize, column: usize) -> Message {
        Message::LocalReference {
            record: name("note.vendor-quote-for-search"),
            at: Span {
                file: ".agent-notebook/notes/note.vendor-quote-for-search.md".to_owned(),
                line,
                column,
                length: target.chars().count(),
            },
            target: target.to_owned(),
        }
    }

    #[test]
    fn a_committed_record_that_refers_to_a_local_record_is_a_local_reference() {
        let notebook = load(&[
            (LOCAL_TASK.0, record("", "")),
            (
                "notes/note.vendor-quote-for-search.md",
                record(&format!("task: {}\n", LOCAL_TASK.1), ""),
            ),
        ]);
        assert_eq!(notebook.messages(), [local_reference(LOCAL_TASK.1, 5, 7)]);
    }

    #[test]
    fn a_committed_record_that_mentions_a_local_record_is_a_local_reference() {
        let notebook = load(&[
            (LOCAL_TASK.0, record("", "")),
            (
                "notes/note.vendor-quote-for-search.md",
                record("", &format!("Found while working on {}.\n", LOCAL_TASK.1)),
            ),
        ]);
        assert_eq!(notebook.messages(), [local_reference(LOCAL_TASK.1, 6, 24)]);
    }

    #[test]
    fn a_committed_record_that_links_to_a_path_under_local_is_a_local_reference() {
        let path = ".agent-notebook/local/files/task.compare-search-vendors/quotes.md";
        let notebook = load(&[(
            "notes/note.vendor-quote-for-search.md",
            record(&format!("links:\n  - {path}\n"), ""),
        )]);
        assert_eq!(notebook.messages(), [local_reference(path, 6, 5)]);
    }

    #[test]
    fn a_local_record_may_refer_to_another_local_record() {
        let notebook = load(&[
            (LOCAL_TASK.0, record("", "")),
            (
                "local/notes/note.vendor-quote-for-search.md",
                record(&format!("task: {}\n", LOCAL_TASK.1), ""),
            ),
        ]);
        assert_eq!(notebook.messages(), []);
    }

    #[test]
    fn a_committed_record_may_refer_to_a_shared_record() {
        let notebook = load(&[
            ("tasks/task.compare-search-vendors.md", record("", "")),
            (
                "notes/note.vendor-quote-for-search.md",
                record("task: task.compare-search-vendors\n", ""),
            ),
        ]);
        assert_eq!(notebook.messages(), []);
    }

    #[test]
    fn a_committed_record_that_supersedes_a_local_record_is_a_local_reference() {
        let notebook = load(&[
            (LOCAL_TASK.0, record("", "")),
            (
                "notes/note.vendor-quote-for-search.md",
                record(&format!("supersedes: {}\n", LOCAL_TASK.1), ""),
            ),
        ]);
        assert_eq!(notebook.messages(), [local_reference(LOCAL_TASK.1, 5, 13)]);
    }

    #[test]
    fn a_committed_record_that_links_to_a_local_record_by_name_is_a_local_reference() {
        let notebook = load(&[
            (LOCAL_TASK.0, record("", "")),
            (
                "notes/note.vendor-quote-for-search.md",
                record(&format!("links:\n  - {}\n", LOCAL_TASK.1), ""),
            ),
        ]);
        assert_eq!(notebook.messages(), [local_reference(LOCAL_TASK.1, 6, 5)]);
    }

    #[test]
    fn a_committed_record_bound_to_a_path_under_local_is_a_local_reference() {
        let path = ".agent-notebook/local/files/task.compare-search-vendors/quotes.md";
        let notebook = load(&[(
            "notes/note.vendor-quote-for-search.md",
            record(&format!("paths:\n  - {path}\n"), ""),
        )]);
        assert_eq!(notebook.messages(), [local_reference(path, 6, 5)]);
    }
}
