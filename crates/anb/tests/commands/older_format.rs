//! A notebook written in format 1, before `anb migrate`: every command
//! but `migrate` refuses it, names the migration and writes nothing.

use super::*;

/// A notebook as 0.10 left it: a record with an `id`, the settings file
/// `config`, and no `config.toml`.
fn format_1() -> Repository {
    let repository = Repository::new();
    fs::remove_file(repository.root().join(".agent-notebook/config.toml")).unwrap();
    repository.write(".agent-notebook/config", "budget: 2000\n");
    repository.write(
        ".agent-notebook/notes/note.search-costs.md",
        "---\nid: note.search-costs\ntype: note\nstate: active\ntitle: What search costs\nby: Alice Baker\ncreated: 2026-11-19\n---\n",
    );
    repository
}

const REFUSAL: &str = "error[older-format]: this notebook is format 1";

#[test]
fn list_is_refused_with_the_command_that_migrates_it() {
    let listed = format_1().anb(&["list"]);
    assert_eq!(refusal(&listed), REFUSAL);
    assert!(
        stderr(&listed).contains("`anb migrate --dry-run`"),
        "{listed:?}"
    );
}

#[test]
fn list_of_the_global_notebook_is_refused_with_the_command_that_migrates_it() {
    let listed = format_1().anb(&["list", "--global"]);
    assert_eq!(refusal(&listed), REFUSAL);
    assert!(
        stderr(&listed).contains("`anb migrate --global --dry-run`"),
        "{listed:?}"
    );
}

#[test]
fn list_is_refused_when_config_toml_names_format_1() {
    let repository = format_1();
    repository.write(".agent-notebook/config.toml", "format = 1\n");
    assert_eq!(refusal(&repository.anb(&["list"])), REFUSAL);
}

#[test]
fn add_is_refused_and_writes_no_record() {
    let repository = format_1();
    let added = repository.anb(&["add", "note", "Search is cached"]);
    assert_eq!(refusal(&added), REFUSAL);
    assert!(!repository.exists(".agent-notebook/notes/note.search-is-cached.md"));
}

#[test]
fn check_is_refused() {
    assert_eq!(refusal(&format_1().anb(&["check"])), REFUSAL);
}

#[test]
fn setup_is_refused_and_writes_no_settings() {
    let repository = format_1();
    let set_up = repository.anb(&["setup", "--yes"]);
    assert_eq!(refusal(&set_up), REFUSAL);
    assert!(!repository.exists(".agent-notebook/config.toml"));
}

#[test]
fn setup_is_refused_on_a_notebook_without_either_settings_file() {
    let repository = format_1();
    fs::remove_file(repository.root().join(".agent-notebook/config")).unwrap();
    let set_up = repository.anb(&["setup", "--yes"]);
    assert_eq!(refusal(&set_up), REFUSAL);
    assert!(!repository.exists(".agent-notebook/config.toml"));
}

#[test]
fn setup_of_the_global_notebook_is_refused_and_writes_no_settings() {
    let repository = format_1();
    let set_up = repository.anb(&["setup", "--global"]);
    assert_eq!(refusal(&set_up), REFUSAL);
    assert!(
        stderr(&set_up).contains("`anb migrate --global --dry-run`"),
        "{set_up:?}"
    );
    assert!(!repository.exists(".agent-notebook/config.toml"));
}

#[test]
fn migrate_runs() {
    let repository = format_1();
    repository.commit("Alice Baker", "2026-11-19", "the notebook in format 1");
    let migrated = repository.anb(&["migrate"]);
    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert!(repository.exists(".agent-notebook/config.toml"));
}
