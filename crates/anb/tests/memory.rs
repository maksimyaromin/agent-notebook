//! Memory follows its audience; work follows its owner.

use anb::format1::cli::Cli;
use anb::format1::reply::{Host, Reply, execute};
use anb_core::format1::{Draft, Notebook, RecordType};
use anb_core::{MemoryStorage, Storage};
use clap::Parser;
use std::path::Path;

const TODAY: &str = "2026-09-12";

#[test]
fn every_work_read_uses_the_same_configured_audience() {
    for scope in ["team", "mine"] {
        let mut storage = shared_knowledge();
        storage
            .write("config", &format!("scope: {scope}\n"))
            .unwrap();
        for (id, owner) in [
            ("task.ada", Some("Ada")),
            ("task.grace", Some("Grace")),
            ("task.unassigned", None),
        ] {
            let mut draft = Draft::new(RecordType::Task, id);
            draft.id = Some(id.to_owned());
            draft.taken_by = owner.map(str::to_owned);
            Notebook::new(&mut storage).create(&draft, TODAY).unwrap();
        }
        for flags in [vec![], vec!["--team"], vec!["--mine"], vec!["--by", "Ada"]] {
            let expected = if flags == ["--by", "Ada"] {
                vec!["task.ada"]
            } else if flags == ["--mine"] || (flags.is_empty() && scope == "mine") {
                vec!["task.grace"]
            } else {
                vec!["task.ada", "task.grace", "task.unassigned"]
            };
            for command in ["recall", "hook", "status", "list", "ready"] {
                if command == "hook" && !flags.is_empty() {
                    continue;
                }
                let mut arguments = vec![command];
                arguments.extend(flags.iter().copied());
                if command == "list" {
                    arguments.extend(["--type", "task"]);
                }
                let ids = match run(&mut storage, &arguments) {
                    Reply::Recalled(recalled) => {
                        assert_eq!(
                            recalled.memories.len(),
                            1,
                            "a standing rule binds whatever the work audience"
                        );
                        recalled
                            .work
                            .expect("a session opens with its work")
                            .ready
                            .into_iter()
                            .map(|row| row.id)
                            .collect::<Vec<_>>()
                    }
                    Reply::Status { status } => {
                        status.ready.into_iter().map(|row| row.id).collect()
                    }
                    Reply::Ready { rows, .. } => rows.into_iter().map(|row| row.id).collect(),
                    Reply::Listing { rows, .. } => rows.into_iter().map(|row| row.id).collect(),
                    other => panic!("unexpected reply: {other:?}"),
                };
                assert_eq!(ids, expected, "{scope}: {arguments:?}");
            }
        }
    }
}

fn run(storage: &mut MemoryStorage, args: &[&str]) -> Reply {
    run_with_practices(storage, args, None, None)
}

fn run_with_practices(
    storage: &mut MemoryStorage,
    args: &[&str],
    personal: Option<&dyn Storage>,
    global: Option<&dyn Storage>,
) -> Reply {
    let cli = Cli::try_parse_from(std::iter::once("anb").chain(args.iter().copied())).unwrap();
    execute(
        cli.command,
        storage,
        Host {
            session: cli.session.as_deref(),
            identity: || Some("Grace".to_owned()),
            read_file: &|_| panic!("this scenario reads no external file"),
            lost_proofs: &|_| Vec::new(),
            user_notebook: global,
            personal_notebook: personal,
            audience: anb::format1::recall::Audience::Project,
            project_dir: Path::new("."),
            today: TODAY,
        },
    )
    .unwrap()
}

fn practice(body: &str) -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    let mut draft = Draft::new(RecordType::Decision, "Review practice");
    draft.id = Some("decision.review".to_owned());
    draft.kind = Some("rule".to_owned());
    body.clone_into(&mut draft.body);
    Notebook::new(&mut storage).create(&draft, TODAY).unwrap();
    storage
}

#[test]
fn recall_composes_shared_knowledge_and_both_personal_scopes() {
    let mut shared = shared_knowledge();
    let personal = practice("Ask before running slow project integration tests.");
    let global = practice("Review behavior before formatting.");
    let Reply::Recalled(recalled) =
        run_with_practices(&mut shared, &["recall"], Some(&personal), Some(&global))
    else {
        panic!("expected composed recall");
    };
    assert_eq!(
        recalled.work.as_ref().and_then(|work| work.by.as_deref()),
        Some("Grace")
    );
    let memories = recalled
        .memories
        .iter()
        .map(|item| {
            (
                item.audience.word(),
                item.memory.id.as_str(),
                item.memory.body.trim(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        memories,
        [
            ("project", "decision.tenant-scope", ""),
            (
                "personal",
                "decision.review",
                "Ask before running slow project integration tests."
            ),
            (
                "global",
                "decision.review",
                "Review behavior before formatting."
            ),
        ]
    );
}

#[test]
fn a_colleague_without_the_private_stores_recalls_only_shared_knowledge() {
    let mut shared = shared_knowledge();
    let Reply::Recalled(recalled) = run(&mut shared, &["recall"]) else {
        panic!("expected composed recall");
    };
    assert_eq!(recalled.memories.len(), 1);
    assert!(
        recalled
            .memories
            .iter()
            .all(|item| item.audience == anb::format1::recall::Audience::Project)
    );
}

#[test]
fn recall_searches_personal_practices_without_needing_to_know_their_location() {
    let mut shared = shared_knowledge();
    let personal = practice("Review the EXPОRT scenario with the customer.");
    let global = practice("Review behavior before formatting.");
    let Reply::Recalled(recalled) = run_with_practices(
        &mut shared,
        &["recall", "customer"],
        Some(&personal),
        Some(&global),
    ) else {
        panic!("expected composed recall");
    };
    assert!(
        recalled
            .memories
            .iter()
            .any(|item| item.audience == anb::format1::recall::Audience::Personal)
    );
    assert!(
        recalled
            .memories
            .iter()
            .all(|item| item.audience != anb::format1::recall::Audience::Global)
    );
    assert!(recalled.more.contains("customer"));
}

#[test]
fn a_large_project_does_not_starve_personal_practices_from_bounded_recall() {
    let mut shared = MemoryStorage::new();
    for index in 0..40 {
        let mut draft = Draft::new(RecordType::Decision, &format!("Project component {index}"));
        draft.kind = Some("rule".to_owned());
        draft.body = "Component context remains readable. ".repeat(40);
        Notebook::new(&mut shared).create(&draft, TODAY).unwrap();
    }
    let personal = practice("Ask before running slow project integration tests.");
    let global = practice("Review behavior before formatting.");
    let reply = run_with_practices(&mut shared, &["recall"], Some(&personal), Some(&global));
    let document = anb::format1::json::value(&reply);
    let memories = document["memories"].as_array().unwrap();
    for scope in ["personal", "global"] {
        assert!(
            memories.iter().any(|memory| memory["scope"] == scope
                && memory["read"]
                    .as_str()
                    .is_some_and(|read| read.contains(&format!("--{scope}")))),
            "the {scope} practice was starved by the project"
        );
    }
    let project = document["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|source| source["scope"] == "project")
        .unwrap();
    assert_eq!(project["count"], 40);
    assert_eq!(
        project["omitted"].as_u64().unwrap(),
        40 - memories
            .iter()
            .filter(|memory| memory["scope"] == "project")
            .count() as u64
    );
    assert!(document["budget"]["spent"].as_u64().unwrap() <= 1500);
}

#[test]
fn recall_keeps_retired_knowledge_out_of_the_working_set_without_erasing_it() {
    let mut shared = practice("An old review rule.");
    let mut notebook = Notebook::new(&mut shared);
    notebook.retire("decision.review", TODAY).unwrap();
    notebook.archive("decision.review").unwrap();
    let Reply::Recalled(recalled) = run(&mut shared, &["recall"]) else {
        panic!("expected composed recall");
    };
    assert!(recalled.memories.is_empty());
    let archived = Notebook::new(&mut shared)
        .record("decision.review")
        .unwrap();
    assert!(archived.file().body().contains("An old review rule."));
}

#[test]
fn malformed_knowledge_is_reported_instead_of_recalled_as_a_fact() {
    let mut shared = MemoryStorage::from_files([(
        "notes/note.broken.md",
        "---\nid: note.broken\ntype: note\nstate: impossible\ntitle: Broken\ncreated: 2026-09-12\nupdated: 2026-09-12\n---\nNot established knowledge.\n",
    )]);
    let Reply::Recalled(recalled) = run(&mut shared, &["recall"]) else {
        panic!("expected composed recall");
    };
    assert!(recalled.memories.is_empty());
    assert_eq!(
        recalled.invalid,
        [anb::format1::recall::ScopedInvalid {
            audience: anb::format1::recall::Audience::Project,
            path: "notes/note.broken.md".to_owned(),
        }]
    );
}

#[test]
fn an_unreadable_knowledge_envelope_is_not_silently_an_empty_memory() {
    let mut shared = MemoryStorage::from_files([(
        "notes/note.broken.md",
        "This file has no envelope, so its claims cannot be classified.\n",
    )]);
    let Reply::Recalled(recalled) = run(&mut shared, &["recall"]) else {
        panic!("expected composed recall");
    };
    assert!(recalled.memories.is_empty());
    assert_eq!(
        recalled.invalid,
        [anb::format1::recall::ScopedInvalid {
            audience: anb::format1::recall::Audience::Project,
            path: "notes/note.broken.md".to_owned(),
        }]
    );
}

#[test]
fn recall_rejects_an_empty_search_like_other_queries() {
    let mut shared = shared_knowledge();
    let error = Notebook::new(&mut shared).recall(Some("   ")).unwrap_err();
    assert!(matches!(
        error,
        anb_core::format1::NotebookError::InvalidArgument { .. }
    ));
}

#[test]
fn a_session_opening_counts_the_knowledge_it_leaves_to_the_work() {
    let mut shared = shared_knowledge();
    let document = anb::format1::json::value(&run(&mut shared, &["recall"]));
    let memories = document["memories"].as_array().unwrap();
    assert_eq!(memories.len(), 1);
    assert_eq!(memories[0]["id"], "decision.tenant-scope");
    assert_eq!(
        document["sources"][0],
        serde_json::json!({
            "scope": "project",
            "count": 1,
            "omitted": 0,
            "other": 1,
            "more": "anb list --type decision,note",
        }),
        "the model Note is counted and one command away"
    );
}

#[test]
fn a_search_names_every_match_whatever_the_budget() {
    let mut shared = MemoryStorage::new();
    for index in 0..30 {
        let mut draft = Draft::new(RecordType::Note, &format!("Export component {index}"));
        draft.body = "Export context remains readable. ".repeat(40);
        Notebook::new(&mut shared).create(&draft, TODAY).unwrap();
    }
    let document = anb::format1::json::value(&run(&mut shared, &["recall", "export"]));
    assert_eq!(document["count"], 30);
    assert_eq!(document["memories"].as_array().unwrap().len(), 30);
    assert_eq!(document["omitted"], 0);
    assert!(
        document.get("work").is_none(),
        "a search answers what it found, not the dashboard"
    );
}

#[test]
fn recall_names_show_when_asked_for_a_records_context() {
    let error = Cli::try_parse_from(["anb", "recall", "--for", "task.exports"])
        .err()
        .expect("recall takes no record");
    let recovery = anb::format1::recovery::parse_recovery(&error).expect("a structured refusal");
    assert_eq!(
        recovery.tries.first().map(String::as_str),
        Some("anb show <id>")
    );
}

#[test]
fn recall_does_not_rewrite_legacy_records_or_personal_practices() {
    let mut shared = shared_knowledge();
    let personal = practice("Review behavior first.");
    let before = shared.read("notes/note.workspace.md").unwrap();
    let before_personal = personal.read("decisions/decision.review.md").unwrap();
    run_with_practices(&mut shared, &["recall"], Some(&personal), None);
    assert_eq!(shared.read("notes/note.workspace.md").unwrap(), before);
    assert_eq!(
        personal.read("decisions/decision.review.md").unwrap(),
        before_personal
    );
}

fn shared_knowledge() -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    storage.write("config", "scope: mine\n").unwrap();
    let mut notebook = Notebook::new(&mut storage).with_identity(Some("Ada"));
    let mut rule = Draft::new(RecordType::Decision, "Keep customer exports tenant-scoped");
    rule.kind = Some("rule".to_owned());
    rule.id = Some("decision.tenant-scope".to_owned());
    notebook.create(&rule, TODAY).unwrap();
    let mut model = Draft::new(RecordType::Note, "A workspace owns its customer exports");
    model.kind = Some("model".to_owned());
    model.id = Some("note.workspace".to_owned());
    notebook.create(&model, TODAY).unwrap();
    storage
}

#[test]
fn personal_work_scope_does_not_hide_a_colleagues_project_rules() {
    let mut storage = shared_knowledge();
    let Reply::Listing { rows, filter, .. } = run(
        &mut storage,
        &["list", "--type", "decision", "--kind", "rule"],
    ) else {
        panic!("expected a record listing");
    };
    assert_eq!(
        rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
        ["decision.tenant-scope"]
    );
    assert_eq!(filter.by, None);
}

#[test]
fn personal_work_scope_does_not_hide_a_colleagues_domain_model() {
    let mut storage = shared_knowledge();
    let Reply::Listing { rows, .. } = run(&mut storage, &["list", "--type", "note"]) else {
        panic!("expected a record listing");
    };
    assert_eq!(
        rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
        ["note.workspace"]
    );
}

#[test]
fn explicit_personal_knowledge_filter_still_selects_its_author() {
    let mut storage = shared_knowledge();
    let Reply::Listing { rows, filter, .. } =
        run(&mut storage, &["list", "--type", "note", "--mine"])
    else {
        panic!("expected a record listing");
    };
    assert!(rows.is_empty());
    assert_eq!(filter.by.as_deref(), Some("Grace"));
}

#[test]
fn an_opening_over_budget_drops_rule_bodies_before_any_rule_or_work_row() {
    let mut shared = MemoryStorage::new();
    for index in 0..20 {
        let mut draft = Draft::new(RecordType::Decision, &format!("Project rule {index}"));
        draft.kind = Some("rule".to_owned());
        draft.body = "The rule explains itself at length. ".repeat(40);
        Notebook::new(&mut shared).create(&draft, TODAY).unwrap();
    }
    let mut task = Draft::new(RecordType::Task, "Ship the export");
    task.id = Some("task.export".to_owned());
    Notebook::new(&mut shared).create(&task, TODAY).unwrap();

    let document = anb::format1::json::value(&run(&mut shared, &["recall"]));

    assert_eq!(document["bodies-omitted"], true);
    assert_eq!(document["memories"].as_array().unwrap().len(), 20);
    assert!(
        document["memories"][0].get("body").is_none(),
        "the rows print as one table of names and read commands"
    );
    assert_eq!(document["work"]["ready"]["rows"][0]["id"], "task.export");
    assert!(document["budget"]["spent"].as_u64().unwrap() <= 1500);
}
