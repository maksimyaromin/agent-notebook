//! A notebook whose `min-version` this anb does not meet: every command
//! that writes the notebook refuses and leaves every file as it was, and
//! every command that only reads it runs. `999.0.0` is above any build of
//! anb and `0.0.1` below.

use super::*;
use std::collections::BTreeMap;

/// A repository whose notebook names `format` and requires `min_version`,
/// with what each writing command works on: an open task, a note, an
/// archived note and a file to bind.
fn requiring(min_version: &str, format: u32) -> Repository {
    let repository = Repository::new();
    repository.write(
        ".agent-notebook/config.toml",
        &format!("format = {format}\nmin-version = \"{min_version}\"\n"),
    );
    repository.record(
        ".agent-notebook/tasks/task.price-every-item.md",
        "Price every item",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/notes/note.cart-total.md",
        "The cart total includes tax",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/archive/notes/note.old-cart.md",
        "The old cart kept no total",
        "2026-11-01",
        "",
        "",
    );
    repository.write("src/cart.ts", "export const total = 0;\n");
    repository
}

/// Every command that writes the notebook, each as it works on the
/// repository of `requiring`.
const WRITES: [&[&str]; 11] = [
    &["add", "note", "Retries reuse the invoice key"],
    &["bind", "note.cart-total", "src/cart.ts"],
    &["start", "task.price-every-item"],
    &["log", "--task", "task.price-every-item", "Priced the cart"],
    &[
        "close",
        "task.price-every-item",
        "--outcome",
        "Every item is priced.",
    ],
    &["archive", "note.cart-total"],
    &["restore", "note.old-cart"],
    &["move", "note.cart-total", "--local"],
    &["check", "--fix"],
    &["setup", "--yes"],
    &["migrate"],
];

/// Every file of the repository outside `.git/`, with its bytes.
fn files(repository: &Repository) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![repository.root().to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with(".git") {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else {
                let name = path.strip_prefix(repository.root()).unwrap();
                files.insert(name.display().to_string(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

/// The headline of the refusal in a notebook that requires 999.0.0.
fn too_old() -> String {
    format!(
        "error[version-too-old]: this notebook requires anb 999.0.0 or newer; running anb {}",
        env!("CARGO_PKG_VERSION")
    )
}

mod an_older_anb {
    use super::*;

    #[test]
    fn refuses_every_command_that_writes_and_leaves_every_file_as_it_was() {
        for command in WRITES {
            let repository = requiring("999.0.0", 2);
            let before = files(&repository);
            let output = repository.anb(command);
            assert_eq!(refusal(&output), too_old(), "{command:?}");
            assert!(files(&repository) == before, "{command:?} changed a file");
        }
    }

    #[test]
    fn says_where_the_requirement_is_set_and_what_installs_the_version() {
        let output = requiring("999.0.0", 2).anb(&["add", "note", "Retries reuse the invoice key"]);
        let lines: Vec<String> = stderr(&output)
            .lines()
            .map(|line| line.trim().to_owned())
            .collect();
        assert_eq!(
            lines,
            [
                too_old().as_str(),
                "--> .agent-notebook/config.toml:2",
                "= help: install `@supolka/agent-notebook@999.0.0` with your package manager",
            ]
        );
    }

    #[test]
    fn gives_a_program_the_refusal_as_typed_fields() {
        let output = requiring("999.0.0", 2).anb(&[
            "add",
            "note",
            "Retries reuse the invoice key",
            "--json",
        ]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let refusal: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            refusal,
            serde_json::json!({
                "code": "version-too-old",
                "level": "error",
                "file": ".agent-notebook/config.toml",
                "line": 2,
                "required": "999.0.0",
                "version": env!("CARGO_PKG_VERSION"),
                "command": null,
            })
        );
    }

    #[test]
    fn refuses_with_the_version_where_the_format_is_newer_as_well() {
        for command in WRITES {
            let output = requiring("999.0.0", 3).anb(command);
            assert_eq!(refusal(&output), too_old(), "{command:?}");
        }
    }

    #[test]
    fn runs_show_list_and_context_and_prints_no_warning_into_a_pipe() {
        let repository = requiring("999.0.0", 2);
        for command in [
            &["show", "note.cart-total"][..],
            &["list"],
            &["context"],
            &["context", "src/cart.ts"],
        ] {
            let output = repository.anb(command);
            assert_eq!(output.status.code(), Some(0), "{command:?}: {output:?}");
            assert_eq!(stderr(&output), "", "{command:?}");
        }
    }

    #[test]
    fn opens_the_text_of_anb_context_with_the_requirement() {
        let output = requiring("999.0.0", 2).anb(&["context"]);
        assert!(
            stdout(&output).starts_with(&format!(
                "agent-notebook: this notebook requires anb 999.0.0 or newer; running anb {}\n",
                env!("CARGO_PKG_VERSION")
            )),
            "{output:?}"
        );
    }

    #[test]
    fn is_warned_by_the_check_at_the_line_of_the_setting() {
        let output = requiring("999.0.0", 2).anb(&["check", "--output-format", "concise"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(
            stdout(&output).starts_with(&format!(
                ".agent-notebook/config.toml:2: warning[version-too-old] this notebook requires anb 999.0.0 or newer; running anb {}\n",
                env!("CARGO_PKG_VERSION")
            )),
            "{output:?}"
        );
    }

    #[test]
    fn is_told_by_the_check_built_outside_a_package_manager_to_install_with_one() {
        let output = requiring("999.0.0", 2).anb(&["check"]);
        let lines: Vec<String> = stdout(&output)
            .lines()
            .map(|line| line.trim().to_owned())
            .take(4)
            .collect();
        assert_eq!(
            lines,
            [
                format!(
                    "warning[version-too-old]: this notebook requires anb 999.0.0 or newer; running anb {}",
                    env!("CARGO_PKG_VERSION")
                ),
                "--> .agent-notebook/config.toml:2".to_owned(),
                "= note: check results may differ with a newer anb".to_owned(),
                "= help: install `@supolka/agent-notebook@999.0.0` with your package manager, then repeat the check".to_owned(),
            ]
        );
        assert!(!stdout(&output).contains("anb update"), "{output:?}");
    }

    #[test]
    fn fails_the_check_where_the_team_denies_the_warning() {
        let repository = requiring("999.0.0", 2);
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nmin-version = \"999.0.0\"\n\n[check]\ndeny = [\"version-too-old\"]\n",
        );
        let output = repository.anb(&["check", "--output-format", "concise"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            stdout(&output).contains("error[version-too-old]"),
            "{output:?}"
        );
    }
}

mod an_anb_that_meets_the_requirement {
    use super::*;

    #[test]
    fn runs_every_command_that_writes() {
        for command in WRITES {
            let output = requiring("0.0.1", 2).anb(command);
            if command == ["migrate"] {
                assert_eq!(
                    refusal(&output),
                    "error[current-format]: this notebook is format 2 already"
                );
            } else {
                assert_eq!(output.status.code(), Some(0), "{command:?}: {output:?}");
            }
        }
    }

    #[test]
    fn is_not_warned_by_the_check() {
        let output = requiring("0.0.1", 2).anb(&["check", "--output-format", "concise"]);
        assert!(!stdout(&output).contains("version-too-old"), "{output:?}");
    }
}
