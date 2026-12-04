use super::*;

const ORIGINS: &str = ".agent-notebook/decisions/decision.order-snapshot-origins.md";
const ARCHIVED: &str = ".agent-notebook/archive/decisions/decision.order-snapshot-origins.md";

/// A decision, and a rule that links to it.
fn with_a_referred_decision() -> Repository {
    let repository = Repository::new();
    repository.record(
        ORIGINS,
        "Order snapshots keep their origins",
        "2026-10-01",
        "",
        "The snapshot keeps where each price came from.\n",
    );
    repository.record(
        ".agent-notebook/rules/decision.price-change-leaves-placed-orders.md",
        "A price changed in the catalog leaves the totals of placed orders as they were",
        "2026-10-02",
        "links:\n  - decision.order-snapshot-origins\n",
        "",
    );
    repository
}

mod archiving {
    use super::*;

    #[test]
    fn moves_the_file_unchanged_and_counts_the_records_that_refer_to_it() {
        let repository = with_a_referred_decision();
        let before = repository.read(ORIGINS);
        let archived = repository.anb(&["archive", "decision.order-snapshot-origins"]);
        assert_eq!(
            stdout(&archived),
            "    Archived decision.order-snapshot-origins
             .agent-notebook/archive/decisions/decision.order-snapshot-origins.md
             1 record in the working set refers to it: decision.price-change-leaves-placed-orders
"
        );
        assert_eq!(repository.read(ARCHIVED), before);
        assert!(!repository.exists(ORIGINS));
    }

    #[test]
    fn leaves_every_reference_to_the_record_working() {
        let repository = with_a_referred_decision();
        repository.anb(&["archive", "decision.order-snapshot-origins"]);
        let checked = repository.anb(&["check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
        let shown = repository.anb(&["show", "decision.order-snapshot-origins"]);
        assert!(
            stdout(&shown).contains(&format!("  file: {ARCHIVED}\n")),
            "{shown:?}"
        );
    }

    #[test]
    fn a_record_in_the_archive_is_refused() {
        let repository = with_a_referred_decision();
        repository.anb(&["archive", "decision.order-snapshot-origins"]);
        let archived = repository.anb(&["archive", "decision.order-snapshot-origins"]);
        assert_eq!(
            refusal(&archived),
            "error[archived]: decision.order-snapshot-origins is in the archive"
        );
    }

    #[test]
    fn moves_nothing_when_one_name_names_no_record() {
        let repository = with_a_referred_decision();
        let archived = repository.anb(&[
            "archive",
            "decision.order-snapshot-origins",
            "decision.no-such-record",
        ]);
        assert!(
            refusal(&archived).starts_with("error[no-record]: "),
            "{archived:?}"
        );
        assert!(repository.exists(ORIGINS));
    }
}

mod restoring {
    use super::*;

    #[test]
    fn moves_the_file_back_unchanged() {
        let repository = with_a_referred_decision();
        let before = repository.read(ORIGINS);
        repository.anb(&["archive", "decision.order-snapshot-origins"]);
        let restored = repository.anb(&["restore", "decision.order-snapshot-origins"]);
        assert_eq!(
            stdout(&restored),
            format!("    Restored decision.order-snapshot-origins\n             {ORIGINS}\n")
        );
        assert_eq!(repository.read(ORIGINS), before);
        assert!(!repository.exists(ARCHIVED));
    }

    #[test]
    fn a_record_in_the_working_set_is_refused() {
        let repository = with_a_referred_decision();
        let restored = repository.anb(&["restore", "decision.order-snapshot-origins"]);
        assert_eq!(
            refusal(&restored),
            "error[not-archived]: decision.order-snapshot-origins is not in the archive"
        );
    }
}

mod a_file_already_in_the_place {
    use super::*;

    #[test]
    fn refuses_to_archive_over_it() {
        let repository = with_a_referred_decision();
        repository.write(ARCHIVED, "an older copy\n");
        let archived = repository.anb(&["archive", "decision.order-snapshot-origins"]);
        assert_eq!(
            refusal(&archived),
            "error[duplicate-name]: a record named decision.order-snapshot-origins exists"
        );
        assert_eq!(repository.read(ARCHIVED), "an older copy\n");
        assert!(repository.exists(ORIGINS));
    }

    #[test]
    fn refuses_to_restore_over_it() {
        let repository = with_a_referred_decision();
        repository.anb(&["archive", "decision.order-snapshot-origins"]);
        repository.write(ORIGINS, "a draft that is not a record yet\n");
        let restored = repository.anb(&["restore", "decision.order-snapshot-origins"]);
        assert_eq!(
            refusal(&restored),
            "error[duplicate-name]: a record named decision.order-snapshot-origins exists"
        );
        assert_eq!(
            repository.read(ORIGINS),
            "a draft that is not a record yet\n"
        );
    }
}

mod a_local_record {
    use super::*;

    const CONTACTS: &str = ".agent-notebook/local/notes/note.vendor-contacts.md";
    const ARCHIVED_CONTACTS: &str = ".agent-notebook/local/archive/notes/note.vendor-contacts.md";

    fn with_local_note() -> Repository {
        let repository = Repository::new();
        repository.record(CONTACTS, "Vendor contacts", "2026-12-01", "", "");
        repository
    }

    #[test]
    fn is_archived_under_local() {
        let repository = with_local_note();
        let before = repository.read(CONTACTS);
        let archived = repository.anb(&["archive", "note.vendor-contacts"]);
        assert_eq!(
            stdout(&archived),
            format!("    Archived note.vendor-contacts\n             {ARCHIVED_CONTACTS}\n")
        );
        assert_eq!(repository.read(ARCHIVED_CONTACTS), before);
        assert!(!repository.exists(".agent-notebook/archive/notes/note.vendor-contacts.md"));
    }

    #[test]
    fn is_restored_under_local() {
        let repository = with_local_note();
        repository.anb(&["archive", "note.vendor-contacts"]);
        let restored = repository.anb(&["restore", "note.vendor-contacts"]);
        assert_eq!(
            stdout(&restored),
            format!("    Restored note.vendor-contacts\n             {CONTACTS}\n")
        );
        assert!(repository.exists(CONTACTS));
        assert!(!repository.exists(ARCHIVED_CONTACTS));
    }

    #[test]
    fn in_the_archive_is_listed_only_with_archive() {
        let repository = with_local_note();
        repository.anb(&["archive", "note.vendor-contacts"]);
        let listed = repository.anb(&["list"]);
        assert!(
            !stdout(&listed).contains("note.vendor-contacts"),
            "{listed:?}"
        );
        for args in [
            &["list", "--archive"][..],
            &["list", "--local", "--archive"],
        ] {
            let listed = repository.anb(args);
            assert!(
                stdout(&listed).contains("note.vendor-contacts  Vendor contacts (archived)\n"),
                "{args:?}: {listed:?}"
            );
        }
    }

    #[test]
    fn in_the_archive_is_refused_by_move() {
        let repository = with_local_note();
        repository.anb(&["archive", "note.vendor-contacts"]);
        let moved = repository.anb(&["move", "note.vendor-contacts", "--shared"]);
        assert_eq!(
            refusal(&moved),
            "error[archived]: note.vendor-contacts is in the archive"
        );
    }

    #[test]
    fn in_the_archive_is_checked_for_its_shape_only() {
        let repository = Repository::new();
        repository.record(
            ARCHIVED_CONTACTS,
            "Vendor contacts",
            "2026-12-01",
            "paths:\n  - src/vendors.rs\n",
            "",
        );
        let checked = repository.anb(&["check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
    }

    #[test]
    fn in_the_archive_that_a_committed_record_refers_to_exists_only_under_local() {
        let repository = Repository::new();
        repository.record(ARCHIVED_CONTACTS, "Vendor contacts", "2026-12-01", "", "");
        repository.record(
            ".agent-notebook/decisions/decision.search-vendor-shortlist.md",
            "Three search vendors are on the shortlist",
            "2026-12-02",
            "links:\n  - note.vendor-contacts\n",
            "",
        );
        let checked = repository.anb(&["check"]);
        assert_ne!(checked.status.code(), Some(0), "{checked:?}");
        assert!(
            stdout(&checked).contains("note.vendor-contacts, which exists only under local/"),
            "{checked:?}"
        );
    }
}
