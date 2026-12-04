//! What anb delivered in a session, read from the calls the recording
//! `anb` left.

use std::fs;
use std::path::Path;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Delivery {
    /// Times a hook of the harness ran `anb hook`.
    pub hook_calls: u32,
    /// Hook calls that added a text to the session.
    pub texts: u32,
    /// Characters of those texts.
    pub characters: u32,
    /// Other anb commands, run by the agent itself.
    pub commands: u32,
    /// The agent ran `anb context` on a file.
    pub asked_for_context: bool,
    /// A hook brought a text on the touch of a file before the agent ran
    /// `anb context` on one, or in a session where it never did.
    pub hook_first: bool,
}

/// Reads the calls the recording `anb` wrote into `calls`.
///
/// # Errors
/// The directory or a file in it cannot be read.
pub fn read(calls: &Path) -> Result<Delivery, String> {
    let mut delivery = Delivery::default();
    let mut paths = Vec::new();
    for entry in fs::read_dir(calls).map_err(|error| format!("{}: {error}", calls.display()))? {
        paths.push(entry.map_err(|error| error.to_string())?.path());
    }
    paths.sort_by(|a, b| time(a).total_cmp(&time(b)));
    for path in paths {
        let read =
            || fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()));
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("hook") => {
                let reply = read()?;
                delivery.hook_calls += 1;
                let characters = text(&reply).chars().count();
                if characters > 0 {
                    delivery.texts += 1;
                    delivery.characters += u32::try_from(characters).unwrap_or(u32::MAX);
                    let event =
                        fs::read_to_string(path.with_extension("event")).unwrap_or_default();
                    if is_touch(&event) && !delivery.asked_for_context {
                        delivery.hook_first = true;
                    }
                }
            }
            Some("command") => {
                delivery.commands += 1;
                let arguments = read()?;
                let mut words = arguments.split_whitespace();
                if words.next() == Some("context")
                    && words.next().is_some_and(|word| !word.starts_with('-'))
                {
                    delivery.asked_for_context = true;
                }
            }
            _ => {}
        }
    }
    Ok(delivery)
}

/// When a call was made: the recording anb names each file after the
/// seconds since the epoch, then a dash and its process id.
fn time(path: &Path) -> f64 {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| stem.split('-').next())
        .and_then(|seconds| seconds.parse().ok())
        .unwrap_or(f64::MAX)
}

/// Whether a hook event is the touch of a file: `anb setup` installs the
/// `PreToolUse` hook only for the tools that read or change a file, Read,
/// Edit and Write in Claude Code and `apply_patch` in Codex.
fn is_touch(event: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(event)
        .is_ok_and(|event| event["hook_event_name"] == "PreToolUse")
}

/// The text a hook's reply adds to the session: the `additionalContext`
/// that Claude Code and Codex both read.
fn text(reply: &str) -> String {
    serde_json::from_str::<serde_json::Value>(reply)
        .ok()
        .and_then(|reply| {
            reply["hookSpecificOutput"]["additionalContext"]
                .as_str()
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook_reply(text: &str) -> String {
        serde_json::json!({
            "hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}
        })
        .to_string()
    }

    #[test]
    fn a_session_counts_each_hook_call_each_text_and_its_characters() {
        let calls = tempfile::tempdir().unwrap();
        let path = calls.path();
        fs::write(path.join("1.000001-11.event"), event("SessionStart")).unwrap();
        fs::write(
            path.join("1.000001-11.hook"),
            hook_reply("agent-notebook: café"),
        )
        .unwrap();
        fs::write(path.join("2.000001-12.event"), "{}").unwrap();
        fs::write(path.join("2.000001-12.hook"), "").unwrap();
        fs::write(path.join("3.000001-13.event"), "{}").unwrap();
        fs::write(path.join("3.000001-13.hook"), hook_reply("abc")).unwrap();
        fs::write(path.join("4.000001-14.command"), "context src/orders.js\n").unwrap();
        assert_eq!(
            read(path).unwrap(),
            Delivery {
                hook_calls: 3,
                texts: 2,
                characters: 23,
                commands: 1,
                asked_for_context: true,
                hook_first: false,
            }
        );
    }

    fn event(name: &str) -> String {
        serde_json::json!({"hook_event_name": name}).to_string()
    }

    /// Calls where the agent asks for the context of a file at second 2 and
    /// a hook brings a text on the touch of a file at second `touched`.
    fn asked_and_touched(touched: u32) -> Delivery {
        let calls = tempfile::tempdir().unwrap();
        let path = calls.path();
        fs::write(path.join("2.000001-12.command"), "context src/cart.js\n").unwrap();
        fs::write(
            path.join(format!("{touched}.000001-13.event")),
            event("PreToolUse"),
        )
        .unwrap();
        fs::write(
            path.join(format!("{touched}.000001-13.hook")),
            hook_reply("agent-notebook: 1 decision is bound to src/cart.js"),
        )
        .unwrap();
        read(path).unwrap()
    }

    #[test]
    fn a_hook_that_brings_a_text_on_a_touch_before_the_agent_asks_came_first() {
        let delivery = asked_and_touched(1);
        assert!(delivery.asked_for_context);
        assert!(delivery.hook_first);
    }

    #[test]
    fn a_hook_that_brings_a_text_after_the_agent_asked_did_not_come_first() {
        let delivery = asked_and_touched(13);
        assert!(delivery.asked_for_context);
        assert!(!delivery.hook_first);
    }

    #[test]
    fn asking_for_the_text_of_the_session_start_is_not_asking_for_a_file() {
        let calls = tempfile::tempdir().unwrap();
        fs::write(calls.path().join("1.000001-11.command"), "context\n").unwrap();
        fs::write(
            calls.path().join("2.000001-12.command"),
            "context --prompt refund\n",
        )
        .unwrap();
        assert!(!read(calls.path()).unwrap().asked_for_context);
    }

    #[test]
    fn a_session_without_calls_delivered_nothing() {
        let calls = tempfile::tempdir().unwrap();
        assert_eq!(read(calls.path()).unwrap(), Delivery::default());
    }
}
