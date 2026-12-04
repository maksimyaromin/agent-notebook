//! `anb hook --agent codex`: what each hook event of a Codex session
//! brings, read from the event on standard input and printed in the reply
//! Codex reads.

use super::*;

/// Events written from the shapes Codex documents, each naming the working
/// directory `/home/user/my-project`.
const EVENTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/harness/codex");

/// The event of the fixture `name`, as it reaches a hook run in
/// `repository`.
fn event(repository: &Repository, name: &str) -> Value {
    let text = fs::read_to_string(format!("{EVENTS}/{name}.json")).unwrap();
    let mut event: Value = serde_json::from_str(&text).unwrap();
    event["cwd"] = json!(repository.root().to_str().unwrap());
    event
}

/// Runs the hook on `event` and returns the text its reply adds to the
/// session; empty when it printed nothing.
fn added(repository: &Repository, event: &Value) -> String {
    let mut command = repository.command(&["hook", "--agent", "codex"]);
    command.env("HOME", repository.root());
    super::added(&Repository::fed(command, event), event)
}

/// A repository with a rule that names no path, a decision bound to
/// `src/index.ts` and one bound to `src/module.ts` and `src/legacy.ts`.
fn with_records() -> Repository {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/rules/decision.ship-only-paid-orders.md",
        "Never ship an order before it is paid",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/decisions/decision.index-exports-one-module.md",
        "The index exports one module",
        "2026-12-02",
        "paths:\n  - src/index.ts\n",
        "",
    );
    repository.record(
        ".agent-notebook/decisions/decision.legacy-code-moves-to-modules.md",
        "Legacy code moves to src/modules",
        "2026-12-02",
        "paths:\n  - src/module.ts\n  - src/legacy.ts\n",
        "",
    );
    repository.write("src/index.ts", "export * from './module';\n");
    repository.write("src/module.ts", "export const answer = 41;\n");
    repository.write("src/legacy.ts", "export const legacy = true;\n");
    repository
}

#[test]
fn a_session_start_of_every_source_gives_the_session_text() {
    let repository = with_records();
    for source in ["startup", "resume", "clear", "compact", "fork"] {
        let event = event(&repository, &format!("session-start-{source}"));
        assert_eq!(
            added(&repository, &event),
            "agent-notebook: no current task

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Never ship an order before it is paid",
            "{source}"
        );
    }
}

#[test]
fn a_prompt_gives_the_records_it_shares_words_with() {
    let repository = with_records();
    let mut event = event(&repository, "user-prompt-submit");
    event["prompt"] = json!("does the index export one module?");
    assert_eq!(
        added(&repository, &event),
        "agent-notebook: 1 record matches this message
  decision.index-exports-one-module: The index exports one module
`anb show <name>` prints a record."
    );
}

#[test]
fn a_patch_gives_the_records_bound_to_each_file_it_adds_changes_moves_or_deletes_once() {
    let repository = with_records();
    for (record, title, path) in [
        (
            "decision.greetings-are-constants",
            "Greetings are constants",
            "src/greeting.ts",
        ),
        (
            "decision.modules-export-one-value",
            "A module exports one value",
            "src/modules/main.ts",
        ),
    ] {
        repository.record(
            &format!(".agent-notebook/decisions/{record}.md"),
            title,
            "2026-12-03",
            &format!("paths:\n  - {path}\n"),
            "",
        );
    }
    let event = event(&repository, "pre-tool-use-apply-patch");
    assert_eq!(
        added(&repository, &event),
        "agent-notebook: 1 decision is bound to src/greeting.ts
  decision  decision.greetings-are-constants: Greetings are constants
    The code it is bound to no longer exists. Read it as history until it is bound again.
Read it before you change what it describes: .agent-notebook/decisions/decision.greetings-are-constants.md

agent-notebook: 1 decision is bound to src/index.ts
  decision  decision.index-exports-one-module: The index exports one module
Read it before you change what it describes: .agent-notebook/decisions/decision.index-exports-one-module.md

agent-notebook: 1 decision is bound to src/module.ts
  decision  decision.legacy-code-moves-to-modules: Legacy code moves to src/modules
Read it before you change what it describes: .agent-notebook/decisions/decision.legacy-code-moves-to-modules.md

agent-notebook: 1 decision is bound to src/modules/main.ts
  decision  decision.modules-export-one-value: A module exports one value
    The code it is bound to no longer exists. Read it as history until it is bound again.
Read it before you change what it describes: .agent-notebook/decisions/decision.modules-export-one-value.md"
    );
    assert_eq!(added(&repository, &event), "");
}

#[test]
fn a_shell_command_brings_nothing() {
    let repository = with_records();
    let event = event(&repository, "pre-tool-use-bash");
    assert_eq!(added(&repository, &event), "");
}

#[test]
fn a_patch_whose_texts_pass_the_cap_names_records_up_to_it_and_the_rest_at_the_next_patches() {
    let repository = with_records();
    let title = "A decision whose title runs long enough to fill the cap ".repeat(4);
    for (file, prefix) in [("src/index.ts", "index"), ("src/legacy.ts", "legacy")] {
        for decision in 0..12 {
            repository.record(
                &format!(".agent-notebook/decisions/decision.{prefix}-{decision:02}.md"),
                &title,
                "2026-12-01",
                &format!("paths:\n  - {file}\n"),
                "",
            );
        }
    }
    let event = event(&repository, "pre-tool-use-apply-patch");
    let mut named = Vec::new();
    loop {
        let text = added(&repository, &event);
        if text.is_empty() {
            break;
        }
        assert!(text.chars().count() <= 2_500, "{}", text.chars().count());
        named.extend(text.lines().filter_map(|line| {
            let line = line.strip_prefix("  decision  ")?;
            Some(line.split_once(':')?.0.to_owned())
        }));
    }
    named.sort();
    let mut expected: Vec<String> = ["index", "legacy"]
        .iter()
        .flat_map(|prefix| (0..12).map(move |decision| format!("decision.{prefix}-{decision:02}")))
        .chain([
            "decision.index-exports-one-module".to_owned(),
            "decision.legacy-code-moves-to-modules".to_owned(),
        ])
        .collect();
    expected.sort();
    assert_eq!(named, expected);
}

mod a_notebook_that_requires_a_newer_anb {
    use super::*;

    #[test]
    fn opens_the_session_start_text_with_the_requirement_and_tells_the_person() {
        let repository = requiring("999.0.0");
        let event = event(&repository, "session-start-startup");
        let mut command = repository.command(&["hook", "--agent", "codex"]);
        command.env("HOME", repository.root());
        let output = Repository::fed(command, &event);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(reply["systemMessage"], json!(notice()), "{reply}");
        assert_eq!(
            reply["hookSpecificOutput"]["additionalContext"],
            json!(format!("{}\n\n{SESSION_START}", requirement_part())),
            "{reply}"
        );
    }

    #[test]
    fn keeps_the_requirement_whole_where_the_task_gives_way_to_the_cap() {
        let repository = with_records();
        repository.record(
            ".agent-notebook/tasks/task.long-log.md",
            "A task with a long log",
            "2026-12-01",
            "",
            &format!("- 2026-12-03 Alice Baker: {}\n", "third ".repeat(1000)),
        );
        assert!(repository.anb(&["start", "task.long-log"]).status.success());
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nmin-version = \"999.0.0\"\n",
        );
        let event = event(&repository, "session-start-startup");
        let mut command = repository.command(&["hook", "--agent", "codex"]);
        command.env("HOME", repository.root());
        let reply: Value =
            serde_json::from_slice(&Repository::fed(command, &event).stdout).unwrap();
        let text = reply["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap();
        assert!(length(text) <= 2_500, "{}", length(text));
        assert!(
            text.starts_with(&format!("{}\n\n", requirement_part())),
            "{text}"
        );
        let last = text
            .lines()
            .find(|line| line.starts_with("  Last log entry (2026-12-03, Alice Baker): third"))
            .expect(text);
        assert!(last.ends_with('…'), "{last}");
    }
}
