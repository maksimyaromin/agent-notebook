use super::*;

const DECISION: &str = ".agent-notebook/decisions/decision.git-answers-in-two-seconds.md";

fn with_git_rs() -> Repository {
    let repository = Repository::new();
    repository.write("crates/anb/src/git.rs", GIT_RS);
    repository
}

#[test]
fn a_url_in_path_is_refused_as_a_bad_binding() {
    let repository = Repository::new();
    let added = repository.anb(&[
        "add",
        "note",
        "Carrier API",
        "--path",
        "https://example.com/docs/carrier-api",
    ]);
    assert_eq!(
        refusal(&added),
        "error[bad-binding]: a URL is not a binding"
    );
}

mod the_name {
    use super::*;

    #[test]
    fn is_the_type_and_the_slug_format_1_takes_from_the_title() {
        let repository = Repository::new();
        let added = repository.anb(&[
            "add",
            "decision",
            "The reviewer's queue drains before the release branch is cut, so every pull request waits for it",
        ]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        let name = "decision.the-reviewers-queue-drains-before-the-release-branch-is-cut-so";
        assert!(
            stdout(&added).starts_with(&format!("       Added {name}\n")),
            "{added:?}"
        );
        assert!(repository.exists(&format!(".agent-notebook/decisions/{name}.md")));
    }

    #[test]
    fn is_cut_at_the_last_word_within_the_bytes_the_settings_allow() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[add]\nslug-max-bytes = 10\n",
        );
        let added = repository.anb(&["add", "note", "Guest checkout keeps the cart"]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(repository.exists(".agent-notebook/notes/note.guest.md"));
    }

    #[test]
    fn is_the_one_name_gives_when_it_is_passed() {
        let repository = Repository::new();
        let added = repository.anb(&[
            "add",
            "note",
            "Guest checkout option",
            "--name",
            "global-option",
        ]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(repository.exists(".agent-notebook/notes/note.global-option.md"));
    }

    #[test]
    fn that_a_record_already_has_is_refused() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/archive/notes/note.guest-checkout-option.md",
            "Guest checkout option",
            "2026-11-03",
            "",
            "",
        );
        let added = repository.anb(&["add", "note", "Guest checkout option"]);
        assert_eq!(
            refusal(&added),
            "error[duplicate-name]: a record named note.guest-checkout-option exists"
        );
    }
}

mod a_record_bound_to_lines {
    use super::*;

    #[test]
    fn is_written_with_the_checksum_of_its_lines_and_replies_with_the_binding() {
        let repository = with_git_rs();
        repository.record(
            ".agent-notebook/tasks/task.check-asks-git-for-renames.md",
            "The check asks git for renames",
            "2026-12-03",
            "",
            "",
        );
        let added = repository.anb(&[
            "add",
            "decision",
            "A git call that does not answer in two seconds is abandoned",
            "--name",
            "git-answers-in-two-seconds",
            "--path",
            "crates/anb/src/git.rs#L29-L35",
            "--task",
            "task.check-asks-git-for-renames",
            "--body",
            "A git that waits on a network mount would hold the check for ever.",
        ]);
        assert_eq!(
            stdout(&added),
            "       Added decision.git-answers-in-two-seconds
             .agent-notebook/decisions/decision.git-answers-in-two-seconds.md
             author: Alice Baker (git user.name)
             task: task.check-asks-git-for-renames
       Bound crates/anb/src/git.rs#L29-L35
             checksum: 0e574e0c0e6a14d3
"
        );
        let record = repository.read(DECISION);
        assert!(
            record.contains(
                "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n"
            ),
            "{record}"
        );
        assert_eq!(repository.anb(&["check"]).status.code(), Some(0));
    }

    #[test]
    fn that_begin_or_end_blank_is_trimmed_to_its_first_and_last_lines_with_text() {
        let repository = Repository::new();
        repository.write(
            "src/lib.rs",
            "fn one() {}\n\nfn two() {}\nfn three() {}\n\nfn four() {}\n",
        );
        let added = repository.anb(&[
            "add",
            "decision",
            "Two and three",
            "--path",
            "src/lib.rs#L2-L5",
        ]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(
            stdout(&added).contains("       Bound src/lib.rs#L3-L4\n"),
            "{added:?}"
        );
    }

    #[test]
    fn on_a_rule_is_refused() {
        let repository = with_git_rs();
        let added = repository.anb(&[
            "add",
            "rule",
            "A git call is abandoned after two seconds",
            "--path",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert!(
            refusal(&added).starts_with("error[rule-with-lines]: "),
            "{added:?}"
        );
        assert!(!repository.exists(".agent-notebook/rules"));
    }

    #[test]
    fn that_occur_twice_in_their_file_are_refused() {
        let repository = Repository::new();
        repository.write("src/lib.rs", "}\n}\nfn main() {}\n");
        let added = repository.anb(&["add", "decision", "Braces", "--path", "src/lib.rs#L1"]);
        assert_eq!(
            refusal(&added),
            "error[ambiguous-lines]: lines 1-1 of src/lib.rs occur 2 times in the file"
        );
    }

    #[test]
    fn beyond_the_end_of_their_file_are_refused() {
        let repository = with_git_rs();
        let added = repository.anb(&[
            "add",
            "decision",
            "Beyond",
            "--path",
            "crates/anb/src/git.rs#L120-L125",
        ]);
        assert_eq!(
            refusal(&added),
            "error[bad-range]: crates/anb/src/git.rs has 122 lines; the range is L120-L125"
        );
    }

    #[test]
    fn of_a_file_with_a_zero_byte_are_refused() {
        let repository = Repository::new();
        repository.write("assets/logo.png", "PNG\0\0image\n");
        let added = repository.anb(&["add", "decision", "Logo", "--path", "assets/logo.png#L1"]);
        assert!(
            refusal(&added).starts_with("error[not-text]: "),
            "{added:?}"
        );
    }
}

mod a_record_bound_to_a_pattern {
    use super::*;

    #[test]
    fn names_a_directory_with_a_trailing_double_star() {
        let repository = Repository::new();
        repository.write("src/shipping/src/index.ts", "export {};\n");
        let added = repository.anb(&[
            "add",
            "rule",
            "Parcels are weighed",
            "--path",
            "src/shipping",
        ]);
        assert!(
            stdout(&added).contains("       Bound src/shipping/**\n"),
            "{added:?}"
        );
        let record = repository.read(".agent-notebook/rules/rule.parcels-are-weighed.md");
        assert!(record.contains("paths:\n  - src/shipping/**\n"), "{record}");
    }

    #[test]
    fn names_a_file_whose_path_holds_glob_characters_so_that_it_matches_that_file() {
        let repository = Repository::new();
        repository.write("app/[id]/page.tsx", "export default function Page() {}\n");
        let added = repository.anb(&[
            "add",
            "rule",
            "Pages are server components",
            "--path",
            "app/[id]/page.tsx",
        ]);
        assert!(
            stdout(&added).contains("       Bound app/\\[id\\]/page.tsx\n"),
            "{added:?}"
        );
        let checked = repository.anb(&["check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
    }

    #[test]
    fn that_matches_no_file_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "rule", "Currency", "--path", "src/currency/**"]);
        assert_eq!(
            refusal(&added),
            "error[no-match]: the pattern src/currency/** matches no file"
        );
    }

    #[test]
    fn naming_a_file_that_does_not_exist_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "note", "Constants", "--path", "src/constants.ts"]);
        assert_eq!(
            refusal(&added),
            "error[no-path]: src/constants.ts does not exist"
        );
    }

    #[test]
    fn outside_the_repository_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "note", "Outside", "--path", "../elsewhere.rs"]);
        assert_eq!(
            refusal(&added),
            "error[outside]: ../elsewhere.rs is outside the repository"
        );
    }

    #[test]
    fn inside_the_notebook_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&[
            "add",
            "note",
            "Settings",
            "--path",
            ".agent-notebook/config.toml",
        ]);
        assert_eq!(
            refusal(&added),
            "error[outside]: .agent-notebook/config.toml is inside .agent-notebook/"
        );
    }

    #[test]
    fn on_a_task_is_refused() {
        let repository = Repository::new();
        repository.write("README.md", "The repository.\n");
        let added = repository.anb(&["add", "task", "Rewrite the readme", "--path", "README.md"]);
        assert_eq!(refusal(&added), "error[no-paths]: a task has no paths");
    }
}

mod the_line_about_an_empty_body {
    use super::*;

    #[test]
    fn follows_a_decision_written_without_a_body() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "decision", "Parcels are weighed per order"]);
        assert_eq!(
            stdout(&added),
            "       Added decision.parcels-are-weighed-per-order
             .agent-notebook/decisions/decision.parcels-are-weighed-per-order.md
             author: Alice Baker (git user.name)
             body: empty; a decision gives its reason there
",
            "{added:?}"
        );
    }

    #[test]
    fn follows_a_rule_written_without_a_body() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "rule", "Never ship an order before it is paid"]);
        assert!(
            stdout(&added).ends_with("             body: empty; a rule gives its reason there\n"),
            "{added:?}"
        );
    }

    #[test]
    fn is_left_out_for_a_task_or_a_note() {
        let repository = Repository::new();
        for record_type in ["task", "note"] {
            let added = repository.anb(&["add", record_type, "Weigh every parcel"]);
            assert_eq!(added.status.code(), Some(0), "{added:?}");
            assert!(!stdout(&added).contains("body:"), "{added:?}");
        }
    }

    #[test]
    fn is_left_out_for_a_decision_given_its_body() {
        let repository = Repository::new();
        let added = repository.anb(&[
            "add",
            "decision",
            "Parcels are weighed per order",
            "--body",
            "A parcel weighed per item is charged twice when two items share a box.",
        ]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(!stdout(&added).contains("body:"), "{added:?}");
    }
}

mod the_author {
    use super::*;

    #[test]
    fn is_anb_author_when_it_is_set() {
        let repository = Repository::new();
        let added = repository
            .command(&["add", "note", "Built by the pipeline"])
            .env("ANB_AUTHOR", "Release Pipeline")
            .output()
            .unwrap();
        assert!(
            stdout(&added).contains("             author: Release Pipeline (ANB_AUTHOR)\n"),
            "{added:?}"
        );
        let record = repository.read(".agent-notebook/notes/note.built-by-the-pipeline.md");
        assert!(record.contains("author: Release Pipeline\n"), "{record}");
    }

    #[test]
    fn missing_from_git_and_the_environment_refuses_the_record() {
        let repository = Repository::new();
        repository.git(&["config", "--unset", "user.name"]);
        let added = repository.anb(&["add", "note", "Nobody wrote this"]);
        assert_eq!(refusal(&added), "error[no-author]: no author");
        assert!(!repository.exists(".agent-notebook/notes"));
    }
}

mod the_task {
    use super::*;

    #[test]
    fn is_the_current_task_of_the_working_tree_on_its_branch() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/tasks/task.weigh-every-parcel.md",
            "Weigh every parcel",
            "2026-11-20",
            "",
            "",
        );
        repository.write(
            ".agent-notebook/local/state/task",
            "task.weigh-every-parcel\nmain\n",
        );
        let added = repository.anb(&["add", "note", "A parcel is one box"]);
        assert!(
            stdout(&added).contains("             task: task.weigh-every-parcel\n"),
            "{added:?}"
        );
        let record = repository.read(".agent-notebook/notes/note.a-parcel-is-one-box.md");
        assert!(
            record.contains("task: task.weigh-every-parcel\n"),
            "{record}"
        );
    }

    #[test]
    fn is_left_out_with_no_task() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/tasks/task.weigh-every-parcel.md",
            "Weigh every parcel",
            "2026-11-20",
            "",
            "",
        );
        repository.write(
            ".agent-notebook/local/state/task",
            "task.weigh-every-parcel\nmain\n",
        );
        let added = repository.anb(&["add", "note", "A parcel is one box", "--no-task"]);
        let record = repository.read(".agent-notebook/notes/note.a-parcel-is-one-box.md");
        assert!(!record.contains("task:"), "{added:?} {record}");
    }

    #[test]
    fn of_another_branch_is_not_the_current_task() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/tasks/task.weigh-every-parcel.md",
            "Weigh every parcel",
            "2026-11-20",
            "",
            "",
        );
        repository.write(
            ".agent-notebook/local/state/task",
            "task.weigh-every-parcel\nfix/scale\n",
        );
        repository.anb(&["add", "note", "A parcel is one box"]);
        let record = repository.read(".agent-notebook/notes/note.a-parcel-is-one-box.md");
        assert!(!record.contains("task:"), "{record}");
    }
}

mod a_declared_field {
    use super::*;

    #[test]
    fn is_written_under_its_own_name() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[fields.priority]\non = [\"task\"]\nvalues = [\"0\", \"1\", \"2\"]\n",
        );
        repository.anb(&["add", "task", "Weigh every parcel", "--field", "priority=1"]);
        let record = repository.read(".agent-notebook/tasks/task.weigh-every-parcel.md");
        assert!(record.contains("priority: \"1\"\n"), "{record}");
        assert_eq!(repository.anb(&["check"]).status.code(), Some(0));
    }

    #[test]
    fn with_a_value_outside_its_values_is_refused_with_the_values_it_takes() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[fields.priority]\non = [\"task\"]\nvalues = [\"low\", \"high\"]\n",
        );
        let added = repository.anb(&[
            "add",
            "task",
            "Weigh every parcel",
            "--field",
            "priority=urgent",
        ]);
        assert_eq!(added.status.code(), Some(2), "{added:?}");
        let refused = stderr(&added);
        assert!(
            refused.contains("low") && refused.contains("high"),
            "{refused}"
        );
    }

    #[test]
    fn that_nobody_declared_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "task", "Weigh every parcel", "--field", "priority=1"]);
        assert_eq!(
            refusal(&added),
            "error[undeclared-field]: `priority` is not a declared field"
        );
    }
}

mod a_tag {
    use super::*;

    #[test]
    fn is_written_with_the_others_comma_separated() {
        let repository = Repository::new();
        repository.anb(&[
            "add",
            "note",
            "Parcel scale",
            "--tag",
            "billing",
            "--tag",
            "express-shipping",
        ]);
        let record = repository.read(".agent-notebook/notes/note.parcel-scale.md");
        assert!(
            record.contains("tags: billing, express-shipping\n"),
            "{record}"
        );
    }

    #[test]
    fn with_a_comma_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&[
            "add",
            "note",
            "Parcel scale",
            "--tag",
            "billing,express-shipping",
        ]);
        assert_eq!(
            refusal(&added),
            "error[bad-value]: tags cannot be \"billing,express-shipping\""
        );
        assert!(!repository.exists(".agent-notebook/notes"));
    }

    #[test]
    fn with_a_capital_letter_is_refused() {
        let repository = Repository::new();
        let added = repository.anb(&["add", "note", "Parcel scale", "--tag", "Billing"]);
        assert_eq!(
            refusal(&added),
            "error[bad-value]: tags cannot be \"Billing\""
        );
    }
}

mod a_superseding_record {
    use super::*;

    #[test]
    fn moves_the_record_it_replaces_to_the_archive() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/decisions/decision.carrier-fallback-order.md",
            "The carriers fall back in a fixed order",
            "2026-10-01",
            "",
            "",
        );
        let added = repository.anb(&[
            "add",
            "decision",
            "The carriers fall back by price",
            "--supersedes",
            "decision.carrier-fallback-order",
        ]);
        assert!(
            stdout(&added).ends_with("    Archived decision.carrier-fallback-order\n"),
            "{added:?}"
        );
        assert!(
            repository
                .exists(".agent-notebook/archive/decisions/decision.carrier-fallback-order.md")
        );
        assert!(!repository.exists(".agent-notebook/decisions/decision.carrier-fallback-order.md"));
    }

    #[test]
    fn moves_a_local_record_it_replaces_to_the_archive_under_local() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/local/decisions/decision.carrier-fallback-order.md",
            "The carriers fall back in a fixed order",
            "2026-10-01",
            "",
            "",
        );
        let added = repository.anb(&[
            "add",
            "decision",
            "The carriers fall back by price",
            "--local",
            "--supersedes",
            "decision.carrier-fallback-order",
        ]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        assert!(
            repository.exists(
                ".agent-notebook/local/archive/decisions/decision.carrier-fallback-order.md"
            )
        );
        assert!(
            !repository
                .exists(".agent-notebook/archive/decisions/decision.carrier-fallback-order.md")
        );
    }
}

mod with_json {
    use super::*;

    #[test]
    fn prints_the_typed_fields_of_the_reply_and_no_sentence() {
        let repository = with_git_rs();
        let added = repository.anb(&[
            "add",
            "decision",
            "A git call that does not answer in two seconds is abandoned",
            "--name",
            "git-answers-in-two-seconds",
            "--path",
            "crates/anb/src/git.rs#L29-L35",
            "--json",
        ]);
        let reply: serde_json::Value = serde_json::from_str(&stdout(&added)).unwrap();
        assert_eq!(reply["code"], "added");
        assert_eq!(reply["record"], "decision.git-answers-in-two-seconds");
        assert_eq!(reply["file"], DECISION);
        assert_eq!(reply["author"], "Alice Baker");
        assert_eq!(
            reply["bindings"][0]["path"],
            "crates/anb/src/git.rs#L29-L35"
        );
        assert_eq!(reply["bindings"][0]["checksum"], "0e574e0c0e6a14d3");
    }

    #[test]
    fn says_whether_the_record_was_written_without_a_body() {
        let repository = Repository::new();
        let reply_to = |args: &[&str]| -> serde_json::Value {
            serde_json::from_str(&stdout(&repository.anb(args))).unwrap()
        };
        let bare = reply_to(&["add", "decision", "Parcels are weighed per order", "--json"]);
        assert_eq!(bare["empty_body"], true, "{bare}");
        let reasoned = reply_to(&[
            "add",
            "decision",
            "Parcels ship in the standard box",
            "--body",
            "One box size keeps the carrier's rate table to one row.",
            "--json",
        ]);
        assert_eq!(reasoned["empty_body"], false, "{reasoned}");
    }

    #[test]
    fn prints_a_refusal_as_its_code_and_fields() {
        let repository = Repository::new();
        let added = repository.anb(&[
            "add",
            "note",
            "Constants",
            "--path",
            "src/constants.ts",
            "--json",
        ]);
        assert_eq!(added.status.code(), Some(2));
        let refusal: serde_json::Value = serde_json::from_str(&stdout(&added)).unwrap();
        assert_eq!(refusal["code"], "no-path");
        assert_eq!(refusal["path"], "src/constants.ts");
    }
}

mod a_local_record {
    use super::*;

    #[test]
    fn leaves_nothing_under_local_for_git_to_track_without_the_notebook_s_gitignore() {
        let repository = Repository::new();
        let _ = fs::remove_file(repository.root().join(".agent-notebook/.gitignore"));
        let added = repository.anb(&["add", "--local", "note", "Weigh parcels before labels"]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        let untracked = repository.git(&["status", "--porcelain", "--untracked-files=all"]);
        assert!(!untracked.contains(".agent-notebook/local/"), "{untracked}");
    }
}

mod a_shared_record {
    use super::*;

    #[test]
    fn leaves_nothing_under_local_for_git_to_track_without_the_notebook_s_gitignore() {
        let repository = Repository::new();
        let _ = fs::remove_file(repository.root().join(".agent-notebook/.gitignore"));
        let added = repository.anb(&["add", "note", "Weigh parcels before labels"]);
        assert_eq!(added.status.code(), Some(0), "{added:?}");
        let untracked = repository.git(&["status", "--porcelain", "--untracked-files=all"]);
        assert!(!untracked.contains(".agent-notebook/local/"), "{untracked}");
    }
}
