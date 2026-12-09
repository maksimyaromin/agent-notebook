//! Claude Code's session transcripts, read as the messages a person typed
//! and the tool calls that followed them.

use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Typed(String),
    /// The input of a tool call, as JSON text.
    ToolCall(String),
    /// The text a hook added to the session, such as the one an installed
    /// anb prints at session start.
    Hook(String),
    Compacted,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub events: Vec<Event>,
    /// Lines that are not a JSON object.
    pub unreadable: usize,
}

pub fn session(text: &str) -> Session {
    let mut session = Session::default();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let Ok(Value::Object(entry)) = serde_json::from_str::<Value>(line) else {
            session.unreadable += 1;
            continue;
        };
        match entry.get("type").and_then(Value::as_str) {
            Some("user") if from_person(&entry) => {
                session.events.extend(typed(&entry).map(Event::Typed));
            }
            Some("attachment") => session.events.extend(attachment(&entry)),
            Some("assistant") => session.events.extend(tool_calls(&entry)),
            Some("system")
                if entry.get("subtype").and_then(Value::as_str) == Some("compact_boundary") =>
            {
                session.events.push(Event::Compacted);
            }
            _ => {}
        }
    }
    session
}

/// For each type of entry, how many entries carry each top-level key. Keys
/// alone, never a value: the fields a transcript uses beyond the documented
/// ones can be seen without reading a message.
pub fn keys(text: &str) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut counted: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for line in text.lines() {
        let Ok(Value::Object(entry)) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let kind = entry
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let keys = counted.entry(kind.to_owned()).or_default();
        for key in entry.keys() {
            *keys.entry(key.clone()).or_default() += 1;
        }
    }
    counted
}

fn tool_calls(entry: &Map<String, Value>) -> Vec<Event> {
    let Some(Value::Array(blocks)) = entry
        .get("message")
        .and_then(|message| message.get("content"))
    else {
        return Vec::new();
    };
    blocks
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("tool_use"))
        .filter_map(|block| block.get("input"))
        .map(|input| Event::ToolCall(input.to_string()))
        .collect()
}

/// Whether a user entry is a message a person typed. Claude Code marks
/// one with the origin `human`; the other entries it writes in the
/// person's turn carry no origin: a slash command and its output, a
/// skill's body, a summary after compaction, an interruption. A transcript
/// of a version that wrote no origin therefore yields no message. A message
/// the client marks as not the user's (`isSynthetic`) and one of a subagent
/// (`parent_tool_use_id`, `agent_id`) are not typed whatever their origin.
fn from_person(entry: &Map<String, Value>) -> bool {
    let synthetic = entry.get("isSynthetic").and_then(Value::as_bool) == Some(true);
    let subagent = entry
        .get("parent_tool_use_id")
        .is_some_and(|id| !id.is_null())
        || entry.get("agent_id").is_some();
    !synthetic && !subagent && is_human(entry)
}

fn is_human(entry: &Map<String, Value>) -> bool {
    entry
        .get("origin")
        .and_then(|origin| origin.get("kind"))
        .and_then(Value::as_str)
        == Some("human")
}

fn attachment(entry: &Map<String, Value>) -> Option<Event> {
    queued(entry)
        .map(Event::Typed)
        .or_else(|| hook_text(entry).map(Event::Hook))
}

/// The text a hook added to the session, which Claude Code writes as an
/// attachment of type `hook_additional_context`.
fn hook_text(entry: &Map<String, Value>) -> Option<String> {
    let attachment = entry.get("attachment")?.as_object()?;
    if attachment.get("type").and_then(Value::as_str) != Some("hook_additional_context") {
        return None;
    }
    let lines: Vec<&str> = attachment
        .get("content")?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    Some(lines.join("\n"))
}

/// The prompt of a message the person sent while the agent was working:
/// Claude Code writes it as an attachment of type `queued_command` and no
/// user entry.
fn queued(entry: &Map<String, Value>) -> Option<String> {
    let attachment = entry.get("attachment")?.as_object()?;
    if attachment.get("type").and_then(Value::as_str) != Some("queued_command")
        || !is_human(attachment)
    {
        return None;
    }
    text(attachment.get("prompt")?)
}

fn typed(entry: &Map<String, Value>) -> Option<String> {
    text(entry.get("message")?.get("content")?)
}

fn text(content: &Value) -> Option<String> {
    match content {
        Value::String(text) => Some(text.clone()),
        Value::Array(blocks) => {
            let texts: Vec<&str> = blocks
                .iter()
                .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .collect();
            (!texts.is_empty()).then(|| texts.join("\n"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> Event {
        Event::Typed(text.to_owned())
    }

    #[test]
    fn a_message_a_person_typed_is_read_as_text_whether_its_content_is_a_string_or_blocks() {
        let text = concat!(
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"},"origin":{"kind":"human"}}"#,
            "\n",
            r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"Raise it"},{"type":"text","text":"to sixty"}]},"origin":{"kind":"human"}}"#,
            "\n",
        );
        assert_eq!(
            session(text).events,
            [
                typed("Where is the cart limit set?"),
                typed("Raise it\nto sixty")
            ]
        );
    }

    #[test]
    fn a_tool_result_a_synthetic_message_a_subagent_s_message_and_a_notification_are_not_typed() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"toolu_01","content":"export const MAX_ITEMS = 50;"}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":"The fetched page"},"isSynthetic":true,"origin":{"kind":"human"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Read the cart module"},"parent_tool_use_id":"toolu_02","origin":{"kind":"human"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Read the orders module"},"agent_id":"a1","origin":{"kind":"human"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"The tests finished"},"origin":{"kind":"task-notification"}}"#,
        ]
        .join("\n");
        assert_eq!(session(&text).events, []);
    }

    #[test]
    fn what_claude_code_writes_in_the_person_s_turn_without_the_person_s_origin_is_not_typed() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":"<command-name>/model</command-name>\n<command-message>model</command-message>\n<command-args></command-args>"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"<local-command-stdout>Set model to haiku</local-command-stdout>"}}"#,
            r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"Base directory for this skill: /home/alice/.claude/skills/review\n\nReview the diff."}]},"isMeta":true}"#,
            r#"{"type":"user","message":{"role":"user","content":"This session is being continued from a previous conversation. The cart limit was raised."},"isCompactSummary":true}"#,
            r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"[Request interrupted by user]"}]}}"#,
        ]
        .join("\n");
        assert_eq!(session(&text).events, []);
    }

    #[test]
    fn a_message_the_person_sent_while_the_agent_worked_is_typed_where_it_was_queued() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":"and the refund limit","commandMode":"prompt","origin":{"kind":"human"}}}"#,
            r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":"<task-notification>The tests finished</task-notification>","commandMode":"task-notification","origin":{"kind":"task-notification"}}}"#,
            r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":[{"type":"text","text":"[Image #1] this receipt"},{"type":"image","source":{"type":"base64","media_type":"image/png","data":"iVBORw0KGgo="}}],"commandMode":"prompt","origin":{"kind":"human"}}}"#,
        ]
        .join("\n");
        assert_eq!(
            session(&text).events,
            [
                typed("Where is the cart limit set?"),
                typed("and the refund limit"),
                typed("[Image #1] this receipt"),
            ]
        );
    }

    #[test]
    fn the_text_a_hook_added_to_the_session_keeps_its_place_among_the_messages() {
        let text = [
            r#"{"type":"attachment","attachment":{"type":"hook_additional_context","content":["agent-notebook: 1 rule","  decision.prices-are-integers-in-cents: Prices are integers in cents"],"hookEvent":"SessionStart"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"},"origin":{"kind":"human"}}"#,
        ]
        .join("\n");
        assert_eq!(
            session(&text).events,
            [
                Event::Hook(
                    "agent-notebook: 1 rule\n  decision.prices-are-integers-in-cents: Prices are integers in cents"
                        .to_owned()
                ),
                typed("Where is the cart limit set?"),
            ]
        );
    }

    #[test]
    fn the_tool_calls_of_the_assistant_and_a_compaction_keep_their_place_among_the_messages() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Reading it."},{"type":"tool_use","id":"toolu_01","name":"Read","input":{"file_path":"src/cart.ts"}}]}}"#,
            r#"{"type":"system","subtype":"compact_boundary","compact_metadata":{"trigger":"manual","pre_tokens":1200}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Raise it to sixty"},"origin":{"kind":"human"}}"#,
        ]
        .join("\n");
        assert_eq!(
            session(&text).events,
            [
                typed("Where is the cart limit set?"),
                Event::ToolCall(r#"{"file_path":"src/cart.ts"}"#.to_owned()),
                Event::Compacted,
                typed("Raise it to sixty"),
            ]
        );
    }

    #[test]
    fn the_keys_of_the_entries_are_counted_by_the_type_of_the_entry() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"The fetched page"},"isSynthetic":true}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[]}}"#,
        ]
        .join("\n");
        let counted: Vec<(String, String, usize)> = keys(&text)
            .into_iter()
            .flat_map(|(kind, keys)| {
                keys.into_iter()
                    .map(move |(key, count)| (kind.clone(), key, count))
            })
            .collect();
        let expected = [
            ("assistant", "message", 1),
            ("assistant", "type", 1),
            ("user", "isSynthetic", 1),
            ("user", "message", 2),
            ("user", "type", 2),
        ]
        .map(|(kind, key, count)| (kind.to_owned(), key.to_owned(), count));
        assert_eq!(counted, expected);
    }

    #[test]
    fn a_line_that_is_not_a_json_object_is_counted_and_skipped() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"user","message":{"role":"us"#,
        ]
        .join("\n");
        let read = session(&text);
        assert_eq!(
            (read.events, read.unreadable),
            (vec![typed("Where is the cart limit set?")], 1)
        );
    }
}
