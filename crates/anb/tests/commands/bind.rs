use super::*;

const DECISION: &str = ".agent-notebook/decisions/decision.git-answers-in-two-seconds.md";
const GIT: &str = "crates/anb/src/git.rs";

/// The decision bound to the two-second deadline, after the code raised it
/// to five seconds.
fn deadline_raised() -> Repository {
    let repository = Repository::new();
    repository.write(GIT, &git_rs_five_seconds());
    repository.record(
        DECISION,
        "A git call that does not answer in five seconds is abandoned",
        "2026-12-03",
        "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n",
        "Every git subprocess runs under one deadline.\n",
    );
    repository
}

fn paths(repository: &Repository) -> String {
    let record = repository.read(DECISION);
    let start = record.find("paths:").unwrap_or(record.len());
    let end = record[start..]
        .find("---")
        .map_or(record.len(), |end| start + end);
    record[start..end].to_owned()
}

#[test]
fn a_url_is_refused_as_a_bad_binding() {
    let repository = deadline_raised();
    let bound = repository.anb(&[
        "bind",
        "decision.git-answers-in-two-seconds",
        "https://example.com/docs/git",
    ]);
    assert_eq!(
        refusal(&bound),
        "error[bad-binding]: a URL is not a binding"
    );
}

mod a_record_whose_lines_changed {
    use super::*;

    #[test]
    fn is_confirmed_by_binding_the_lines_again() {
        let repository = deadline_raised();
        let bound = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert_eq!(
            stdout(&bound),
            "       Bound decision.git-answers-in-two-seconds
             path: crates/anb/src/git.rs#L29-L35
             checksum: 0ac859eabf68986d
             replaces checksum: 0e574e0c0e6a14d3
"
        );
        assert_eq!(
            paths(&repository),
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0ac859eabf68986d\n"
        );
        assert_eq!(repository.anb(&["check"]).status.code(), Some(0));
    }

    #[test]
    fn with_two_new_bindings_to_its_file_replaces_the_failing_one_once_and_adds_the_other() {
        let repository = deadline_raised();
        let bound = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "crates/anb/src/git.rs#L29-L35",
            "crates/anb/src/git.rs",
        ]);
        assert_eq!(bound.status.code(), Some(0), "{bound:?}");
        assert_eq!(
            paths(&repository),
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0ac859eabf68986d\n  - crates/anb/src/git.rs\n"
        );
    }

    #[test]
    fn with_two_failing_bindings_to_its_file_is_refused_without_replace() {
        let repository = deadline_raised();
        repository.record(
            DECISION,
            "A git call that does not answer in five seconds is abandoned",
            "2026-12-03",
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n  - path: crates/anb/src/git.rs#L40-L41\n    checksum: 0000000000000001\n",
            "",
        );
        let bound = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert_eq!(
            refusal(&bound),
            "error[ambiguous-binding]: decision.git-answers-in-two-seconds has 2 failing bindings to crates/anb/src/git.rs"
        );
    }

    #[test]
    fn with_two_failing_bindings_to_its_file_replaces_the_one_replace_names() {
        let repository = deadline_raised();
        repository.record(
            DECISION,
            "A git call that does not answer in five seconds is abandoned",
            "2026-12-03",
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n  - path: crates/anb/src/git.rs#L40-L41\n    checksum: 0000000000000001\n",
            "",
        );
        let bound = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "crates/anb/src/git.rs#L29-L35",
            "--replace",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert_eq!(bound.status.code(), Some(0), "{bound:?}");
        assert_eq!(
            paths(&repository),
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0ac859eabf68986d\n  - path: crates/anb/src/git.rs#L40-L41\n    checksum: 0000000000000001\n"
        );
    }
}

mod a_record_whose_code_went_to_another_file {
    use super::*;

    #[test]
    fn replaces_the_binding_that_replace_names() {
        let repository = Repository::new();
        repository.write("crates/anb/src/process.rs", &git_rs_five_seconds());
        repository.record(
            DECISION,
            "A git call that does not answer in five seconds is abandoned",
            "2026-12-03",
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n",
            "",
        );
        let bound = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "crates/anb/src/process.rs#L29-L35",
            "--replace",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert_eq!(
            stdout(&bound),
            "       Bound decision.git-answers-in-two-seconds
             path: crates/anb/src/process.rs#L29-L35
             checksum: 0ac859eabf68986d
             replaces path: crates/anb/src/git.rs#L29-L35
"
        );
        assert_eq!(
            paths(&repository),
            "paths:\n  - path: crates/anb/src/process.rs#L29-L35\n    checksum: 0ac859eabf68986d\n"
        );
    }

    #[test]
    fn without_replace_adds_the_new_binding_beside_the_failing_one() {
        let repository = Repository::new();
        repository.write("crates/anb/src/process.rs", &git_rs_five_seconds());
        repository.record(
            DECISION,
            "A git call that does not answer in five seconds is abandoned",
            "2026-12-03",
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n",
            "",
        );
        let bound = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "crates/anb/src/process.rs#L29-L35",
        ]);
        assert_eq!(
            stdout(&bound),
            "       Bound decision.git-answers-in-two-seconds
             path: crates/anb/src/process.rs#L29-L35
             checksum: 0ac859eabf68986d
"
        );
        assert_eq!(
            paths(&repository),
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n  - path: crates/anb/src/process.rs#L29-L35\n    checksum: 0ac859eabf68986d\n"
        );
    }
}

mod a_record_without_paths {
    use super::*;

    #[test]
    fn gains_the_paths_field_with_the_binding() {
        let repository = Repository::new();
        repository.write("README.md", "The repository.\n");
        repository.record(
            DECISION,
            "The readme",
            "2026-12-03",
            "tags: docs\n",
            "The body.\n",
        );
        let bound = repository.anb(&["bind", "decision.git-answers-in-two-seconds", "README.md"]);
        assert_eq!(
            stdout(&bound),
            "       Bound decision.git-answers-in-two-seconds\n             path: README.md\n"
        );
        assert_eq!(
            repository.read(DECISION),
            "---\ntitle: The readme\nauthor: Alice Baker\ncreated: 2026-12-03\ntags: docs\npaths:\n  - README.md\n---\nThe body.\n"
        );
    }
}

mod remove {
    use super::*;

    #[test]
    fn takes_the_binding_out_and_the_field_with_its_last_item() {
        let repository = deadline_raised();
        let removed = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "--remove",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert_eq!(
            stdout(&removed),
            "     Removed crates/anb/src/git.rs#L29-L35\n             from decision.git-answers-in-two-seconds\n"
        );
        assert!(!repository.read(DECISION).contains("paths:"));
    }

    #[test]
    fn of_one_binding_leaves_the_lines_of_the_others_as_they_were() {
        let repository = deadline_raised();
        repository.record(
            DECISION,
            "A git call that does not answer in five seconds is abandoned",
            "2026-12-03",
            "paths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n  - path: crates/anb/src/git.rs#L40-L41\n    checksum: 0000000000000001\n",
            "",
        );
        repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "--remove",
            "crates/anb/src/git.rs#L29-L35",
        ]);
        assert_eq!(
            paths(&repository),
            "paths:\n  - path: crates/anb/src/git.rs#L40-L41\n    checksum: 0000000000000001\n"
        );
    }

    #[test]
    fn of_a_binding_the_record_does_not_have_is_refused() {
        let repository = deadline_raised();
        let removed = repository.anb(&[
            "bind",
            "decision.git-answers-in-two-seconds",
            "--remove",
            "crates/anb/src/lib.rs",
        ]);
        assert_eq!(
            refusal(&removed),
            "error[no-binding]: decision.git-answers-in-two-seconds is not bound to crates/anb/src/lib.rs"
        );
    }
}

mod a_name_no_record_has {
    use super::*;

    #[test]
    fn is_refused_with_the_nearest_names() {
        let repository = deadline_raised();
        let bound = repository.anb(&["bind", "decision.git-answers-in-two-second", "README.md"]);
        assert_eq!(
            refusal(&bound),
            "error[no-record]: no record is named decision.git-answers-in-two-second"
        );
        assert!(
            stderr(&bound).contains("= note: decision.git-answers-in-two-seconds"),
            "{bound:?}"
        );
    }
}
