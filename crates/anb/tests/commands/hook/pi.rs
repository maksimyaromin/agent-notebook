//! `anb hook --agent pi`: what each event the Pi extension passes on
//! brings, printed as one JSON object whose `text` the extension hands to
//! Pi in Pi's own return values.

use super::*;

/// Events the extension sends, each naming the working directory
/// `/home/user/my-project`.
const EVENTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/harness/pi");

/// The event of the fixture `name`, as it reaches a hook run in
/// `repository`.
fn event(repository: &Repository, name: &str) -> Value {
    let text = fs::read_to_string(format!("{EVENTS}/{name}.json")).unwrap();
    let mut event: Value = serde_json::from_str(&text).unwrap();
    let root = repository.root().to_str().unwrap();
    event["cwd"] = json!(root);
    if let Some(path) = event.pointer("/input/path").and_then(Value::as_str)
        && let Some(relative) = path.strip_prefix(DOCUMENTED_DIRECTORY)
    {
        event["input"]["path"] = json!(format!("{root}{relative}"));
    }
    event
}

/// The object the hook printed on `event`, after checking that it exited
/// 0 and wrote nothing to standard error; `None` when it printed nothing.
fn replied(repository: &Repository, event: &Value) -> Option<Value> {
    let command = repository.command(&["hook", "--agent", "pi"]);
    let output = Repository::fed(command, event);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(stderr(&output), "", "{output:?}");
    (!output.stdout.is_empty()).then(|| serde_json::from_slice(&output.stdout).unwrap())
}

/// The text the hook printed on `event`, after checking that its object
/// carries nothing else; empty when it printed nothing.
fn printed(repository: &Repository, event: &Value) -> String {
    let Some(reply) = replied(repository, event) else {
        return String::new();
    };
    assert_eq!(reply.as_object().unwrap().len(), 1, "{reply}");
    reply["text"].as_str().unwrap().to_owned()
}

mod a_session_start {
    use super::*;

    #[test]
    fn of_every_reason_and_after_a_compaction_gives_the_session_text() {
        let repository = with_rules();
        for reason in ["startup", "reload", "new", "resume", "fork", "compact"] {
            let event = event(&repository, &format!("session-start-{reason}"));
            assert_eq!(printed(&repository, &event), SESSION_START, "{reason}");
        }
    }
}

mod a_tool_result {
    use super::*;

    #[test]
    fn of_read_edit_or_write_gives_the_records_bound_to_the_file_once_in_a_session() {
        for tool in ["read", "edit", "write"] {
            let repository = with_rules();
            let event = event(&repository, &format!("tool-{tool}"));
            assert_eq!(printed(&repository, &event), FIRST_TOUCH, "{tool}");
            assert_eq!(printed(&repository, &event), "", "{tool}");
        }
    }

    #[test]
    fn of_another_tool_gives_nothing() {
        let repository = with_rules();
        let mut ls = event(&repository, "tool-read");
        ls["tool"] = json!("ls");
        ls["input"] = json!({ "path": "src/index.ts" });
        assert_eq!(printed(&repository, &ls), "");
    }

    /// The event of `tool` called with `input`.
    fn calling(repository: &Repository, tool: &str, input: Value) -> Value {
        let mut event = event(repository, "tool-read");
        event["tool"] = json!(tool);
        event["input"] = input;
        event
    }

    #[test]
    fn of_bash_gives_the_records_bound_to_a_file_its_command_names() {
        let repository = with_rules();
        let event = calling(
            &repository,
            "bash",
            json!({ "command": "cat src/index.ts" }),
        );
        assert_eq!(
            replied(&repository, &event),
            Some(json!({ "text": FIRST_TOUCH }))
        );
    }

    #[test]
    fn of_powershell_gives_the_records_bound_to_a_file_its_command_names() {
        let repository = with_rules();
        let event = calling(
            &repository,
            "powershell",
            json!({ "command": r"Get-Content src\index.ts" }),
        );
        assert_eq!(printed(&repository, &event), FIRST_TOUCH);
    }

    #[test]
    fn of_grep_over_a_file_gives_the_records_bound_to_it() {
        let repository = with_rules();
        let event = calling(
            &repository,
            "grep",
            json!({ "pattern": "export", "path": "src/index.ts" }),
        );
        assert_eq!(printed(&repository, &event), FIRST_TOUCH);
    }

    #[test]
    fn of_grep_over_a_directory_or_without_a_path_gives_nothing() {
        let repository = with_rules();
        bind_to_the_source_directory(&repository);
        for input in [
            json!({ "pattern": "export", "path": "src" }),
            json!({ "pattern": "export" }),
        ] {
            let event = calling(&repository, "grep", input.clone());
            assert_eq!(printed(&repository, &event), "", "{input}");
        }
    }

    #[test]
    fn is_given_again_after_a_new_session_or_a_compaction() {
        for reason in ["new", "compact"] {
            let repository = with_rules();
            let touch = event(&repository, "tool-read");
            printed(&repository, &touch);
            printed(
                &repository,
                &event(&repository, &format!("session-start-{reason}")),
            );
            assert_eq!(printed(&repository, &touch), FIRST_TOUCH, "{reason}");
        }
    }

    #[test]
    fn is_not_given_again_after_a_reload_a_resume_or_a_fork() {
        for reason in ["reload", "resume", "fork"] {
            let repository = with_rules();
            let touch = event(&repository, "tool-read");
            printed(&repository, &touch);
            printed(
                &repository,
                &event(&repository, &format!("session-start-{reason}")),
            );
            assert_eq!(printed(&repository, &touch), "", "{reason}");
        }
    }
}

mod a_prompt {
    use super::*;

    #[test]
    fn gives_nothing_unless_the_settings_switch_the_lines_on() {
        let repository = with_rules();
        let mut event = event(&repository, "prompt");
        event["prompt"] = json!("does the index export one module?");
        assert_eq!(printed(&repository, &event), "");
    }

    #[test]
    fn gives_the_records_whose_names_and_titles_it_shares_words_with_once_in_a_session() {
        let repository = with_rules();
        with_prompt_lines(&repository);
        let mut event = event(&repository, "prompt");
        event["prompt"] = json!("does the index export one module?");
        assert_eq!(
            printed(&repository, &event),
            "agent-notebook: 1 record matches this message
  decision.index-exports-one-module: The index exports one module
`anb show <name>` prints a record."
        );
        assert_eq!(printed(&repository, &event), "");
    }
}

mod a_notebook_that_requires_a_newer_anb {
    use super::*;

    #[test]
    fn opens_the_session_start_text_with_the_requirement_and_gives_the_notice() {
        let repository = requiring("999.0.0");
        let event = event(&repository, "session-start-startup");
        assert_eq!(
            replied(&repository, &event),
            Some(json!({
                "text": format!("{}\n\n{SESSION_START}", requirement_part()),
                "notice": notice(),
            }))
        );
    }

    #[test]
    fn gives_no_notice_beside_a_prompt() {
        let repository = requiring("999.0.0");
        with_prompt_lines(&repository);
        let mut event = event(&repository, "prompt");
        event["prompt"] = json!("does the index export one module?");
        assert!(!printed(&repository, &event).is_empty());
    }
}
