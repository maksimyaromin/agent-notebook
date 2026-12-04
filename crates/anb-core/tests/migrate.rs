//! `migrate` on format 1 notebooks held in memory: what each format 1
//! file becomes, the settings that declare the fields format 2 does not
//! build in, and a run that is stopped and run again.

use anb_core::migrate;
use anb_core::tree::MemoryTree;
use anb_core::{MemoryStorage, Storage};

/// A format 1 record file: `fields`, one per line, then `body`.
fn format1(fields: &[&str], body: &str) -> String {
    let mut text = String::from("---\n");
    for field in fields {
        text.push_str(field);
        text.push('\n');
    }
    text.push_str("---\n");
    text.push_str(body);
    text
}

/// The notebook of `files` after a migration in a repository of `tree`.
fn migrated_in(tree: &MemoryTree, files: &[(&str, String)]) -> MemoryStorage {
    let mut storage = MemoryStorage::from_files(files.iter().cloned());
    let plan = migrate::plan(&storage, None, tree).unwrap();
    migrate::apply(&mut storage, None, &plan).unwrap();
    storage
}

fn migrated(files: &[(&str, String)]) -> MemoryStorage {
    migrated_in(&MemoryTree::new(), files)
}

#[test]
fn the_task_of_the_specification_is_rewritten_byte_for_byte_with_its_declaration() {
    let before = format1(
        &[
            "id: task.cart-totals-show-the-currency",
            "type: task",
            "state: open",
            "title: Cart totals show the currency beside every amount",
            "by: Alice Baker",
            "from: task.prices-read-the-way-the-shop-prints-them",
            "priority: 3",
            "created: 2026-11-19",
            "updated: 2026-11-19",
        ],
        "",
    );
    let storage = migrated(&[("tasks/task.cart-totals-show-the-currency.md", before)]);
    assert_eq!(
        storage
            .read("tasks/task.cart-totals-show-the-currency.md")
            .unwrap(),
        "---
title: Cart totals show the currency beside every amount
author: Alice Baker
created: 2026-11-19
task: task.prices-read-the-way-the-shop-prints-them
priority: 3
---
"
    );
    assert_eq!(
        storage.read("config.toml").unwrap(),
        "format = 2

[fields.priority]
on = [\"task\"]
values = [\"0\", \"1\", \"2\", \"3\", \"4\"]
"
    );
}

/// The text of `path` in `storage`.
fn text(storage: &MemoryStorage, path: &str) -> String {
    storage
        .read(path)
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

mod where_a_record_goes {
    use super::*;

    fn decision(kind: &str, state: &str) -> String {
        format1(
            &[
                "id: decision.git-answers-in-two-seconds",
                "type: decision",
                &format!("state: {state}"),
                &format!("kind: {kind}"),
                "title: git answers in two seconds",
                "by: Alice Baker",
                "created: 2026-10-01",
            ],
            "",
        )
    }

    #[test]
    fn a_rule_goes_to_rules_under_its_name() {
        let storage = migrated(&[(
            "decisions/decision.git-answers-in-two-seconds.md",
            decision("rule", "active"),
        )]);
        assert_eq!(
            text(&storage, "rules/decision.git-answers-in-two-seconds.md"),
            "---\ntitle: git answers in two seconds\nauthor: Alice Baker\ncreated: 2026-10-01\n---\n"
        );
        assert!(
            !storage
                .exists("decisions/decision.git-answers-in-two-seconds.md")
                .unwrap()
        );
    }

    #[test]
    fn a_decision_of_kind_shape_goes_to_decisions_with_no_tag() {
        let storage = migrated(&[(
            "decisions/decision.git-answers-in-two-seconds.md",
            decision("shape", "active"),
        )]);
        assert_eq!(
            text(&storage, "decisions/decision.git-answers-in-two-seconds.md"),
            "---\ntitle: git answers in two seconds\nauthor: Alice Baker\ncreated: 2026-10-01\n---\n"
        );
    }

    #[test]
    fn a_decision_of_another_kind_keeps_the_kind_as_a_tag() {
        let storage = migrated(&[(
            "decisions/decision.git-answers-in-two-seconds.md",
            decision("drift", "active"),
        )]);
        assert!(
            text(&storage, "decisions/decision.git-answers-in-two-seconds.md")
                .contains("\ntags: drift\n")
        );
    }

    #[test]
    fn a_superseded_or_retired_decision_of_the_working_set_goes_to_the_archive() {
        for state in ["superseded", "retired"] {
            let storage = migrated(&[(
                "decisions/decision.git-answers-in-two-seconds.md",
                decision("rule", state),
            )]);
            assert!(
                storage
                    .exists("archive/rules/decision.git-answers-in-two-seconds.md")
                    .unwrap(),
                "{state}"
            );
        }
    }

    #[test]
    fn a_note_keeps_its_kind_as_a_tag_among_its_tags() {
        let storage = migrated(&[(
            "notes/note.parcel-scale.md",
            format1(
                &[
                    "id: note.parcel-scale",
                    "type: note",
                    "state: active",
                    "kind: term",
                    "title: Parcel scale",
                    "by: Alice Baker",
                    "tags: shipping,billing",
                    "created: 2026-10-01",
                ],
                "",
            ),
        )]);
        assert!(
            text(&storage, "notes/note.parcel-scale.md")
                .contains("\ntags: shipping, billing, term\n")
        );
    }

    #[test]
    fn a_retired_note_of_the_working_set_goes_to_the_archive() {
        let storage = migrated(&[(
            "notes/note.parcel-scale.md",
            format1(
                &[
                    "id: note.parcel-scale",
                    "type: note",
                    "state: retired",
                    "title: Parcel scale",
                    "created: 2026-10-01",
                ],
                "",
            ),
        )]);
        assert!(
            storage
                .exists("archive/notes/note.parcel-scale.md")
                .unwrap()
        );
    }

    fn question(state: &str) -> String {
        format1(
            &[
                "id: question.who-pays-for-retries",
                "type: question",
                &format!("state: {state}"),
                "title: Who pays for retries?",
                "by: Alice Baker",
                "created: 2026-10-01",
            ],
            "",
        )
    }

    #[test]
    fn an_open_question_becomes_a_note_tagged_question_under_its_name() {
        let storage = migrated(&[(
            "questions/question.who-pays-for-retries.md",
            question("open"),
        )]);
        assert_eq!(
            text(&storage, "notes/question.who-pays-for-retries.md"),
            "---\ntitle: Who pays for retries?\nauthor: Alice Baker\ncreated: 2026-10-01\ntags: question\n---\n"
        );
    }

    #[test]
    fn a_settled_question_goes_to_the_archive_of_notes() {
        let storage = migrated(&[
            (
                "questions/question.who-pays-for-retries.md",
                question("closed"),
            ),
            (
                "archive/questions/question.who-pays-for-tokens.md",
                question("closed").replace("who-pays-for-retries", "who-pays-for-tokens"),
            ),
        ]);
        assert!(
            storage
                .exists("archive/notes/question.who-pays-for-retries.md")
                .unwrap()
        );
        assert!(
            storage
                .exists("archive/notes/question.who-pays-for-tokens.md")
                .unwrap()
        );
    }

    fn task(state: &str) -> String {
        format1(
            &[
                "id: task.parse-the-fences",
                "type: task",
                &format!("state: {state}"),
                "title: Parse the fences",
                "by: Alice Baker",
                "created: 2026-09-01",
            ],
            "",
        )
    }

    #[test]
    fn an_open_task_stays_in_tasks() {
        let storage = migrated(&[("tasks/task.parse-the-fences.md", task("open"))]);
        assert_eq!(
            text(&storage, "tasks/task.parse-the-fences.md"),
            "---\ntitle: Parse the fences\nauthor: Alice Baker\ncreated: 2026-09-01\n---\n"
        );
    }

    #[test]
    fn a_closed_or_cancelled_task_goes_to_the_archive() {
        for state in ["closed", "cancelled"] {
            let storage = migrated(&[("tasks/task.parse-the-fences.md", task(state))]);
            assert_eq!(
                text(&storage, "archive/tasks/task.parse-the-fences.md"),
                "---\ntitle: Parse the fences\nauthor: Alice Baker\ncreated: 2026-09-01\n---\n",
                "{state}"
            );
            assert!(!storage.exists("tasks/task.parse-the-fences.md").unwrap());
        }
    }
}

mod fields {
    use super::*;

    /// The frontmatter of a migrated task of `fields` after the four a
    /// format 1 task always has.
    fn task_with(fields: &[&str]) -> String {
        let mut all = vec![
            "id: task.parse-the-fences",
            "type: task",
            "title: Parse the fences",
            "created: 2026-09-01",
        ];
        all.extend_from_slice(fields);
        if !fields.iter().any(|field| field.starts_with("state:")) {
            all.push("state: open");
        }
        let storage = migrated(&[("tasks/task.parse-the-fences.md", format1(&all, ""))]);
        text(&storage, "tasks/task.parse-the-fences.md")
    }

    #[test]
    fn by_via_and_taken_by_become_author_agent_and_assignee() {
        assert_eq!(
            task_with(&[
                "by: Alice Baker",
                "via: claude-code",
                "taken-by: Bob Carter",
                "state: active",
            ]),
            "---\ntitle: Parse the fences\nauthor: Alice Baker\nagent: claude-code\nassignee: Bob Carter\ncreated: 2026-09-01\n---\n"
        );
    }

    #[test]
    fn an_active_task_without_an_assignee_keeps_its_state_as_a_declared_field() {
        assert_eq!(
            task_with(&["state: active"]),
            "---\ntitle: Parse the fences\ncreated: 2026-09-01\nstate: active\n---\n"
        );
    }

    #[test]
    fn a_state_no_directory_says_is_kept_as_a_declared_field() {
        let storage = migrated(&[(
            "tasks/task.parse-the-fences.md",
            format1(
                &[
                    "id: task.parse-the-fences",
                    "type: task",
                    "state: review",
                    "title: Parse the fences",
                    "created: 2026-09-01",
                ],
                "",
            ),
        )]);
        assert!(text(&storage, "tasks/task.parse-the-fences.md").contains("\nstate: review\n"));
        assert_eq!(
            text(&storage, "config.toml"),
            "format = 2\n\n[fields.state]\non = [\"task\"]\n"
        );
    }

    #[test]
    fn updated_and_superseded_by_are_dropped() {
        assert_eq!(
            task_with(&[
                "updated: 2026-09-02",
                "superseded-by: task.parse-every-fence",
            ]),
            "---\ntitle: Parse the fences\ncreated: 2026-09-01\n---\n"
        );
    }

    #[test]
    fn created_title_tags_supersedes_and_task_keep_their_values_as_written() {
        let storage = migrated(&[(
            "decisions/decision.quoted.md",
            format1(
                &[
                    "id: decision.quoted",
                    "type: decision",
                    "state: active",
                    "title: \"Fences: parsed once\"",
                    "by: Alice Baker",
                    "task: task.parse-the-fences",
                    "tags: parser,fences",
                    "supersedes: decision.fences-twice",
                    "created: 2026-09-01",
                ],
                "",
            ),
        )]);
        assert_eq!(
            text(&storage, "decisions/decision.quoted.md"),
            "---\ntitle: \"Fences: parsed once\"\nauthor: Alice Baker\ncreated: 2026-09-01\ntask: task.parse-the-fences\nsupersedes: decision.fences-twice\ntags: parser,fences\n---\n"
        );
    }

    #[test]
    fn from_naming_a_task_becomes_the_task() {
        assert!(
            task_with(&["from: task.parse-every-fence"])
                .contains("\ntask: task.parse-every-fence\n")
        );
    }

    #[test]
    fn from_beside_a_task_or_naming_another_record_becomes_a_link() {
        assert!(
            task_with(&["task: task.epic", "from: task.parse-every-fence"])
                .ends_with("task: task.epic\nlinks:\n  - task.parse-every-fence\n---\n")
        );
        assert!(
            task_with(&["from: note.fence-grammar"])
                .ends_with("links:\n  - note.fence-grammar\n---\n")
        );
    }

    #[test]
    fn of_two_froms_naming_tasks_the_first_becomes_the_task_and_the_second_a_link() {
        assert!(
            task_with(&["from: task.parse-every-fence", "from: task.lex-every-fence"])
                .ends_with("task: task.parse-every-fence\nlinks:\n  - task.lex-every-fence\n---\n")
        );
    }

    #[test]
    fn from_naming_a_task_beside_an_empty_task_becomes_the_task() {
        assert!(
            task_with(&["task:", "from: task.parse-every-fence"])
                .ends_with("task: task.parse-every-fence\n---\n")
        );
    }

    #[test]
    fn a_link_keeps_its_target_and_loses_its_label() {
        assert!(
            task_with(&[
                "link: issue https://tracker.example.com/shop/issues/2",
                "link: within task.epic",
                "link: code src/parser.rs",
            ])
            .ends_with(
                "links:\n  - https://tracker.example.com/shop/issues/2\n  - task.epic\n  - src/parser.rs\n---\n"
            )
        );
    }

    #[test]
    fn resolved_by_becomes_a_link() {
        assert!(
            task_with(&["resolved-by: decision.fences-once"])
                .ends_with("links:\n  - decision.fences-once\n---\n")
        );
    }

    #[test]
    fn a_code_link_on_a_decision_becomes_a_binding_and_a_directory_gets_every_file_under_it() {
        let tree = MemoryTree::from_files([
            ("src/parser.rs", "fn parse() {}\n"),
            ("src/fences/open.rs", "fn open() {}\n"),
        ]);
        let storage = migrated_in(
            &tree,
            &[(
                "decisions/decision.fences-once.md",
                format1(
                    &[
                        "id: decision.fences-once",
                        "type: decision",
                        "state: active",
                        "kind: rule",
                        "title: Fences are parsed once",
                        "link: code src/fences",
                        "link: code src/parser.rs",
                        "link: code src/lexer.rs",
                        "link: doc docs/fences.md",
                        "created: 2026-09-01",
                    ],
                    "",
                ),
            )],
        );
        assert_eq!(
            text(&storage, "rules/decision.fences-once.md"),
            "---\ntitle: Fences are parsed once\ncreated: 2026-09-01\npaths:\n  - src/fences/**\n  - src/parser.rs\n  - src/lexer.rs\nlinks:\n  - docs/fences.md\n---\n"
        );
    }

    #[test]
    fn a_code_link_on_an_archived_decision_becomes_a_binding_as_in_the_working_set() {
        let tree = MemoryTree::from_files([("src/fences/open.rs", "fn open() {}\n")]);
        let storage = migrated_in(
            &tree,
            &[(
                "archive/decisions/decision.fences-twice.md",
                format1(
                    &[
                        "id: decision.fences-twice",
                        "type: decision",
                        "state: superseded",
                        "kind: shape",
                        "title: Fences are parsed twice",
                        "link: code src/fences",
                        "link: code src/gone.rs",
                        "created: 2026-08-01",
                    ],
                    "",
                ),
            )],
        );
        assert_eq!(
            text(&storage, "archive/decisions/decision.fences-twice.md"),
            "---\ntitle: Fences are parsed twice\ncreated: 2026-08-01\npaths:\n  - src/fences/**\n  - src/gone.rs\n---\n"
        );
    }

    #[test]
    fn every_other_field_is_kept_under_its_name_and_declared_for_the_types_that_carry_it() {
        let storage = migrated(&[
            (
                "tasks/task.parse-the-fences.md",
                format1(
                    &[
                        "id: task.parse-the-fences",
                        "type: task",
                        "state: open",
                        "title: Parse the fences",
                        "to: Bob Carter",
                        "blocked-by: task.lexer",
                        "blocked-by: task.grammar",
                        "priority: 1",
                        "hold: waits for the lexer",
                        "created: 2026-09-01",
                        "closed: 2026-09-03",
                    ],
                    "",
                ),
            ),
            (
                "notes/note.parcel-scale.md",
                format1(
                    &[
                        "id: note.parcel-scale",
                        "type: note",
                        "state: active",
                        "title: Parcel scale",
                        "to: Alice Baker",
                        "reviewed-by: Bob Carter",
                        "created: 2026-10-01",
                    ],
                    "",
                ),
            ),
        ]);
        assert_eq!(
            text(&storage, "tasks/task.parse-the-fences.md"),
            "---\ntitle: Parse the fences\ncreated: 2026-09-01\nto: Bob Carter\nblocked-by: task.lexer, task.grammar\npriority: 1\nhold: waits for the lexer\nclosed: 2026-09-03\n---\n"
        );
        assert_eq!(
            text(&storage, "config.toml"),
            "format = 2

[fields.priority]
on = [\"task\"]
values = [\"0\", \"1\", \"2\", \"3\", \"4\"]

[fields.blocked-by]
on = [\"task\"]

[fields.to]
on = [\"task\", \"note\"]

[fields.hold]
on = [\"task\"]

[fields.closed]
on = [\"task\"]

[fields.reviewed-by]
on = [\"note\"]
"
        );
    }

    #[test]
    fn a_value_format_2_would_read_otherwise_is_quoted() {
        assert!(task_with(&["by: Alice: the owner"]).contains("\nauthor: \"Alice: the owner\"\n"));
    }
}

#[test]
fn names_bodies_and_references_are_unchanged() {
    let body = "Supersedes decision.fences-twice; see task.parse-the-fences.\n---\nA line of three dashes stays.\n";
    let storage = migrated(&[(
        "decisions/decision.fences-once.md",
        format1(
            &[
                "id: decision.fences-once",
                "type: decision",
                "state: active",
                "title: Fences are parsed once",
                "supersedes: decision.fences-twice",
                "created: 2026-09-01",
            ],
            body,
        ),
    )]);
    assert!(
        text(&storage, "decisions/decision.fences-once.md")
            .ends_with(&format!("supersedes: decision.fences-twice\n---\n{body}"))
    );
}

mod settings_and_leavings {
    use super::*;

    #[test]
    fn the_settings_become_config_toml_and_the_old_file_names_format_2() {
        let storage = migrated(&[(
            "config",
            "budget: 2000\nscope: mine\ndebt-task-stale: 3\n".to_owned(),
        )]);
        assert_eq!(text(&storage, "config.toml"), "format = 2\n");
        assert_eq!(text(&storage, "config"), "format: 2\n");
    }

    #[test]
    fn a_notebook_without_settings_gets_both_files() {
        let storage = migrated(&[]);
        assert_eq!(text(&storage, "config.toml"), "format = 2\n");
        assert_eq!(text(&storage, "config"), "format: 2\n");
    }

    #[test]
    fn the_files_of_a_0_10_run_are_removed_and_gitignore_names_local() {
        let storage = migrated(&[
            (".lock", String::new()),
            (".sessions.tmp/.gitignore", "*\n".to_owned()),
            (".sessions.tmp/0952.json", "{}\n".to_owned()),
            (".migrations.tmp/journal", "{}\n".to_owned()),
            (
                ".gitignore",
                "# A run's leavings, not the project's history.\n.lock\n*.tmp\n".to_owned(),
            ),
        ]);
        for removed in [
            ".lock",
            ".sessions.tmp/.gitignore",
            ".sessions.tmp/0952.json",
            ".migrations.tmp/journal",
        ] {
            assert!(!storage.exists(removed).unwrap(), "{removed}");
        }
        assert_eq!(text(&storage, ".gitignore"), "local/\n");
    }

    #[test]
    fn a_line_a_team_added_to_gitignore_stays() {
        let storage = migrated(&[(".gitignore", ".lock\n*.tmp\ndrafts/\n".to_owned())]);
        assert_eq!(text(&storage, ".gitignore"), "drafts/\nlocal/\n");
    }
}

#[test]
fn personal_records_of_the_project_move_under_local() {
    let mut notebook = MemoryStorage::new();
    let mut personal = MemoryStorage::from_files([
        (
            "tasks/task.mine.md",
            format1(
                &[
                    "id: task.mine",
                    "type: task",
                    "state: open",
                    "title: Mine",
                    "created: 2026-09-01",
                ],
                "",
            ),
        ),
        (
            "archive/notes/note.old.md",
            format1(
                &[
                    "id: note.old",
                    "type: note",
                    "state: retired",
                    "title: Old",
                    "created: 2026-09-01",
                ],
                "",
            ),
        ),
    ]);
    let plan = migrate::plan(&notebook, Some(&personal), &MemoryTree::new()).unwrap();
    migrate::apply(&mut notebook, Some(&mut personal), &plan).unwrap();
    assert_eq!(
        text(&notebook, "local/tasks/task.mine.md"),
        "---\ntitle: Mine\ncreated: 2026-09-01\n---\n"
    );
    assert!(notebook.exists("local/archive/notes/note.old.md").unwrap());
    assert_eq!(personal.list("tasks").unwrap(), Vec::<String>::new());
    assert_eq!(
        personal.list("archive/notes").unwrap(),
        Vec::<String>::new()
    );
}

/// A storage that fails every write and removal after the first `left`.
struct Stopping {
    files: MemoryStorage,
    left: usize,
}

impl Stopping {
    fn spend(&mut self, path: &str) -> Result<(), anb_core::StorageError> {
        if self.left == 0 {
            return Err(anb_core::StorageError::Io {
                path: path.to_owned(),
                detail: "stopped".to_owned(),
            });
        }
        self.left -= 1;
        Ok(())
    }
}

impl Storage for Stopping {
    fn list(&self, dir: &str) -> Result<Vec<String>, anb_core::StorageError> {
        self.files.list(dir)
    }

    fn read(&self, path: &str) -> Result<String, anb_core::StorageError> {
        self.files.read(path)
    }

    fn write(&mut self, path: &str, content: &str) -> Result<(), anb_core::StorageError> {
        self.spend(path)?;
        self.files.write(path, content)
    }

    fn remove(&mut self, path: &str) -> Result<(), anb_core::StorageError> {
        self.spend(path)?;
        self.files.remove(path)
    }
}

/// Every file of `storage` under the directories a notebook of either
/// format holds, with its text.
fn every_file(storage: &MemoryStorage) -> Vec<(String, String)> {
    let mut directories = vec![String::new()];
    let mut files = Vec::new();
    while let Some(directory) = directories.pop() {
        for path in storage.list(&directory).unwrap() {
            files.push((path.clone(), storage.read(&path).unwrap()));
        }
        for shelf in [
            "tasks",
            "rules",
            "decisions",
            "notes",
            "questions",
            "archive",
            "local",
            ".sessions.tmp",
        ] {
            let nested = if directory.is_empty() {
                shelf.to_owned()
            } else {
                format!("{directory}/{shelf}")
            };
            if directory.matches('/').count() < 2 && !directories.contains(&nested) {
                directories.push(nested);
            }
        }
    }
    files.sort();
    files.dedup();
    files
}

#[test]
fn a_run_stopped_half_way_and_run_again_ends_in_the_notebook_of_a_whole_run() {
    let files = [
        (
            "tasks/task.parse-the-fences.md",
            format1(
                &[
                    "id: task.parse-the-fences",
                    "type: task",
                    "state: closed",
                    "title: Parse the fences",
                    "priority: 2",
                    "created: 2026-09-01",
                ],
                "",
            ),
        ),
        (
            "decisions/decision.fences-once.md",
            format1(
                &[
                    "id: decision.fences-once",
                    "type: decision",
                    "state: active",
                    "kind: rule",
                    "title: Fences are parsed once",
                    "reason: two parsers disagreed",
                    "created: 2026-09-01",
                ],
                "",
            ),
        ),
        (
            "questions/question.who-pays.md",
            format1(
                &[
                    "id: question.who-pays",
                    "type: question",
                    "state: open",
                    "title: Who pays?",
                    "to: Bob Carter",
                    "created: 2026-09-01",
                ],
                "",
            ),
        ),
        ("config", "budget: 2000\n".to_owned()),
        (".lock", String::new()),
        (".gitignore", ".lock\n*.tmp\n".to_owned()),
    ];
    let whole = every_file(&migrated(&files));
    let mut stopped_at = 0;
    loop {
        let mut stopping = Stopping {
            files: MemoryStorage::from_files(files.iter().cloned()),
            left: stopped_at,
        };
        let plan = migrate::plan(&stopping, None, &MemoryTree::new()).unwrap();
        if migrate::apply(&mut stopping, None, &plan).is_ok() {
            break;
        }
        let mut storage = stopping.files;
        let plan = migrate::plan(&storage, None, &MemoryTree::new()).unwrap();
        migrate::apply(&mut storage, None, &plan).unwrap();
        assert_eq!(every_file(&storage), whole, "stopped after {stopped_at}");
        stopped_at += 1;
    }
    assert!(stopped_at > 5, "{stopped_at}");
}

mod directories {
    use super::*;

    fn question(name: &str, state: &str) -> String {
        format1(
            &[
                &format!("id: {name}"),
                "type: question",
                &format!("state: {state}"),
                "title: Who pays?",
                "created: 2026-10-01",
            ],
            "",
        )
    }

    #[test]
    fn the_plan_names_each_directory_its_records_all_leave() {
        let storage = MemoryStorage::from_files([
            (
                "questions/question.who-pays.md",
                question("question.who-pays", "open"),
            ),
            (
                "archive/questions/question.who-paid.md",
                question("question.who-paid", "closed"),
            ),
        ]);
        let plan = migrate::plan(&storage, None, &MemoryTree::new()).unwrap();
        assert_eq!(plan.directories, ["archive/questions", "questions"]);
    }

    #[test]
    fn a_directory_a_record_moves_into_is_not_named() {
        let retired = format1(
            &[
                "id: note.old-meter",
                "type: note",
                "state: retired",
                "title: The old meter",
                "created: 2026-10-01",
            ],
            "",
        );
        let storage = MemoryStorage::from_files([
            ("notes/note.old-meter.md", retired),
            (
                "questions/question.who-pays.md",
                question("question.who-pays", "open"),
            ),
        ]);
        let plan = migrate::plan(&storage, None, &MemoryTree::new()).unwrap();
        assert_eq!(plan.directories, ["questions"]);
    }

    #[test]
    fn a_directory_that_still_holds_a_file_is_not_named() {
        let storage = MemoryStorage::from_files([
            (
                "questions/question.who-pays.md",
                question("question.who-pays", "open"),
            ),
            ("questions/README.md", "Questions wait here.\n".to_owned()),
        ]);
        let plan = migrate::plan(&storage, None, &MemoryTree::new()).unwrap();
        assert_eq!(plan.directories, Vec::<String>::new());
    }
}
