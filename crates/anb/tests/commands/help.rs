//! The help of the command line that serves a notebook: `--help`, `-h`,
//! `help` and the answer to a mistyped command name the commands that
//! run on that notebook.

use super::*;

#[test]
fn the_help_of_a_format_2_notebook_lists_its_commands() {
    let repository = Repository::new();
    for flag in ["--help", "-h", "help"] {
        let helped = repository.anb(&[flag]);
        assert_eq!(helped.status.code(), Some(0), "{flag}: {helped:?}");
        let text = stdout(&helped);
        for command in ["migrate", "context", "move"] {
            assert!(
                text.contains(&format!("\n  {command} ")),
                "{flag} lists {command}: {text}"
            );
        }
        assert!(!text.contains("\n  recall "), "{flag}: {text}");
    }
}

#[test]
fn a_mistyped_command_on_a_format_2_notebook_is_answered_with_its_commands() {
    let repository = Repository::new();
    let mistyped = repository.anb(&["contxt"]);
    assert_eq!(mistyped.status.code(), Some(2), "{mistyped:?}");
    assert!(
        stderr(&mistyped).contains("a similar subcommand exists: 'context'"),
        "{mistyped:?}"
    );
}

#[test]
fn help_migrate_on_a_format_1_notebook_is_the_help_of_the_migration_that_runs() {
    let repository = Repository::new();
    fs::remove_file(repository.root().join(".agent-notebook/config.toml")).unwrap();
    repository.write(".agent-notebook/config", "budget: 2000\n");
    let helped = repository.anb(&["help", "migrate"]);
    assert_eq!(helped.status.code(), Some(0), "{helped:?}");
    assert!(stdout(&helped).contains("--dry-run"), "{helped:?}");
}
