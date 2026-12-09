//! The check of a notebook against the code beside it: every diagnostic of
//! the format, and the status of every binding.

use anb_core::MemoryStorage;
use anb_core::binding::{BadBinding, Lines};
use anb_core::check::{Change, Repair, Warning, check, fix, level};
use anb_core::config::{self, Config, Content, Table, Value};
use anb_core::history::{Commit, History, NoHistory, Removal, Rename, ScriptedHistory};
use anb_core::message::{Changes, Form, Level, Location, Message, Renamed, Span};
use anb_core::notebook::{Notebook, Reference};
use anb_core::record::{Name, Type};
use anb_core::tree::MemoryTree;
use anb_core::{Storage, StorageError};

const DIRECTORY: &str = ".agent-notebook";
const GIT_RS: &str = "crates/anb/src/git.rs";
/// Lines 29 to 35 of `crates/anb/src/git.rs` at cbd2602, and their checksum.
const GIT_RS_TEXT: &[u8] = include_bytes!("vectors/git.rs.txt");
const DEADLINE: &str = "0e574e0c0e6a14d3";
/// The same seven lines below two inserted lines.
const SHIFTED: &[u8] = include_bytes!("vectors/shifted.txt");
/// The same seven lines indented by four spaces.
const INDENTED: &[u8] = include_bytes!("vectors/indented-spaces.txt");
/// The seven lines with `from_secs(2)` changed to `from_secs(5)`.
const FIVE_SECONDS: &[u8] = include_bytes!("vectors/five-seconds.txt");

fn name(text: &str) -> Name {
    Name::parse(text).expect("a valid name")
}

/// A valid record with `extra` lines after `created`, from line 5, and
/// `body` after the frontmatter.
fn record(extra: &str, body: &str) -> String {
    titled("A record", extra, body)
}

fn titled(title: &str, extra: &str, body: &str) -> String {
    format!("---\ntitle: {title}\nauthor: Alice Baker\ncreated: 2026-12-04\n{extra}---\n{body}")
}

/// A record whose `paths` holds `item` on line 6, from column 5.
fn bound(item: &str) -> String {
    record(&format!("paths:\n  - {item}\n"), "")
}

fn lines_item(path: &str, checksum: &str) -> String {
    format!("path: {path}\n    checksum: {checksum}")
}

fn span(file: &str, line: usize, column: usize, length: usize) -> Span {
    Span {
        file: format!("{DIRECTORY}/{file}"),
        line,
        column,
        length,
    }
}

fn load(files: &[(&str, String)]) -> Notebook {
    let storage = MemoryStorage::from_files(files.iter().cloned());
    Notebook::load(&storage, DIRECTORY).expect("the storage answers")
}

fn tree(files: &[(&str, &[u8])]) -> MemoryTree {
    MemoryTree::from_files(files.iter().map(|(path, bytes)| (*path, bytes.to_vec())))
}

fn check_with(
    files: &[(&str, String)],
    code: &MemoryTree,
    history: &impl History,
    config: &Config,
) -> Vec<Message> {
    check(&load(files), code, history, config).expect("the tree answers")
}

/// The diagnostics of `files` beside `code`, without history and with the
/// default settings.
fn diagnostics(files: &[(&str, String)], code: &MemoryTree) -> Vec<Message> {
    check_with(files, code, &NoHistory, &Config::default())
}

fn commit(id: &str, author: &str, date: &str, subject: &str) -> Commit {
    Commit {
        id: id.to_owned(),
        author: author.to_owned(),
        date: date.to_owned(),
        subject: subject.to_owned(),
    }
}

fn lines(first: usize, last: usize) -> Lines {
    Lines::new(first, last).expect("a range")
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
            lines: config::KeyLines::new(),
        },
        Content::Missing,
        |_| Content::Missing,
    )
}

fn strings(items: &[&str]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|item| Value::String((*item).to_owned()))
            .collect(),
    )
}

/// Settings that declare `priority` on tasks with the values 0 to 4.
fn with_priority() -> Config {
    let declaration = Table::from([
        ("on".to_owned(), strings(&["task"])),
        ("values".to_owned(), strings(&["0", "1", "2", "3", "4"])),
    ]);
    let fields = Table::from([("priority".to_owned(), Value::Table(declaration))]);
    let team = Table::from([("fields".to_owned(), Value::Table(fields))]);
    Config::from_layers(
        DIRECTORY,
        false,
        Content::Table {
            table: team,
            lines: config::KeyLines::new(),
        },
        Content::Missing,
        |_| Content::Missing,
    )
}

mod the_real_case {
    use super::*;

    const RULE: &str = "rules/decision.order-delete-leaves-paid-invoices.md";
    const OLD: &str = "src/orders/orders-api.service.ts";
    const NEW: &str = "src/shop/orders/orders-management.service.ts";

    fn rule() -> String {
        format!(
            "---\ntitle: Deleting an order leaves its paid invoices\nauthor: Alice Baker\nagent: claude-code\ncreated: 2026-11-02\npaths:\n  - {OLD}\n---\nAn order's paid invoices stay when the order is deleted.\n"
        )
    }

    fn renamed() -> Commit {
        commit(
            "5b1f3c8a2",
            "Alice Baker",
            "2026-10-26",
            "move orders into the shop library",
        )
    }

    fn history() -> ScriptedHistory {
        ScriptedHistory::new().with_removal(
            OLD,
            Removal {
                commit: renamed(),
                renames: vec![Rename {
                    from: OLD.to_owned(),
                    to: NEW.to_owned(),
                    similarity: 64,
                }],
            },
        )
    }

    #[test]
    fn a_rule_bound_to_a_file_that_git_renamed_has_moved_to_the_new_path() {
        let found = check_with(
            &[(RULE, rule())],
            &tree(&[(NEW, b"export class OrdersManagementService {}\n")]),
            &history(),
            &Config::default(),
        );
        assert_eq!(
            found,
            [Message::Moved {
                record: name("decision.order-delete-leaves-paid-invoices"),
                record_type: Type::Rule,
                at: span(RULE, 7, 5, 32),
                from: OLD.to_owned(),
                places: vec![Location {
                    path: NEW.to_owned(),
                    lines: None,
                }],
                more: 0,
                renamed: Some(Renamed {
                    to: NEW.to_owned(),
                    commit: renamed(),
                    similarity: 64,
                }),
            }]
        );
    }

    #[test]
    fn without_history_the_renamed_file_is_a_failing_binding_with_no_commit() {
        let found = diagnostics(
            &[(RULE, rule())],
            &tree(&[(NEW, b"export class OrdersManagementService {}\n")]),
        );
        assert!(matches!(
            &found[..],
            [Message::Deleted { removed_in: None, pattern: false, path, .. }] if path == OLD
        ));
    }

    #[test]
    fn fix_rewrites_the_renamed_path_and_nothing_else() {
        let mut storage = MemoryStorage::from_files([(RULE, rule())]);
        let notebook = Notebook::load(&storage, DIRECTORY).unwrap();
        let code = tree(&[(NEW, b"export class OrdersManagementService {}\n")]);
        let changes = fix(&mut storage, &notebook, &code, &history()).unwrap();
        assert_eq!(
            changes,
            [Change {
                record: name("decision.order-delete-leaves-paid-invoices"),
                repair: Repair::Rewritten {
                    old: OLD.to_owned(),
                    new: NEW.to_owned(),
                },
            }]
        );
        assert_eq!(storage.read(RULE).unwrap(), rule().replace(OLD, NEW));
    }
}

mod a_binding_to_lines {
    use super::*;

    const DECISION: &str = "decisions/decision.git-answers-in-two-seconds.md";
    const PROCESS: &str = "crates/anb/src/process.rs";

    fn decision() -> String {
        bound(&lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE))
    }

    /// The value of `path`, which a diagnostic about the bound file
    /// underlines.
    fn path_at() -> Span {
        span(DECISION, 6, 11, "crates/anb/src/git.rs#L29-L35".len())
    }

    /// The value of `checksum`, which `modified` underlines.
    fn checksum_at() -> Span {
        span(DECISION, 7, 15, 16)
    }

    fn written() -> Commit {
        commit(
            "9c41d2e",
            "Alice Baker",
            "2026-12-03",
            "record the git deadline",
        )
    }

    fn raised() -> Commit {
        commit(
            "4be1a07",
            "Alice Baker",
            "2026-12-09",
            "raise the git deadline to five seconds",
        )
    }

    #[test]
    fn lines_with_their_checksum_in_place_are_unchanged() {
        let found = diagnostics(&[(DECISION, decision())], &tree(&[(GIT_RS, GIT_RS_TEXT)]));
        assert_eq!(found, []);
    }

    #[test]
    fn lines_shifted_down_the_same_file_are_unchanged() {
        let found = diagnostics(&[(DECISION, decision())], &tree(&[(GIT_RS, SHIFTED)]));
        assert_eq!(found, []);
    }

    #[test]
    fn lines_found_reindented_in_another_file_have_moved_there() {
        let found = diagnostics(&[(DECISION, decision())], &tree(&[(PROCESS, INDENTED)]));
        assert_eq!(
            found,
            [Message::Moved {
                record: name("decision.git-answers-in-two-seconds"),
                record_type: Type::Decision,
                at: path_at(),
                from: "crates/anb/src/git.rs#L29-L35".to_owned(),
                places: vec![Location {
                    path: PROCESS.to_owned(),
                    lines: Some(lines(1, 7)),
                }],
                more: 0,
                renamed: None,
            }]
        );
    }

    #[test]
    fn lines_found_in_five_files_list_three_places_and_count_two() {
        let copies = ["a.rs", "b.rs", "c.rs", "d.rs", "e.rs"];
        let files: Vec<(&str, &[u8])> = copies.iter().map(|path| (*path, INDENTED)).collect();
        let found = diagnostics(&[(DECISION, decision())], &tree(&files));
        let [Message::Moved { places, more, .. }] = &found[..] else {
            panic!("the lines have moved: {found:?}");
        };
        let paths: Vec<&str> = places.iter().map(|place| place.path.as_str()).collect();
        assert_eq!(paths, ["a.rs", "b.rs", "c.rs"]);
        assert_eq!(*more, 2);
    }

    #[test]
    fn lines_found_in_three_files_list_as_many_places_as_the_settings_allow() {
        let copies = ["a.rs", "b.rs", "c.rs"];
        let files: Vec<(&str, &[u8])> = copies.iter().map(|path| (*path, INDENTED)).collect();
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&files),
            &NoHistory,
            &config(&[("messages.max-items", Value::Integer(1))]),
        );
        let [Message::Moved { places, more, .. }] = &found[..] else {
            panic!("the lines have moved: {found:?}");
        };
        let paths: Vec<&str> = places.iter().map(|place| place.path.as_str()).collect();
        assert_eq!(paths, ["a.rs"]);
        assert_eq!(*more, 2);
    }

    #[test]
    fn changed_lines_in_their_file_are_modified_with_the_commits_since_the_record() {
        let history = ScriptedHistory::new()
            .with_last_commit(&format!("{DIRECTORY}/{DECISION}"), written())
            .with_commits_since(GIT_RS, "9c41d2e", vec![raised()]);
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&[(GIT_RS, FIVE_SECONDS)]),
            &history,
            &Config::default(),
        );
        assert_eq!(
            found,
            [Message::Modified {
                record: name("decision.git-answers-in-two-seconds"),
                record_type: Type::Decision,
                at: checksum_at(),
                path: GIT_RS.to_owned(),
                renamed: None,
                changes: Some(Changes {
                    since: "9c41d2e".to_owned(),
                    commits: vec![raised()],
                    count: 1,
                }),
            }]
        );
    }

    #[test]
    fn changed_lines_without_history_are_modified_with_no_commits() {
        let found = diagnostics(&[(DECISION, decision())], &tree(&[(GIT_RS, FIVE_SECONDS)]));
        assert!(matches!(
            &found[..],
            [Message::Modified {
                changes: None,
                renamed: None,
                ..
            }]
        ));
    }

    #[test]
    fn changed_lines_of_a_renamed_file_are_modified_under_the_new_path() {
        let new = "crates/anb/src/git/process.rs";
        let moved_in = commit("51c0e2a", "Alice Baker", "2026-12-05", "split git.rs");
        let history = ScriptedHistory::new().with_removal(
            GIT_RS,
            Removal {
                commit: moved_in.clone(),
                renames: vec![Rename {
                    from: GIT_RS.to_owned(),
                    to: new.to_owned(),
                    similarity: 88,
                }],
            },
        );
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&[(new, FIVE_SECONDS)]),
            &history,
            &Config::default(),
        );
        assert!(matches!(
            &found[..],
            [Message::Modified { path, renamed: Some(Renamed { to, commit, similarity: 88 }), .. }]
                if path == new && to == new && *commit == moved_in
        ));
    }

    #[test]
    fn lines_whose_file_is_gone_and_found_nowhere_are_deleted_in_the_commit_that_removed_it() {
        let removed = commit("7d02c1e", "Bob Carter", "2026-11-20", "drop git.rs");
        let history = ScriptedHistory::new().with_removal(
            GIT_RS,
            Removal {
                commit: removed.clone(),
                renames: Vec::new(),
            },
        );
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&[]),
            &history,
            &Config::default(),
        );
        assert_eq!(
            found,
            [Message::Deleted {
                record: name("decision.git-answers-in-two-seconds"),
                record_type: Type::Decision,
                at: path_at(),
                path: GIT_RS.to_owned(),
                pattern: false,
                removed_in: Some(removed),
            }]
        );
    }

    #[test]
    fn a_long_list_of_commits_names_three_and_counts_them_all() {
        let commits: Vec<Commit> = (1..=5)
            .map(|n| {
                commit(
                    &format!("000000{n}"),
                    "Alice Baker",
                    "2026-12-0{n}",
                    "change",
                )
            })
            .collect();
        let history = ScriptedHistory::new()
            .with_last_commit(&format!("{DIRECTORY}/{DECISION}"), written())
            .with_commits_since(GIT_RS, "9c41d2e", commits.clone());
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&[(GIT_RS, FIVE_SECONDS)]),
            &history,
            &Config::default(),
        );
        assert!(matches!(
            &found[..],
            [Message::Modified { changes: Some(Changes { commits: shown, count: 5, .. }), .. }]
                if *shown == commits[..3]
        ));
    }

    #[test]
    fn a_list_of_commits_names_as_many_as_the_settings_allow_and_counts_them_all() {
        let commits: Vec<Commit> = (1..=5)
            .map(|n| {
                commit(
                    &format!("000000{n}"),
                    "Alice Baker",
                    "2026-12-0{n}",
                    "change",
                )
            })
            .collect();
        let history = ScriptedHistory::new()
            .with_last_commit(&format!("{DIRECTORY}/{DECISION}"), written())
            .with_commits_since(GIT_RS, "9c41d2e", commits.clone());
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&[(GIT_RS, FIVE_SECONDS)]),
            &history,
            &config(&[("messages.max-items", Value::Integer(4))]),
        );
        assert!(matches!(
            &found[..],
            [Message::Modified { changes: Some(Changes { commits: shown, count: 5, .. }), .. }]
                if *shown == commits[..4]
        ));
    }

    #[test]
    fn a_chain_of_renames_that_ends_at_a_missing_path_is_deleted_with_no_commit() {
        let renamed_in = commit("51c0e2a", "Alice Baker", "2026-12-05", "rename git.rs");
        let history = ScriptedHistory::new().with_removal(
            GIT_RS,
            Removal {
                commit: renamed_in,
                renames: vec![Rename {
                    from: GIT_RS.to_owned(),
                    to: "crates/anb/src/vcs.rs".to_owned(),
                    similarity: 90,
                }],
            },
        );
        let found = check_with(
            &[(DECISION, decision())],
            &tree(&[]),
            &history,
            &Config::default(),
        );
        assert!(matches!(
            &found[..],
            [Message::Deleted { path, removed_in: None, .. }] if path == GIT_RS
        ));
    }

    #[test]
    fn without_history_the_lines_give_the_same_statuses_and_no_commit() {
        let files = [(DECISION, decision())];
        let cases = [
            (tree(&[(GIT_RS, GIT_RS_TEXT)]), "unchanged"),
            (tree(&[(PROCESS, INDENTED)]), "moved"),
            (tree(&[(GIT_RS, FIVE_SECONDS)]), "modified"),
            (tree(&[]), "deleted"),
        ];
        for (code, status) in cases {
            let found = diagnostics(&files, &code);
            let seen = match &found[..] {
                [] => "unchanged",
                [Message::Moved { renamed: None, .. }] => "moved",
                [
                    Message::Modified {
                        changes: None,
                        renamed: None,
                        ..
                    },
                ] => "modified",
                [
                    Message::Deleted {
                        removed_in: None, ..
                    },
                ] => "deleted",
                _ => panic!("{found:?}"),
            };
            assert_eq!(seen, status);
        }
    }

    #[test]
    fn a_file_with_a_zero_byte_near_its_start_is_not_searched() {
        let mut binary = b"\0".to_vec();
        binary.extend_from_slice(INDENTED);
        let found = diagnostics(
            &[(DECISION, decision())],
            &tree(&[("assets/blob.bin", &binary)]),
        );
        assert!(matches!(&found[..], [Message::Deleted { .. }]));
    }

    #[test]
    fn a_copy_of_the_lines_inside_the_notebook_is_not_a_place() {
        let copy = format!("{DIRECTORY}/notes/note.copy.md");
        let found = diagnostics(&[(DECISION, decision())], &tree(&[(&copy, INDENTED)]));
        assert!(matches!(&found[..], [Message::Deleted { .. }]));
    }
}

mod a_binding_to_a_pattern {
    use super::*;

    const NOTE: &str = "notes/note.carts-total.md";

    fn no_file_at_all() -> MemoryTree {
        tree(&[("README.md", b"# The repository\n")])
    }

    #[test]
    fn a_plain_path_to_a_file_that_exists_is_unchanged() {
        let found = diagnostics(&[(NOTE, bound(GIT_RS))], &tree(&[(GIT_RS, GIT_RS_TEXT)]));
        assert_eq!(found, []);
    }

    #[test]
    fn a_pattern_that_matches_a_file_is_unchanged() {
        let found = diagnostics(
            &[(NOTE, bound("\"src/**/*.guard.ts\""))],
            &tree(&[("src/carts/carts.guard.ts", b"guard\n")]),
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_directory_whose_files_git_renamed_into_one_directory_has_moved_there() {
        let removal = Removal {
            commit: commit("3f1aa20", "Bob Carter", "2026-11-12", "move carts"),
            renames: vec![
                Rename {
                    from: "src/carts/a.ts".to_owned(),
                    to: "src/payment/carts/a.ts".to_owned(),
                    similarity: 100,
                },
                Rename {
                    from: "src/carts/b.ts".to_owned(),
                    to: "src/payment/carts/b.ts".to_owned(),
                    similarity: 96,
                },
            ],
        };
        let history = ScriptedHistory::new().with_removal("src/carts", removal);
        let found = check_with(
            &[(NOTE, bound("src/carts/**"))],
            &tree(&[
                ("src/payment/carts/a.ts", b"a\n"),
                ("src/payment/carts/b.ts", b"b\n"),
            ]),
            &history,
            &Config::default(),
        );
        let [Message::Moved { places, .. }] = &found[..] else {
            panic!("the directory has moved: {found:?}");
        };
        assert_eq!(
            places,
            &[Location {
                path: "src/payment/carts/**".to_owned(),
                lines: None,
            }]
        );
    }

    #[test]
    fn a_rename_outside_the_directory_in_the_same_commit_leaves_it_moved() {
        let rename = |from: &str, to: &str| Rename {
            from: from.to_owned(),
            to: to.to_owned(),
            similarity: 100,
        };
        let removal = Removal {
            commit: commit("3f1aa20", "Bob Carter", "2026-11-12", "move carts"),
            renames: vec![
                rename("src/carts/a.ts", "src/payment/carts/a.ts"),
                rename("README.txt", "README.md"),
            ],
        };
        let history = ScriptedHistory::new().with_removal("src/carts", removal);
        let found = check_with(
            &[(NOTE, bound("src/carts/**"))],
            &tree(&[("src/payment/carts/a.ts", b"a\n")]),
            &history,
            &Config::default(),
        );
        assert!(matches!(
            &found[..],
            [Message::Moved { places, .. }] if places[0].path == "src/payment/carts/**"
        ));
    }

    #[test]
    fn a_pattern_that_matches_no_file_is_deleted() {
        let found = diagnostics(&[(NOTE, bound("\"src/**/*.guard.ts\""))], &no_file_at_all());
        assert_eq!(
            found,
            [Message::Deleted {
                record: name("note.carts-total"),
                record_type: Type::Note,
                at: span(NOTE, 6, 5, 19),
                path: "src/**/*.guard.ts".to_owned(),
                pattern: true,
                removed_in: None,
            }]
        );
    }

    #[test]
    fn a_plain_path_git_deleted_is_deleted_in_that_commit() {
        let path = "src/catalog/catalog.constants.ts";
        let removed = commit("7d02c1e", "Bob Carter", "2026-11-20", "drop the constants");
        let history = ScriptedHistory::new().with_removal(
            path,
            Removal {
                commit: removed.clone(),
                renames: Vec::new(),
            },
        );
        let found = check_with(
            &[(NOTE, bound(path))],
            &no_file_at_all(),
            &history,
            &Config::default(),
        );
        assert!(matches!(
            &found[..],
            [Message::Deleted { removed_in: Some(commit), pattern: false, .. }] if *commit == removed
        ));
    }

    #[test]
    fn renames_are_followed_to_the_path_that_exists() {
        let rename = |from: &str, to: &str, id: &str| Removal {
            commit: commit(id, "Alice Baker", "2026-11-01", "rename"),
            renames: vec![Rename {
                from: from.to_owned(),
                to: to.to_owned(),
                similarity: 90,
            }],
        };
        let history = ScriptedHistory::new()
            .with_removal("src/a.ts", rename("src/a.ts", "src/b.ts", "1111111"))
            .with_removal("src/b.ts", rename("src/b.ts", "src/c.ts", "2222222"));
        let found = check_with(
            &[(NOTE, bound("src/a.ts"))],
            &tree(&[("src/c.ts", b"c\n")]),
            &history,
            &Config::default(),
        );
        let [Message::Moved { places, .. }] = &found[..] else {
            panic!("the file has moved: {found:?}");
        };
        assert_eq!(places[0].path, "src/c.ts");
    }

    #[test]
    fn renames_that_return_to_a_path_already_asked_about_end_as_deleted() {
        let rename = |from: &str, to: &str| Removal {
            commit: commit("1111111", "Alice Baker", "2026-11-01", "rename"),
            renames: vec![Rename {
                from: from.to_owned(),
                to: to.to_owned(),
                similarity: 90,
            }],
        };
        let history = ScriptedHistory::new()
            .with_removal("src/a.ts", rename("src/a.ts", "src/b.ts"))
            .with_removal("src/b.ts", rename("src/b.ts", "src/a.ts"));
        let found = check_with(
            &[(NOTE, bound("src/a.ts"))],
            &no_file_at_all(),
            &history,
            &Config::default(),
        );
        assert!(matches!(&found[..], [Message::Deleted { .. }]));
    }
}

mod the_shape_of_records {
    use super::*;

    #[test]
    fn a_file_without_a_frontmatter_is_reported() {
        let found = diagnostics(
            &[(
                "notes/note.strategy.md",
                "The strategy has three layers.\n".to_owned(),
            )],
            &tree(&[]),
        );
        assert!(matches!(&found[..], [Message::NoFrontmatter { .. }]));
    }

    #[test]
    fn a_frontmatter_line_that_is_not_a_field_is_bad_frontmatter() {
        let found = diagnostics(
            &[("notes/note.strategy.md", record("just words\n", ""))],
            &tree(&[]),
        );
        assert!(matches!(&found[..], [Message::BadFrontmatter { .. }]));
    }

    #[test]
    fn a_file_named_outside_word_dot_slug_is_a_bad_name() {
        let found = diagnostics(&[("notes/Strategy.md", record("", ""))], &tree(&[]));
        assert!(matches!(&found[..], [Message::BadName { .. }]));
    }

    #[test]
    fn one_name_in_the_working_set_and_the_archive_is_a_duplicate_name() {
        let found = diagnostics(
            &[
                ("notes/note.strategy.md", record("", "")),
                ("archive/notes/note.strategy.md", record("", "")),
            ],
            &tree(&[]),
        );
        assert!(matches!(&found[..], [Message::DuplicateName { .. }]));
    }

    #[test]
    fn a_record_without_a_title_misses_a_field() {
        let text = "---\nauthor: Alice Baker\ncreated: 2026-12-04\n---\n".to_owned();
        let found = diagnostics(&[("notes/note.strategy.md", text)], &tree(&[]));
        assert!(matches!(&found[..], [Message::MissingField { field, .. }] if field == "title"));
    }

    #[test]
    fn a_date_in_another_form_is_a_bad_value() {
        let text = "---\ntitle: A record\nauthor: Alice Baker\ncreated: 03.11.2026\n---\n";
        let found = diagnostics(&[("notes/note.strategy.md", text.to_owned())], &tree(&[]));
        assert!(matches!(
            &found[..],
            [Message::BadValue {
                form: Form::Date,
                ..
            }]
        ));
    }

    #[test]
    fn a_declared_field_with_a_value_it_does_not_declare_is_a_bad_value() {
        let task = "tasks/task.failed-payment-loses-carts.md";
        let found = check_with(
            &[(task, record("priority: 7\n", ""))],
            &tree(&[]),
            &NoHistory,
            &with_priority(),
        );
        assert_eq!(
            found,
            [Message::BadValue {
                record: name("task.failed-payment-loses-carts"),
                at: span(task, 5, 11, 1),
                field: "priority".to_owned(),
                value: "7".to_owned(),
                form: Form::OneOf,
                values: ["0", "1", "2", "3", "4"].map(str::to_owned).to_vec(),
                settings: Some(format!("{DIRECTORY}/config.toml")),
            }]
        );
    }

    #[test]
    fn paths_on_a_task_is_a_misplaced_field() {
        let task = "tasks/task.failed-payment-loses-carts.md";
        let found = diagnostics(&[(task, bound(GIT_RS))], &tree(&[(GIT_RS, GIT_RS_TEXT)]));
        assert_eq!(
            found,
            [Message::MisplacedField {
                record: name("task.failed-payment-loses-carts"),
                at: span(task, 5, 1, 5),
                field: "paths".to_owned(),
                record_type: Type::Task,
                declared_on: None,
            }]
        );
    }

    #[test]
    fn a_declared_field_on_a_type_it_is_not_declared_for_is_misplaced() {
        let note = "notes/note.carts-total.md";
        let found = check_with(
            &[(note, record("priority: 2\n", ""))],
            &tree(&[]),
            &NoHistory,
            &with_priority(),
        );
        assert!(matches!(
            &found[..],
            [Message::MisplacedField { record_type: Type::Note, declared_on: Some(on), .. }] if on == &["task"]
        ));
    }

    #[test]
    fn a_mistyped_field_is_unknown_and_names_the_declared_field_near_it() {
        let task = "tasks/task.failed-payment-loses-carts.md";
        let found = check_with(
            &[(task, record("priorty: 1\n", ""))],
            &tree(&[]),
            &NoHistory,
            &with_priority(),
        );
        assert_eq!(
            found,
            [Message::UnknownField {
                record: name("task.failed-payment-loses-carts"),
                at: span(task, 5, 1, 7),
                field: "priorty".to_owned(),
                near: Some("priority".to_owned()),
                settings: Some(format!("{DIRECTORY}/config.toml")),
            }]
        );
    }

    #[test]
    fn a_field_far_from_every_name_is_unknown_with_nothing_near() {
        let found = diagnostics(
            &[("notes/note.carts-total.md", record("colour: blue\n", ""))],
            &tree(&[]),
        );
        assert!(matches!(
            &found[..],
            [Message::UnknownField { near: None, .. }]
        ));
    }
}

mod references {
    use super::*;

    const NOTE: &str = "notes/note.carts-total.md";

    #[test]
    fn a_task_field_that_names_no_record_is_a_missing_record() {
        let found = diagnostics(&[(NOTE, record("task: task.gone\n", ""))], &tree(&[]));
        assert_eq!(
            found,
            [Message::MissingRecord {
                record: name("note.carts-total"),
                at: span(NOTE, 5, 7, 9),
                reference: Reference::Task,
                target: name("task.gone"),
            }]
        );
    }

    #[test]
    fn a_link_to_a_record_in_the_archive_is_not_missing() {
        let found = diagnostics(
            &[
                (NOTE, record("links:\n  - task.done\n", "")),
                ("archive/tasks/task.done.md", record("", "")),
            ],
            &tree(&[]),
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_body_that_mentions_no_record_is_a_missing_mention() {
        let found = diagnostics(
            &[(NOTE, record("", "Settled in decision.gone, see there.\n"))],
            &tree(&[]),
        );
        assert_eq!(
            found,
            [Message::MissingMention {
                record: name("note.carts-total"),
                at: span(NOTE, 6, 12, 13),
                target: name("decision.gone"),
            }]
        );
    }

    #[test]
    fn a_link_to_a_path_that_does_not_exist_is_a_missing_link() {
        let found = diagnostics(
            &[(
                NOTE,
                record("links:\n  - docs/gone.md\n  - https://example.com/x\n", ""),
            )],
            &tree(&[]),
        );
        assert_eq!(
            found,
            [Message::MissingLink {
                record: name("note.carts-total"),
                at: span(NOTE, 6, 5, 12),
                target: "docs/gone.md".to_owned(),
            }]
        );
    }

    #[test]
    fn a_link_to_a_directory_that_exists_is_not_missing() {
        let found = diagnostics(
            &[(NOTE, record("links:\n  - ./docs\n", ""))],
            &tree(&[("docs/index.md", b"# Docs\n")]),
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_committed_record_that_refers_to_a_local_one_is_a_local_reference() {
        let found = diagnostics(
            &[
                ("local/tasks/task.compare-vendors.md", record("", "")),
                (NOTE, record("task: task.compare-vendors\n", "")),
            ],
            &tree(&[]),
        );
        assert!(matches!(&found[..], [Message::LocalReference { .. }]));
    }

    #[test]
    fn two_tasks_that_name_each_other_as_parent_are_one_cycle() {
        let found = diagnostics(
            &[
                ("tasks/task.a.md", record("task: task.b\n", "")),
                ("tasks/task.b.md", record("task: task.a\n", "")),
            ],
            &tree(&[]),
        );
        assert_eq!(
            found,
            [Message::Cycle {
                record: name("task.a"),
                at: span("tasks/task.a.md", 5, 7, 6),
                reference: Reference::Task,
                names: vec![name("task.a"), name("task.b"), name("task.a")],
            }]
        );
    }

    #[test]
    fn a_record_of_the_working_set_superseded_by_another_is_reported() {
        let found = diagnostics(
            &[
                ("decisions/decision.old.md", record("", "")),
                (
                    "decisions/decision.new.md",
                    record("supersedes: decision.old\n", ""),
                ),
            ],
            &tree(&[]),
        );
        assert_eq!(
            found,
            [Message::Superseded {
                record: name("decision.old"),
                file: format!("{DIRECTORY}/decisions/decision.old.md"),
                by: name("decision.new"),
            }]
        );
    }

    #[test]
    fn two_records_that_supersede_one_archived_record_are_superseded_twice() {
        let target = "decision.shipping-fallback-order";
        let by_price = "decisions/decision.shipping-falls-back-by-price.md";
        let by_latency = "decisions/decision.shipping-falls-back-by-latency.md";
        let supersedes = format!("supersedes: {target}\n");
        let found = diagnostics(
            &[
                (by_price, record(&supersedes, "")),
                (by_latency, record(&supersedes, "")),
                (
                    "archive/decisions/decision.shipping-fallback-order.md",
                    record("", ""),
                ),
            ],
            &tree(&[]),
        );
        assert_eq!(
            found,
            [Message::SupersededTwice {
                record: name("decision.shipping-falls-back-by-latency"),
                at: span(by_latency, 5, 13, target.len()),
                target: name(target),
                also: vec![span(by_price, 5, 13, target.len())],
            }]
        );
    }
}

mod the_items_of_paths {
    use super::*;

    const NOTE: &str = "notes/note.carts-total.md";

    #[test]
    fn a_pattern_that_ends_in_a_slash_is_a_bad_binding() {
        let found = diagnostics(
            &[(NOTE, bound("src/carts/"))],
            &tree(&[("src/carts/a.ts", b"a\n")]),
        );
        assert_eq!(
            found,
            [Message::BadBinding {
                record: name("note.carts-total"),
                at: span(NOTE, 6, 5, 10),
                problem: BadBinding::TrailingSlash {
                    pattern: "src/carts/**".to_owned(),
                },
            }]
        );
    }

    #[test]
    fn a_rule_bound_to_lines_is_a_rule_with_lines() {
        let rule = "rules/rule.git-deadline.md";
        let found = diagnostics(
            &[(
                rule,
                bound(&lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE)),
            )],
            &tree(&[(GIT_RS, GIT_RS_TEXT)]),
        );
        assert!(matches!(&found[..], [Message::RuleWithLines { .. }]));
    }

    #[test]
    fn lines_without_a_checksum_have_no_checksum() {
        let found = diagnostics(
            &[(NOTE, bound(&format!("{GIT_RS}#L29-L35")))],
            &tree(&[(GIT_RS, GIT_RS_TEXT)]),
        );
        assert_eq!(
            found,
            [Message::NoChecksum {
                record: name("note.carts-total"),
                at: span(NOTE, 6, 5, 29),
                path: GIT_RS.to_owned(),
                lines: lines(29, 35),
            }]
        );
    }
}

mod the_notebook_as_a_whole {
    use super::*;

    /// Eleven rules without paths, whose title lines total 650 characters:
    /// each line is two spaces, the title and a line end.
    const TITLES: [&str; 11] = [
        "An order total is computed once, at checkout, and stored as paid",
        "A refund names the payment it returns, never the order alone",
        "A price is kept in whole cents",
        "A cart migration never drops a line item",
        "The shop shows prices in the currency of the buyer, and stored prices stay in euros",
        "A new payment provider is one adapter behind the gateway",
        "Every discount code gets an end date before it is published to buyers",
        "Do not change the tax tables without the accountant's sign-off",
        "A coupon applies to one cart only",
        "Every endpoint of the cart answers within two hundred ms",
        "Do not deploy the shop on a Friday afternoon or a public holiday",
    ];

    fn rules(titles: &[&str]) -> Vec<(String, String)> {
        titles
            .iter()
            .enumerate()
            .map(|(index, title)| {
                (
                    format!("rules/rule.r{index}.md"),
                    titled(&format!("\"{title}\""), "", ""),
                )
            })
            .collect()
    }

    fn with_limit(rules: i64) -> Config {
        config(&[("session-start.rules-max-characters", Value::Integer(rules))])
    }

    fn found(files: &[(String, String)], config: &Config) -> Vec<Message> {
        let files: Vec<(&str, String)> = files
            .iter()
            .map(|(path, text)| (path.as_str(), text.clone()))
            .collect();
        check_with(&files, &tree(&[]), &NoHistory, config)
    }

    #[test]
    fn title_lines_of_the_rules_without_paths_over_the_limit_are_reported() {
        assert_eq!(
            found(&rules(&TITLES), &with_limit(649)),
            [Message::RulesOverLimit {
                directory: format!("{DIRECTORY}/rules/"),
                settings: format!("{DIRECTORY}/config.toml"),
                size: 650,
                limit: 649,
                rules: 11,
            }]
        );
    }

    #[test]
    fn title_lines_that_reach_the_limit_exactly_pass() {
        assert_eq!(found(&rules(&TITLES), &with_limit(650)), []);
    }

    #[test]
    fn a_rule_bound_to_paths_is_not_counted() {
        let mut files = rules(&TITLES);
        files.push((
            "rules/rule.bound.md".to_owned(),
            titled(&"x".repeat(200), "paths:\n  - \"*.md\"\n", ""),
        ));
        let files: Vec<(&str, String)> = files
            .iter()
            .map(|(path, text)| (path.as_str(), text.clone()))
            .collect();
        let found = check_with(
            &files,
            &tree(&[("README.md", b"# The repository\n")]),
            &NoHistory,
            &with_limit(650),
        );
        assert_eq!(found, []);
    }

    #[test]
    fn with_the_default_limit_title_lines_of_ten_thousand_characters_pass_and_longer_ones_are_reported()
     {
        let title = "t".repeat(97);
        let many: Vec<&str> = std::iter::repeat_n(title.as_str(), 100).collect();
        assert_eq!(found(&rules(&many), &Config::default()), []);
        let more: Vec<&str> = std::iter::repeat_n(title.as_str(), 101).collect();
        assert!(matches!(
            &found(&rules(&more), &Config::default())[..],
            [Message::RulesOverLimit {
                size: 10_100,
                limit: 10_000,
                rules: 101,
                ..
            }]
        ));
    }

    #[test]
    fn two_open_tasks_that_name_one_branch_share_it() {
        let branch = "branch: fix/low-stock-warning\n";
        let found = diagnostics(
            &[
                ("tasks/task.a.md", record(branch, "")),
                ("tasks/task.b.md", record(branch, "")),
                ("archive/tasks/task.c.md", record(branch, "")),
            ],
            &tree(&[]),
        );
        assert_eq!(
            found,
            [Message::SharedBranch {
                record: name("task.a"),
                at: span("tasks/task.a.md", 5, 9, 21),
                other: name("task.b"),
                branch: "fix/low-stock-warning".to_owned(),
            }]
        );
    }

    #[test]
    fn a_settings_problem_is_reported_with_the_notebook() {
        let found = check_with(
            &[],
            &tree(&[]),
            &NoHistory,
            &config(&[("prompt.max-record", Value::Integer(1))]),
        );
        assert!(matches!(&found[..], [Message::BadConfig { .. }]));
    }

    #[test]
    fn the_archive_is_checked_for_its_files_and_nothing_else() {
        let found = diagnostics(
            &[(
                "archive/decisions/decision.old.md",
                record(
                    "task: task.gone\npriorty: 1\npaths:\n  - libs/gone.ts\n",
                    "See decision.gone.\n",
                ),
            )],
            &tree(&[]),
        );
        assert_eq!(found, []);
    }
}

mod levels {
    use super::*;

    fn missing_link() -> Vec<(&'static str, String)> {
        vec![(
            "notes/note.carts-total.md",
            record("links:\n  - docs/gone.md\n", ""),
        )]
    }

    #[test]
    fn a_warning_in_check_allow_is_not_reported() {
        let settings = config(&[("check.allow", strings(&["missing-link"]))]);
        assert_eq!(settings.check.allow, [Warning::MissingLink]);
        let found = check_with(&missing_link(), &tree(&[]), &NoHistory, &settings);
        assert_eq!(found, []);
    }

    #[test]
    fn a_warning_in_check_deny_is_an_error() {
        let settings = config(&[("check.deny", strings(&["missing-link"]))]);
        let found = check_with(&missing_link(), &tree(&[]), &NoHistory, &settings);
        assert_eq!(found.len(), 1);
        assert_eq!(level(&found[0], &settings), Some(Level::Error));
    }

    #[test]
    fn a_warning_in_both_check_allow_and_check_deny_is_an_error() {
        let settings = config(&[
            ("check.allow", strings(&["missing-link"])),
            ("check.deny", strings(&["missing-link"])),
        ]);
        let found = check_with(&missing_link(), &tree(&[]), &NoHistory, &settings);
        assert_eq!(found.len(), 1);
        assert_eq!(level(&found[0], &settings), Some(Level::Error));
    }

    #[test]
    fn a_warning_by_default_is_a_warning() {
        let found = diagnostics(&missing_link(), &tree(&[]));
        assert_eq!(level(&found[0], &Config::default()), Some(Level::Warning));
    }

    #[test]
    fn an_error_code_in_check_allow_is_a_bad_setting_and_the_error_stays() {
        let settings = config(&[("check.allow", strings(&["deleted"]))]);
        let found = check_with(
            &[("notes/note.carts-total.md", bound("libs/gone.ts"))],
            &tree(&[]),
            &NoHistory,
            &settings,
        );
        assert!(matches!(
            &found[..],
            [Message::BadConfig { .. }, Message::Deleted { .. }]
        ));
    }
}

mod repairs {
    use super::*;

    const NOTE: &str = "notes/note.carts-total.md";

    fn fixed(files: &[(&str, String)], code: &MemoryTree) -> (Vec<Change>, MemoryStorage) {
        let mut storage = MemoryStorage::from_files(files.iter().cloned());
        let notebook = Notebook::load(&storage, DIRECTORY).unwrap();
        let changes = fix(&mut storage, &notebook, code, &NoHistory).unwrap();
        (changes, storage)
    }

    #[test]
    fn fix_rewrites_a_slash_at_the_end_and_moved_lines_and_leaves_failing_bindings_alone() {
        let before = record(
            &format!(
                "tags: carts\npaths:\n  - src/carts/\n  - {}\n  - libs/gone.ts\n  - {}\n",
                lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE),
                lines_item("crates/anb/src/hook.rs#L1-L7", "1d88b55b8ed39a82"),
            ),
            "The total counts carts.\n",
        );
        let code = tree(&[
            ("src/carts/a.ts", b"a\n"),
            ("crates/anb/src/process.rs", INDENTED),
            ("crates/anb/src/hook.rs", FIVE_SECONDS),
        ]);
        let (changes, storage) = fixed(&[(NOTE, before.clone())], &code);
        let after = before.replace("src/carts/\n", "src/carts/**\n").replace(
            "crates/anb/src/git.rs#L29-L35",
            "crates/anb/src/process.rs#L1-L7",
        );
        assert_eq!(storage.read(NOTE).unwrap(), after);
        assert_eq!(
            changes,
            [
                Change {
                    record: name("note.carts-total"),
                    repair: Repair::Rewritten {
                        old: "src/carts/".to_owned(),
                        new: "src/carts/**".to_owned(),
                    },
                },
                Change {
                    record: name("note.carts-total"),
                    repair: Repair::Rewritten {
                        old: "crates/anb/src/git.rs#L29-L35".to_owned(),
                        new: "crates/anb/src/process.rs#L1-L7".to_owned(),
                    },
                },
            ]
        );
    }

    #[test]
    fn fix_refreshes_the_numbers_of_lines_that_shifted() {
        let before = bound(&lines_item(&format!("{GIT_RS}#L1-L7"), DEADLINE));
        let (_, storage) = fixed(&[(NOTE, before.clone())], &tree(&[(GIT_RS, SHIFTED)]));
        assert_eq!(
            storage.read(NOTE).unwrap(),
            before.replace("#L1-L7", "#L3-L9")
        );
    }

    #[test]
    fn fix_computes_the_checksum_of_lines_written_without_one() {
        let before = bound(&format!("{GIT_RS}#L29-L35"));
        let (changes, storage) = fixed(&[(NOTE, before)], &tree(&[(GIT_RS, GIT_RS_TEXT)]));
        assert_eq!(
            storage.read(NOTE).unwrap(),
            bound(&lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE))
        );
        assert_eq!(
            changes[0].repair,
            Repair::Checksum {
                binding: format!("{GIT_RS}#L29-L35"),
                checksum: DEADLINE.parse().unwrap(),
            }
        );
    }

    #[test]
    fn fix_archives_a_record_of_the_working_set_that_another_supersedes() {
        let old = record("", "The old way.\n");
        let (changes, storage) = fixed(
            &[
                ("decisions/decision.old.md", old.clone()),
                (
                    "decisions/decision.new.md",
                    record("supersedes: decision.old\n", ""),
                ),
            ],
            &tree(&[]),
        );
        assert!(!storage.exists("decisions/decision.old.md").unwrap());
        assert_eq!(
            storage.read("archive/decisions/decision.old.md").unwrap(),
            old
        );
        assert_eq!(
            changes,
            [Change {
                record: name("decision.old"),
                repair: Repair::Archived {
                    by: name("decision.new")
                },
            }]
        );
    }

    /// A storage that counts the writes and removals made through it.
    struct Counting {
        files: MemoryStorage,
        writes: usize,
    }

    impl Storage for Counting {
        fn list(&self, dir: &str) -> Result<Vec<String>, StorageError> {
            self.files.list(dir)
        }

        fn read(&self, path: &str) -> Result<String, StorageError> {
            self.files.read(path)
        }

        fn write(&mut self, path: &str, content: &str) -> Result<(), StorageError> {
            self.writes += 1;
            self.files.write(path, content)
        }

        fn remove(&mut self, path: &str) -> Result<(), StorageError> {
            self.writes += 1;
            self.files.remove(path)
        }
    }

    /// The changes and the number of writes `fix` makes.
    fn writes(files: &[(&str, String)], code: &MemoryTree) -> (Vec<Change>, usize) {
        let mut storage = Counting {
            files: MemoryStorage::from_files(files.iter().cloned()),
            writes: 0,
        };
        let notebook = Notebook::load(&storage, DIRECTORY).unwrap();
        let changes = fix(&mut storage, &notebook, code, &NoHistory).unwrap();
        (changes, storage.writes)
    }

    #[test]
    fn a_notebook_with_nothing_to_repair_is_not_written() {
        let text = record(
            &format!(
                "paths:\n  - {}\n  - {}\n  - libs/gone.ts\n",
                lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE),
                lines_item("crates/anb/src/hook.rs#L1-L7", "1d88b55b8ed39a82"),
            ),
            "",
        );
        let code = tree(&[
            (GIT_RS, GIT_RS_TEXT),
            ("crates/anb/src/hook.rs", FIVE_SECONDS),
        ]);
        assert_eq!(writes(&[(NOTE, text)], &code), (Vec::new(), 0));
    }

    #[test]
    fn lines_found_in_two_other_files_are_left_for_a_person_to_choose() {
        let text = bound(&lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE));
        let code = tree(&[("a.rs", INDENTED), ("b.rs", INDENTED)]);
        assert_eq!(writes(&[(NOTE, text)], &code), (Vec::new(), 0));
    }

    #[test]
    fn lines_found_twice_in_their_file_are_rebound_to_the_nearer_place() {
        let bound_lines: Vec<&str> = std::str::from_utf8(GIT_RS_TEXT)
            .unwrap()
            .lines()
            .skip(28)
            .take(7)
            .collect();
        let filler: Vec<String> = (1..=10).map(|n| format!("// filler {n}")).collect();
        let mut file: Vec<&str> = bound_lines.clone();
        file.extend(filler.iter().map(String::as_str));
        file.extend(&bound_lines);
        let text = format!("{}\n", file.join("\n"));
        let before = bound(&lines_item(&format!("{GIT_RS}#L15-L21"), DEADLINE));
        let (_, storage) = fixed(
            &[(NOTE, before.clone())],
            &tree(&[(GIT_RS, text.as_bytes())]),
        );
        assert_eq!(
            storage.read(NOTE).unwrap(),
            before.replace("#L15-L21", "#L18-L24")
        );
    }

    #[test]
    fn a_repair_leaves_every_other_item_byte_for_byte() {
        let before = record("paths:\n- \"libs/other/**\"\n- src/carts/\n", "");
        let code = tree(&[("libs/other/a.ts", b"a\n"), ("src/carts/a.ts", b"a\n")]);
        let (_, storage) = fixed(&[(NOTE, before.clone())], &code);
        assert_eq!(
            storage.read(NOTE).unwrap(),
            before.replace("src/carts/\n", "src/carts/**\n")
        );
    }
}

mod one_run {
    use super::*;
    use anb_core::check::diagnose;
    use anb_core::tree::{Kind, Tree, TreeError};
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// The questions put to the adapters it wraps, by the name of the
    /// method asked.
    #[derive(Default)]
    struct Asked(RefCell<BTreeMap<&'static str, usize>>);

    impl Asked {
        fn note(&self, question: &'static str) {
            *self.0.borrow_mut().entry(question).or_default() += 1;
        }

        fn count(&self, question: &'static str) -> usize {
            self.0.borrow().get(question).copied().unwrap_or_default()
        }
    }

    struct CountingHistory {
        history: ScriptedHistory,
        asked: Asked,
    }

    impl History for CountingHistory {
        fn last_commits(&self, paths: &[String]) -> BTreeMap<String, Commit> {
            self.asked.note("last_commits");
            self.history.last_commits(paths)
        }

        fn commits_since(&self, since: &str, paths: &[String]) -> BTreeMap<String, Vec<Commit>> {
            self.asked.note("commits_since");
            self.history.commits_since(since, paths)
        }

        fn removals(&self, paths: &[String]) -> BTreeMap<String, Removal> {
            self.asked.note("removals");
            self.history.removals(paths)
        }
    }

    struct CountingTree {
        tree: MemoryTree,
        asked: Asked,
    }

    impl Tree for CountingTree {
        fn files(&self) -> Result<Vec<String>, TreeError> {
            self.asked.note("files");
            self.tree.files()
        }

        fn read(&self, path: &str) -> Result<Vec<u8>, TreeError> {
            if path == GIT_RS {
                self.asked.note("read");
            }
            self.tree.read(path)
        }

        fn kind(&self, path: &str) -> Kind {
            self.tree.kind(path)
        }
    }

    fn written() -> Commit {
        commit("9c41d2e", "Alice Baker", "2026-12-03", "record the notes")
    }

    /// Three notes, each bound to lines 29 to 35 of its own file, written by
    /// one commit; every file holds the lines changed.
    fn three_changed_files() -> (Vec<(String, String)>, MemoryTree, ScriptedHistory) {
        let mut records = Vec::new();
        let mut files = Vec::new();
        let mut history = ScriptedHistory::new();
        for name in ["a", "b", "c"] {
            let code = format!("crates/anb/src/{name}.rs");
            let note = format!("notes/note.{name}.md");
            records.push((
                note.clone(),
                bound(&lines_item(&format!("{code}#L29-L35"), DEADLINE)),
            ));
            history = history
                .with_last_commit(&format!("{DIRECTORY}/{note}"), written())
                .with_commits_since(&code, "9c41d2e", Vec::new());
            files.push((code, FIVE_SECONDS.to_vec()));
        }
        (records, MemoryTree::from_files(files), history)
    }

    fn borrowed(records: &[(String, String)]) -> Vec<(&str, String)> {
        records
            .iter()
            .map(|(path, text)| (path.as_str(), text.clone()))
            .collect()
    }

    #[test]
    fn changed_lines_in_records_of_one_commit_ask_each_history_question_once() {
        let (records, code, history) = three_changed_files();
        let history = CountingHistory {
            history,
            asked: Asked::default(),
        };
        check_with(&borrowed(&records), &code, &history, &Config::default());
        assert_eq!(
            (
                history.asked.count("last_commits"),
                history.asked.count("commits_since")
            ),
            (1, 1)
        );
    }

    #[test]
    fn the_diagnostics_and_the_count_of_repairs_ask_history_once() {
        let (records, code, history) = three_changed_files();
        let history = CountingHistory {
            history,
            asked: Asked::default(),
        };
        diagnose(
            &load(&borrowed(&records)),
            &code,
            &history,
            &Config::default(),
        )
        .expect("the tree answers");
        assert_eq!(
            (
                history.asked.count("last_commits"),
                history.asked.count("commits_since")
            ),
            (1, 1)
        );
    }

    #[test]
    fn the_diagnostics_and_the_count_of_repairs_list_the_files_once() {
        let (records, code, history) = three_changed_files();
        let tree = CountingTree {
            tree: code,
            asked: Asked::default(),
        };
        diagnose(
            &load(&borrowed(&records)),
            &tree,
            &history,
            &Config::default(),
        )
        .expect("the tree answers");
        assert_eq!(tree.asked.count("files"), 1);
    }

    #[test]
    fn missing_files_of_several_bindings_ask_for_their_removals_at_once() {
        let records = [
            (
                "notes/note.a.md",
                bound(&lines_item("crates/anb/src/a.rs#L29-L35", DEADLINE)),
            ),
            ("notes/note.b.md", bound("crates/anb/src/b.rs")),
        ];
        let history = CountingHistory {
            history: ScriptedHistory::new(),
            asked: Asked::default(),
        };
        check_with(&records, &tree(&[]), &history, &Config::default());
        assert_eq!(history.asked.count("removals"), 1);
    }

    #[test]
    fn records_written_by_two_commits_ask_for_the_commits_since_each_once() {
        let (records, code, history) = three_changed_files();
        let later = commit("4be1a07", "Alice Baker", "2026-12-09", "rewrite note c");
        let history = CountingHistory {
            history: history
                .with_last_commit(&format!("{DIRECTORY}/notes/note.c.md"), later)
                .with_commits_since("crates/anb/src/c.rs", "4be1a07", Vec::new()),
            asked: Asked::default(),
        };
        check_with(&borrowed(&records), &code, &history, &Config::default());
        assert_eq!(history.asked.count("commits_since"), 2);
    }

    #[test]
    fn a_rename_of_a_renamed_file_asks_history_once_for_each_step() {
        let first = "crates/anb/src/a.rs";
        let second = "crates/anb/src/b.rs";
        let renamed = |from: &str, to: &str| Removal {
            commit: commit("51c0e2a", "Alice Baker", "2026-12-05", "rename"),
            renames: vec![Rename {
                from: from.to_owned(),
                to: to.to_owned(),
                similarity: 90,
            }],
        };
        let records = [
            ("notes/note.a.md", bound(first)),
            ("notes/note.d.md", bound("crates/anb/src/d.rs")),
        ];
        let history = CountingHistory {
            history: ScriptedHistory::new()
                .with_removal(first, renamed(first, second))
                .with_removal(second, renamed(second, "crates/anb/src/c.rs")),
            asked: Asked::default(),
        };
        check_with(&records, &tree(&[]), &history, &Config::default());
        assert_eq!(history.asked.count("removals"), 3);
    }

    #[test]
    fn a_file_bound_by_several_changed_ranges_is_read_once() {
        let records = [
            (
                "notes/note.a.md",
                bound(&lines_item(&format!("{GIT_RS}#L29-L35"), DEADLINE)),
            ),
            (
                "notes/note.b.md",
                bound(&lines_item(&format!("{GIT_RS}#L28-L34"), DEADLINE)),
            ),
        ];
        let tree = CountingTree {
            tree: tree(&[(GIT_RS, FIVE_SECONDS)]),
            asked: Asked::default(),
        };
        check(&load(&records), &tree, &NoHistory, &Config::default()).expect("the tree answers");
        assert_eq!(tree.asked.count("read"), 1);
    }
}
