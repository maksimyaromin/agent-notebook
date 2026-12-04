use super::*;

const LOCAL_NOTE: &str = ".agent-notebook/local/notes/note.vendor-quote-for-search.md";
const SHARED_NOTE: &str = ".agent-notebook/notes/note.vendor-quote-for-search.md";

const DECISION: &str = ".agent-notebook/decisions/decision.search-vendor-shortlist.md";
const LOCAL_DECISION: &str = ".agent-notebook/local/decisions/decision.search-vendor-shortlist.md";
const TASK: &str = ".agent-notebook/tasks/task.choose-a-search-vendor.md";
const NIGHTLY: &str = ".agent-notebook/decisions/decision.search-index-is-rebuilt-nightly.md";

/// Every file under the notebook's directory with its text.
fn files(repository: &Repository) -> Vec<(String, String)> {
    fn walk(root: &Path, directory: &Path, found: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, found);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                let relative = path.strip_prefix(root).unwrap().display().to_string();
                found.push((relative, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let mut found = Vec::new();
    walk(
        repository.root(),
        &repository.root().join(".agent-notebook"),
        &mut found,
    );
    found.sort();
    found
}

fn with_decision() -> Repository {
    let repository = Repository::new();
    repository.record(
        DECISION,
        "Three search vendors are on the shortlist",
        "2026-12-01",
        "",
        "",
    );
    repository
}

fn with_local_note() -> Repository {
    let repository = Repository::new();
    repository.record(
        LOCAL_NOTE,
        "The vendor quoted a price for search",
        "2026-12-01",
        "",
        "Quoted per thousand queries.\n",
    );
    repository
}

mod to_shared {
    use super::*;

    #[test]
    fn moves_the_file_unchanged_and_says_git_sees_a_new_file() {
        let repository = with_local_note();
        let before = repository.read(LOCAL_NOTE);
        let moved = repository.anb(&["move", "note.vendor-quote-for-search", "--shared"]);
        assert_eq!(
            stdout(&moved),
            "       Moved note.vendor-quote-for-search
             from: .agent-notebook/local/notes/note.vendor-quote-for-search.md
             to: .agent-notebook/notes/note.vendor-quote-for-search.md
             git: a new file; it reaches the team when it is committed
"
        );
        assert_eq!(repository.read(SHARED_NOTE), before);
        assert!(!repository.exists(LOCAL_NOTE));
    }
}

mod to_local {
    use super::*;

    #[test]
    fn moves_the_file_unchanged_and_says_git_sees_a_deleted_file() {
        let repository = with_decision();
        let moved = repository.anb(&["move", "decision.search-vendor-shortlist", "--local"]);
        assert_eq!(
            stdout(&moved),
            "       Moved decision.search-vendor-shortlist
             from: .agent-notebook/decisions/decision.search-vendor-shortlist.md
             to: .agent-notebook/local/decisions/decision.search-vendor-shortlist.md
             git: a deleted file; earlier commits still contain the record
"
        );
        assert!(repository.exists(LOCAL_DECISION));
        assert!(!repository.exists(DECISION));
    }

    #[test]
    fn with_a_referrer_under_local_moves() {
        let repository = with_decision();
        repository.record(
            ".agent-notebook/local/notes/note.my-shortlist-thoughts.md",
            "My thoughts on the shortlist",
            "2026-12-02",
            "links:\n  - decision.search-vendor-shortlist\n",
            "",
        );
        let moved = repository.anb(&["move", "decision.search-vendor-shortlist", "--local"]);
        assert_eq!(moved.status.code(), Some(0), "{moved:?}");
        assert!(repository.exists(LOCAL_DECISION));
    }

    /// The decision of the spec's sample, which a task links and another
    /// decision mentions.
    fn referred_to() -> Repository {
        let repository = with_decision();
        repository.record(
            TASK,
            "Choose a search vendor",
            "2026-12-01",
            "links:\n  - decision.search-vendor-shortlist\n",
            "",
        );
        repository.record(
            NIGHTLY,
            "The search index is rebuilt nightly",
            "2026-12-02",
            "",
            "Whichever vendor decision.search-vendor-shortlist keeps.\n",
        );
        repository
    }

    #[test]
    fn that_committed_records_refer_to_is_refused_naming_each_and_how() {
        let repository = referred_to();
        let before = files(&repository);
        let moved = repository.anb(&["move", "decision.search-vendor-shortlist", "--local"]);
        assert_eq!(
            refusal(&moved),
            "error[local-reference]: 2 committed records refer to decision.search-vendor-shortlist"
        );
        let refused = stderr(&moved);
        assert!(
            refused.contains("= note: task.choose-a-search-vendor names it in links\n"),
            "{refused}"
        );
        assert!(
            refused.contains(
                "= note: decision.search-index-is-rebuilt-nightly mentions it in its body\n"
            ),
            "{refused}"
        );
        assert_eq!(files(&repository), before);
    }

    #[test]
    fn that_a_committed_record_names_in_task_or_supersedes_is_refused_naming_the_field() {
        let repository = with_decision();
        repository.record(
            ".agent-notebook/notes/note.vendor-call.md",
            "The call with the vendors",
            "2026-12-02",
            "task: decision.search-vendor-shortlist\n",
            "",
        );
        repository.record(
            ".agent-notebook/decisions/decision.two-vendors-left.md",
            "Two search vendors are left",
            "2026-12-03",
            "supersedes: decision.search-vendor-shortlist\n",
            "",
        );
        let moved = repository.anb(&["move", "decision.search-vendor-shortlist", "--local"]);
        let refused = stderr(&moved);
        assert!(
            refused.contains("= note: note.vendor-call names it in task\n"),
            "{refused}"
        );
        assert!(
            refused.contains("= note: decision.two-vendors-left names it in supersedes\n"),
            "{refused}"
        );
    }

    #[test]
    fn with_the_records_that_refer_to_it_moves_them_all() {
        let repository = referred_to();
        let moved = repository.anb(&[
            "move",
            "decision.search-vendor-shortlist",
            "task.choose-a-search-vendor",
            "decision.search-index-is-rebuilt-nightly",
            "--local",
        ]);
        assert_eq!(moved.status.code(), Some(0), "{moved:?}");
        assert!(repository.exists(LOCAL_DECISION));
        assert!(repository.exists(".agent-notebook/local/tasks/task.choose-a-search-vendor.md"));
        assert_eq!(repository.anb(&["check"]).status.code(), Some(0));
    }
}

#[test]
fn the_current_task_moved_under_local_stays_current() {
    let repository = Repository::new();
    repository.record(TASK, "Choose a search vendor", "2026-12-01", "", "");
    repository.write(
        ".agent-notebook/local/state/task",
        "task.choose-a-search-vendor\n",
    );
    let moved = repository.anb(&["move", "task.choose-a-search-vendor", "--local"]);
    assert_eq!(moved.status.code(), Some(0), "{moved:?}");
    let added = repository.anb(&["add", "note", "Two vendors answered"]);
    assert!(
        stdout(&added).contains("             task: task.choose-a-search-vendor\n"),
        "{added:?}"
    );
}

mod to_shared_refused {
    use super::*;

    #[test]
    fn when_the_record_refers_to_a_record_only_under_local_names_the_command_that_moves_both() {
        let repository = with_local_note();
        repository.record(
            LOCAL_NOTE,
            "The vendor quoted a price for search",
            "2026-12-01",
            "task: task.compare-search-vendors\n",
            "",
        );
        repository.record(
            ".agent-notebook/local/tasks/task.compare-search-vendors.md",
            "Compare search vendors",
            "2026-12-01",
            "",
            "",
        );
        let before = files(&repository);
        let moved = repository.anb(&["move", "note.vendor-quote-for-search", "--shared"]);
        assert_eq!(
            refusal(&moved),
            "error[local-reference]: note.vendor-quote-for-search refers to task.compare-search-vendors, which exists only under local/"
        );
        assert!(
            stderr(&moved).contains(
                "= help: move both: `anb move note.vendor-quote-for-search task.compare-search-vendors --shared`"
            ),
            "{moved:?}"
        );
        assert_eq!(files(&repository), before);
    }

    #[test]
    fn when_the_record_links_a_file_under_local() {
        let repository = with_local_note();
        repository.record(
            LOCAL_NOTE,
            "The vendor quoted a price for search",
            "2026-12-01",
            "links:\n  - .agent-notebook/local/files/task.compare-search-vendors/quote.pdf\n",
            "",
        );
        let before = files(&repository);
        let moved = repository.anb(&["move", "note.vendor-quote-for-search", "--shared"]);
        assert!(
            refusal(&moved).starts_with(
                "error[local-reference]: note.vendor-quote-for-search refers to a file under local/"
            ),
            "{moved:?}"
        );
        assert_eq!(files(&repository), before);
    }
}

mod to_shared_with_a_referrer {
    use super::*;

    #[test]
    fn in_the_working_set_moves_and_leaves_check_without_the_local_reference() {
        let repository = with_local_note();
        repository.record(
            ".agent-notebook/notes/note.search-costs.md",
            "What search costs",
            "2026-12-02",
            "links:\n  - note.vendor-quote-for-search\n",
            "",
        );
        let moved = repository.anb(&["move", "note.vendor-quote-for-search", "--shared"]);
        assert_eq!(moved.status.code(), Some(0), "{moved:?}");
        assert_eq!(repository.anb(&["check"]).status.code(), Some(0));
    }
}

mod any_destination {
    use super::*;

    #[test]
    fn a_record_in_the_archive_is_refused() {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/archive/decisions/decision.search-vendor-shortlist.md",
            "Three search vendors are on the shortlist",
            "2026-12-01",
            "",
            "",
        );
        let moved = repository.anb(&["move", "decision.search-vendor-shortlist", "--local"]);
        assert_eq!(
            refusal(&moved),
            "error[archived]: decision.search-vendor-shortlist is in the archive"
        );
    }

    #[test]
    fn a_name_no_record_has_is_refused() {
        let repository = with_decision();
        let moved = repository.anb(&["move", "decision.search-vendor-shortlis", "--local"]);
        assert_eq!(
            refusal(&moved),
            "error[no-record]: no record is named decision.search-vendor-shortlis"
        );
    }

    #[test]
    fn a_record_already_there_is_refused_as_a_name_the_destination_has() {
        let repository = with_decision();
        let moved = repository.anb(&["move", "decision.search-vendor-shortlist", "--shared"]);
        assert_eq!(
            refusal(&moved),
            "error[duplicate-name]: a record named decision.search-vendor-shortlist exists"
        );
    }

    #[test]
    fn with_one_name_refused_writes_none_of_them() {
        let repository = with_decision();
        repository.record(
            TASK,
            "Choose a search vendor",
            "2026-12-01",
            "links:\n  - decision.search-vendor-shortlist\n",
            "",
        );
        repository.record(
            ".agent-notebook/notes/note.search-costs.md",
            "What search costs",
            "2026-12-02",
            "",
            "",
        );
        let before = files(&repository);
        let moved = repository.anb(&[
            "move",
            "note.search-costs",
            "decision.search-vendor-shortlist",
            "--local",
        ]);
        assert!(
            refusal(&moved).starts_with("error[local-reference]: "),
            "{moved:?}"
        );
        assert_eq!(files(&repository), before);
    }
}

/// A home directory whose global notebook is format 2, apart from the
/// repository.
struct Home {
    dir: TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Home {
            dir: TempDir::new().unwrap(),
        };
        home.write(".agent-notebook/config.toml", "format = 2\n");
        home
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn record(&self, path: &str, title: &str, fields: &str) {
        self.write(
            path,
            &format!(
                "---\ntitle: {title}\nauthor: Alice Baker\ncreated: 2026-11-02\n{fields}---\n"
            ),
        );
    }

    fn exists(&self, path: &str) -> bool {
        self.dir.path().join(path).exists()
    }
}

const GLOBAL_RULE: &str = ".agent-notebook/rules/rule.prompts-are-in-english.md";

fn anb_with(repository: &Repository, home: &Home, args: &[&str]) -> Output {
    repository
        .command(args)
        .env("HOME", home.dir.path())
        .output()
        .unwrap()
}

mod to_global {
    use super::*;

    fn with_rule() -> Repository {
        let repository = Repository::new();
        repository.record(
            ".agent-notebook/rules/rule.prompts-are-in-english.md",
            "Prompts are written in English",
            "2026-11-02",
            "",
            "",
        );
        repository
    }

    #[test]
    fn from_the_working_set_says_git_sees_a_deleted_file() {
        let (repository, home) = (with_rule(), Home::new());
        let moved = anb_with(
            &repository,
            &home,
            &["move", "rule.prompts-are-in-english", "--global"],
        );
        assert_eq!(
            stdout(&moved),
            "       Moved rule.prompts-are-in-english
             from: .agent-notebook/rules/rule.prompts-are-in-english.md
             to: ~/.agent-notebook/rules/rule.prompts-are-in-english.md
             git: a deleted file; earlier commits still contain the record
"
        );
        assert!(home.exists(GLOBAL_RULE));
        assert!(!repository.exists(GLOBAL_RULE));
    }

    #[test]
    fn from_local_says_git_sees_nothing() {
        let (repository, home) = (Repository::new(), Home::new());
        repository.record(
            ".agent-notebook/local/rules/rule.prompts-are-in-english.md",
            "Prompts are written in English",
            "2026-11-02",
            "",
            "",
        );
        let moved = anb_with(
            &repository,
            &home,
            &["move", "rule.prompts-are-in-english", "--global"],
        );
        assert!(
            stdout(&moved).ends_with("             git: nothing; neither place is committed\n"),
            "{moved:?}"
        );
        assert!(home.exists(GLOBAL_RULE));
    }

    #[test]
    fn of_a_record_bound_to_paths_is_refused_naming_them() {
        let (repository, home) = (Repository::new(), Home::new());
        repository.write("src/shipping/parcel-weight.utils.ts", "export {};\n");
        repository.record(
            ".agent-notebook/rules/decision.shipping-follows-parcel-weight.md",
            "Shipping follows the parcel's weight",
            "2026-11-02",
            "paths:\n  - src/shipping/parcel-weight.utils.ts\n",
            "",
        );
        let before = files(&repository);
        let moved = anb_with(
            &repository,
            &home,
            &[
                "move",
                "decision.shipping-follows-parcel-weight",
                "--global",
            ],
        );
        assert_eq!(
            refusal(&moved),
            "error[project-reference]: decision.shipping-follows-parcel-weight is bound to paths of this repository"
        );
        assert!(
            stderr(&moved).contains("= note: src/shipping/parcel-weight.utils.ts\n"),
            "{moved:?}"
        );
        assert_eq!(files(&repository), before);
        assert!(!home.exists(".agent-notebook/rules"));
    }

    #[test]
    fn of_a_record_that_refers_to_a_record_of_the_project_is_refused() {
        let repository = with_rule();
        repository.record(
            ".agent-notebook/rules/rule.prompts-are-in-english.md",
            "Prompts are written in English",
            "2026-11-02",
            "supersedes: decision.prompts-in-any-language\n",
            "",
        );
        repository.record(
            ".agent-notebook/archive/decisions/decision.prompts-in-any-language.md",
            "Prompts are written in any language",
            "2026-10-02",
            "",
            "",
        );
        let moved = anb_with(
            &repository,
            &Home::new(),
            &["move", "rule.prompts-are-in-english", "--global"],
        );
        assert_eq!(
            refusal(&moved),
            "error[project-reference]: rule.prompts-are-in-english refers to decision.prompts-in-any-language, a record of this project"
        );
    }

    #[test]
    fn of_a_record_a_record_of_the_project_refers_to_is_refused() {
        let repository = with_rule();
        repository.record(
            ".agent-notebook/local/notes/note.prompt-review.md",
            "Reviewing prompts",
            "2026-11-03",
            "",
            "Checked against rule.prompts-are-in-english.\n",
        );
        let moved = anb_with(
            &repository,
            &Home::new(),
            &["move", "rule.prompts-are-in-english", "--global"],
        );
        assert_eq!(
            refusal(&moved),
            "error[project-reference]: 1 record of this project refers to rule.prompts-are-in-english"
        );
        assert!(
            stderr(&moved).contains("= note: note.prompt-review mentions it in its body\n"),
            "{moved:?}"
        );
    }

    #[test]
    fn of_a_name_the_global_notebook_has_is_refused() {
        let (repository, home) = (with_rule(), Home::new());
        home.record(
            ".agent-notebook/archive/rules/rule.prompts-are-in-english.md",
            "Prompts are written in English",
            "",
        );
        let moved = anb_with(
            &repository,
            &home,
            &["move", "rule.prompts-are-in-english", "--global"],
        );
        assert_eq!(
            refusal(&moved),
            "error[duplicate-name]: a record named rule.prompts-are-in-english exists"
        );
        assert!(
            stderr(&moved).contains(
                "= note: ~/.agent-notebook/archive/rules/rule.prompts-are-in-english.md\n"
            ),
            "{moved:?}"
        );
    }

    #[test]
    fn of_a_record_with_a_field_the_global_notebook_does_not_declare_is_refused() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[fields.priority]\non = [\"note\"]\n",
        );
        repository.record(
            ".agent-notebook/notes/note.prompt-length.md",
            "Prompts stay short",
            "2026-11-02",
            "priority: 2\n",
            "",
        );
        let home = Home::new();
        let before = files(&repository);
        let moved = anb_with(
            &repository,
            &home,
            &["move", "note.prompt-length", "--global"],
        );
        assert_eq!(
            refusal(&moved),
            "error[undeclared-field]: `priority` is not a declared field"
        );
        assert!(
            stderr(&moved).contains(
                "= help: declare it under [fields.priority] in ~/.agent-notebook/config.toml\n"
            ),
            "{moved:?}"
        );
        assert_eq!(files(&repository), before);
    }

    #[test]
    fn without_a_global_notebook_is_refused() {
        let repository = with_rule();
        let home = TempDir::new().unwrap();
        let moved = repository
            .command(&["move", "rule.prompts-are-in-english", "--global"])
            .env("HOME", home.path())
            .output()
            .unwrap();
        assert!(
            refusal(&moved).starts_with("error[no-notebook]: "),
            "{moved:?}"
        );
        assert!(repository.exists(GLOBAL_RULE));
    }
}

mod out_of_global {
    use super::*;

    #[test]
    fn to_the_working_set_says_git_sees_a_new_file() {
        let (repository, home) = (Repository::new(), Home::new());
        home.record(GLOBAL_RULE, "Prompts are written in English", "");
        let moved = anb_with(
            &repository,
            &home,
            &["move", "rule.prompts-are-in-english", "--shared"],
        );
        assert_eq!(
            stdout(&moved),
            "       Moved rule.prompts-are-in-english
             from: ~/.agent-notebook/rules/rule.prompts-are-in-english.md
             to: .agent-notebook/rules/rule.prompts-are-in-english.md
             git: a new file; it reaches the team when it is committed
"
        );
        assert!(repository.exists(GLOBAL_RULE));
        assert!(!home.exists(GLOBAL_RULE));
    }

    #[test]
    fn to_local_says_git_sees_nothing() {
        let (repository, home) = (Repository::new(), Home::new());
        home.record(GLOBAL_RULE, "Prompts are written in English", "");
        let moved = anb_with(
            &repository,
            &home,
            &["move", "rule.prompts-are-in-english", "--local"],
        );
        assert!(
            stdout(&moved).contains(
                "             to: .agent-notebook/local/rules/rule.prompts-are-in-english.md\n             git: nothing; neither place is committed\n"
            ),
            "{moved:?}"
        );
    }

    #[test]
    fn of_a_record_another_global_record_refers_to_is_refused() {
        let (repository, home) = (Repository::new(), Home::new());
        home.record(GLOBAL_RULE, "Prompts are written in English", "");
        home.record(
            ".agent-notebook/notes/note.prompt-style.md",
            "Prompt style",
            "links:\n  - rule.prompts-are-in-english\n",
        );
        let moved = anb_with(
            &repository,
            &home,
            &["move", "rule.prompts-are-in-english", "--shared"],
        );
        assert_eq!(
            refusal(&moved),
            "error[project-reference]: 1 record of the global notebook refers to rule.prompts-are-in-english"
        );
        assert!(home.exists(GLOBAL_RULE));
    }

    #[test]
    fn with_the_global_record_that_refers_to_it_moves_both() {
        let (repository, home) = (Repository::new(), Home::new());
        home.record(GLOBAL_RULE, "Prompts are written in English", "");
        home.record(
            ".agent-notebook/notes/note.prompt-style.md",
            "Prompt style",
            "links:\n  - rule.prompts-are-in-english\n",
        );
        let moved = anb_with(
            &repository,
            &home,
            &[
                "move",
                "rule.prompts-are-in-english",
                "note.prompt-style",
                "--shared",
            ],
        );
        assert_eq!(moved.status.code(), Some(0), "{moved:?}");
        assert!(repository.exists(".agent-notebook/notes/note.prompt-style.md"));
        assert_eq!(repository.anb(&["check"]).status.code(), Some(0));
    }
}
