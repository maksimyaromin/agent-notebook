//! Claude Code's session transcripts, read as the messages a person typed
//! and the tool calls that followed them.

use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Typed(String),
    /// The input of a tool call, as JSON text.
    ToolCall(String),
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

/// Whether a user message is one a person typed, by the fields the Agent
/// SDK documents for its user messages: a message the client marks as not
/// the user's (`isSynthetic`), one of a subagent (`parent_tool_use_id`,
/// `agent_id`) and one with an origin other than `human` are not. The
/// documentation names no other marker, so an entry the file marks in a way
/// of its own (a command's output, a summary after compaction) counts as
/// typed; `--keys` shows which keys the entries carry.
fn from_person(entry: &Map<String, Value>) -> bool {
    let synthetic = entry.get("isSynthetic").and_then(Value::as_bool) == Some(true);
    let subagent = entry
        .get("parent_tool_use_id")
        .is_some_and(|id| !id.is_null())
        || entry.get("agent_id").is_some();
    let origin = entry
        .get("origin")
        .and_then(|origin| origin.get("kind"))
        .and_then(Value::as_str);
    !synthetic && !subagent && origin.is_none_or(|kind| kind == "human")
}

fn typed(entry: &Map<String, Value>) -> Option<String> {
    match entry.get("message")?.get("content")? {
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
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"}}"#,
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
            r#"{"type":"user","message":{"role":"user","content":"The fetched page"},"isSynthetic":true}"#,
            r#"{"type":"user","message":{"role":"user","content":"Read the cart module"},"parent_tool_use_id":"toolu_02"}"#,
            r#"{"type":"user","message":{"role":"user","content":"Read the orders module"},"agent_id":"a1"}"#,
            r#"{"type":"user","message":{"role":"user","content":"The tests finished"},"origin":{"kind":"task-notification"}}"#,
        ]
        .join("\n");
        assert_eq!(session(&text).events, []);
    }

    #[test]
    fn the_tool_calls_of_the_assistant_and_a_compaction_keep_their_place_among_the_messages() {
        let text = [
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Reading it."},{"type":"tool_use","id":"toolu_01","name":"Read","input":{"file_path":"src/cart.ts"}}]}}"#,
            r#"{"type":"system","subtype":"compact_boundary","compact_metadata":{"trigger":"manual","pre_tokens":1200}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Raise it to sixty"}}"#,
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
            r#"{"type":"user","message":{"role":"user","content":"Where is the cart limit set?"}}"#,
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
