//! The events `anb hook --agent claude-code` reads: the ones recorded from
//! Claude Code for the tests of its adapter, pointed at the repository
//! measured.

use serde_json::Value;
use std::path::Path;

pub const SESSION_START: &str = include_str!(
    "../../../../crates/anb/tests/fixtures/harness/claude-code/session-start-startup.json"
);
pub const FIRST_TOUCH: &str = include_str!(
    "../../../../crates/anb/tests/fixtures/harness/claude-code/pre-tool-use-read.json"
);
pub const PROMPT: &str = include_str!(
    "../../../../crates/anb/tests/fixtures/harness/claude-code/user-prompt-submit.json"
);
pub const SHELL_COMMAND: &str = include_str!(
    "../../../../crates/anb/tests/fixtures/harness/claude-code/pre-tool-use-bash.json"
);

/// The `recorded` event as session `session` sends it from the repository
/// at `root`: a file it reads is `file`, relative to `root`, and a prompt
/// or a shell command is `text`.
///
/// # Errors
/// A recorded event that is not a JSON object.
pub fn event(
    recorded: &str,
    root: &Path,
    session: &str,
    file: &str,
    text: &str,
) -> Result<String, String> {
    let mut event: Value = serde_json::from_str(recorded).map_err(|error| error.to_string())?;
    let fields = event
        .as_object_mut()
        .ok_or("a recorded event is a JSON object")?;
    fields.insert("session_id".to_owned(), session.into());
    fields.insert("cwd".to_owned(), root.display().to_string().into());
    if fields.contains_key("prompt") {
        fields.insert("prompt".to_owned(), text.into());
    }
    if let Some(input) = fields.get_mut("tool_input").and_then(Value::as_object_mut) {
        if input.contains_key("command") {
            input.insert("command".to_owned(), text.into());
        } else {
            input.insert(
                "file_path".to_owned(),
                root.join(file).display().to_string().into(),
            );
        }
    }
    Ok(event.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(text: &str, pointer: &str) -> Value {
        serde_json::from_str::<Value>(text).unwrap()[pointer].clone()
    }

    #[test]
    fn a_touch_reads_the_file_in_the_repository_measured() {
        let text = event(
            FIRST_TOUCH,
            Path::new("/work/repo"),
            "latency-1",
            "src/a.ts",
            "",
        )
        .unwrap();
        let event: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(event["cwd"], "/work/repo");
        assert_eq!(event["session_id"], "latency-1");
        assert_eq!(event["tool_input"]["file_path"], "/work/repo/src/a.ts");
    }

    #[test]
    fn a_prompt_says_the_text_it_is_given() {
        let text = event(
            PROMPT,
            Path::new("/work/repo"),
            "latency-2",
            "src/a.ts",
            "queue retry",
        )
        .unwrap();
        assert_eq!(field(&text, "prompt"), "queue retry");
        assert_eq!(field(&text, "hook_event_name"), "UserPromptSubmit");
    }

    #[test]
    fn a_shell_command_runs_the_text_it_is_given_and_gains_no_file() {
        let text = event(
            SHELL_COMMAND,
            Path::new("/work/repo"),
            "latency-4",
            "src/a.ts",
            "grep -n x src/a.ts",
        )
        .unwrap();
        let event: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(event["cwd"], "/work/repo");
        assert_eq!(event["tool_name"], "Bash");
        assert_eq!(event["tool_input"]["command"], "grep -n x src/a.ts");
        assert_eq!(event["tool_input"]["file_path"], Value::Null);
    }

    #[test]
    fn a_session_start_gains_no_prompt_and_no_file() {
        let text = event(
            SESSION_START,
            Path::new("/work/repo"),
            "latency-3",
            "src/a.ts",
            "queue",
        )
        .unwrap();
        assert_eq!(field(&text, "prompt"), Value::Null);
        assert_eq!(field(&text, "tool_input"), Value::Null);
        assert_eq!(field(&text, "source"), "startup");
    }
}
