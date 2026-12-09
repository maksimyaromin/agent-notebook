//! `anb skill`: the reference skill, printed, written into a directory, or
//! compared with one.

use super::*;

const FILES: [&str; 3] = [
    "SKILL.md",
    "references/commands.md",
    "references/messages.md",
];

#[test]
fn writes_the_skill_and_its_two_references_into_the_directory() {
    let repository = Repository::new();
    let written = repository.anb(&["skill", "skills/anb"]);
    assert_eq!(written.status.code(), Some(0), "{written:?}");
    for file in FILES {
        assert!(repository.exists(&format!("skills/anb/{file}")), "{file}");
    }
}

#[test]
fn prints_skill_md_without_a_directory() {
    let repository = Repository::new();
    repository.anb(&["skill", "skills/anb"]);
    let printed = repository.anb(&["skill"]);
    assert_eq!(printed.status.code(), Some(0), "{printed:?}");
    assert_eq!(stdout(&printed), repository.read("skills/anb/SKILL.md"));
}

/// The frontmatter of `SKILL.md`: the lines between its two `---` lines.
fn frontmatter(skill: &str) -> Vec<&str> {
    skill
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(frontmatter, _)| frontmatter.lines().collect())
        .unwrap_or_default()
}

mod skill_md {
    use super::*;

    fn written() -> String {
        let repository = Repository::new();
        repository.anb(&["skill", "skills/anb"]);
        repository.read("skills/anb/SKILL.md")
    }

    #[test]
    fn is_named_anb_and_marked_as_written_by_anb() {
        let skill = written();
        let frontmatter = frontmatter(&skill);
        assert!(frontmatter.contains(&"name: anb"), "{frontmatter:?}");
        assert!(
            frontmatter
                .iter()
                .any(|line| line.trim() == "managed-by: anb"),
            "{frontmatter:?}"
        );
    }

    /// The Agent Skills specification caps a description at 1,024
    /// characters, and the description says when the skill applies.
    #[test]
    fn has_a_description_under_1024_characters_that_begins_use_when() {
        let skill = written();
        let description = frontmatter(&skill)
            .into_iter()
            .find_map(|line| line.strip_prefix("description: "))
            .expect("a description");
        assert!(description.starts_with("Use when"), "{description}");
        assert!(
            !description.contains(": "),
            "a colon and a space end a plain YAML value: {description}"
        );
        assert!(description.chars().count() < 1024, "{description}");
    }

    /// Claude Code's skills page: keep `SKILL.md` under 500 lines.
    #[test]
    fn is_under_500_lines() {
        assert!(written().lines().count() < 500);
    }
}

#[test]
fn the_commands_reference_has_a_section_for_every_command() {
    use clap::CommandFactory as _;
    let repository = Repository::new();
    repository.anb(&["skill", "skills/anb"]);
    let commands = repository.read("skills/anb/references/commands.md");
    for command in anb::cli::Cli::command().get_subcommands() {
        let heading = format!("## anb {}", command.get_name());
        assert!(commands.lines().any(|line| line == heading), "{heading}");
    }
}

/// The add example binds the lines of this repository's
/// `crates/anb/src/git.rs` that switch git's terminal prompt off, so an edit
/// that moves or changes those lines fails here. Bind the example again to
/// the lines as they are: `BINDING` and `CHECKSUM` in
/// `src/skill/commands.rs`, `BINDING` and the lines of `NoChecksum` in
/// `src/skill/messages.rs`, and the example decision in `catalog::SKILL`.
#[test]
fn the_add_example_shows_the_name_and_the_checksum_anb_writes_for_it() {
    let repository = Repository::new();
    repository.anb(&["skill", "skills/anb"]);
    let commands = repository.read("skills/anb/references/commands.md");
    let example = commands
        .lines()
        .find_map(|line| line.strip_prefix("$ anb add decision \""))
        .expect("an add example");
    let (title, binding) = example
        .split_once("\" --path ")
        .expect("a title and a binding");
    repository.write(
        "crates/anb/src/git.rs",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/git.rs")),
    );
    let added = repository.anb(&["add", "decision", title, "--path", binding]);
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    let written: Vec<String> = stdout(&added)
        .lines()
        .filter(|line| {
            ["Added ", "checksum: "]
                .iter()
                .any(|word| line.trim_start().starts_with(word))
        })
        .map(str::to_owned)
        .collect();
    assert_eq!(written.len(), 2, "{added:?}");
    for line in &written {
        assert!(commands.lines().any(|shown| shown == line), "{line}");
    }
    let checksum = written[1].trim_start().trim_start_matches("checksum: ");
    assert!(
        repository
            .read("skills/anb/SKILL.md")
            .contains(&format!("  - path: {binding}\n    checksum: {checksum}\n")),
        "SKILL.md shows another binding"
    );
}

mod check {
    use super::*;

    #[test]
    fn passes_on_the_directory_the_skill_was_written_into() {
        let repository = Repository::new();
        repository.anb(&["skill", "skills/anb"]);
        let checked = repository.anb(&["skill", "skills/anb", "--check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
    }

    #[test]
    fn fails_on_a_file_that_differs_and_names_it() {
        let repository = Repository::new();
        repository.anb(&["skill", "skills/anb"]);
        let edited = repository.read("skills/anb/references/messages.md") + "\nA line of my own.\n";
        repository.write("skills/anb/references/messages.md", &edited);
        let checked = repository.anb(&["skill", "skills/anb", "--check"]);
        assert_eq!(checked.status.code(), Some(1), "{checked:?}");
        assert_eq!(
            stdout(&checked).lines().next(),
            Some(
                "error[skill-differs]: skills/anb/references/messages.md differs from what anb skill writes"
            )
        );
    }

    #[test]
    fn fails_on_a_missing_file() {
        let repository = Repository::new();
        repository.anb(&["skill", "skills/anb"]);
        fs::remove_file(repository.root().join("skills/anb/SKILL.md")).unwrap();
        let checked = repository.anb(&["skill", "skills/anb", "--check"]);
        assert_eq!(checked.status.code(), Some(1), "{checked:?}");
        assert!(
            stdout(&checked).contains("skills/anb/SKILL.md"),
            "{checked:?}"
        );
    }

    #[test]
    fn leaves_the_directory_as_it_was() {
        let repository = Repository::new();
        repository.anb(&["skill", "skills/anb"]);
        repository.write("skills/anb/SKILL.md", "my own skill\n");
        repository.anb(&["skill", "skills/anb", "--check"]);
        assert_eq!(repository.read("skills/anb/SKILL.md"), "my own skill\n");
    }
}
