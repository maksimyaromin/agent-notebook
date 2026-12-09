//! A notebook whose settings name a format newer than this build: the
//! commands that only read it run, and the commands that write refuse.

use super::*;

/// A format 3 notebook with a note that carries a field this build does
/// not know.
fn newer() -> Repository {
    let repository = Repository::new();
    repository.write(".agent-notebook/config.toml", "format = 3\n");
    repository.record(
        ".agent-notebook/notes/note.search-costs.md",
        "What search costs",
        "2026-12-02",
        "colour: blue\n",
        "",
    );
    repository
}

#[test]
fn show_prints_the_record_with_the_field_as_its_file_writes_it() {
    let shown = newer().anb(&["show", "note.search-costs"]);
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    assert!(stdout(&shown).contains("\ncolour: blue\n"), "{shown:?}");
}

#[test]
fn list_lists_the_record() {
    let listed = newer().anb(&["list"]);
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    assert!(
        stdout(&listed).starts_with("note.search-costs  What search costs\n"),
        "{listed:?}"
    );
}

#[test]
fn check_runs_and_reports_the_field_it_does_not_know() {
    let checked = newer().anb(&["check", "--output-format", "concise"]);
    assert_eq!(checked.status.code(), Some(1), "{checked:?}");
    assert!(stdout(&checked).contains("[unknown-field]"), "{checked:?}");
}

#[test]
fn check_with_fix_is_refused() {
    let checked = newer().anb(&["check", "--fix"]);
    assert_eq!(
        refusal(&checked),
        "error[newer-format]: this notebook is format 3; this anb writes format 2"
    );
}

#[test]
fn add_is_refused() {
    let repository = newer();
    let added = repository.anb(&["add", "note", "Search is cached"]);
    assert_eq!(
        refusal(&added),
        "error[newer-format]: this notebook is format 3; this anb writes format 2"
    );
    assert!(!repository.exists(".agent-notebook/notes/note.search-is-cached.md"));
}
