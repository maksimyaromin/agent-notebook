//! What an agent's own record of a session says: the tokens it used, its
//! last message, and whether anything of the person who runs the bench
//! reached it.

use crate::agent::Agent;
use serde_json::Value;

#[derive(Debug, Default, PartialEq)]
pub struct Transcript {
    /// Tokens the model read, cached ones included.
    pub input_tokens: u64,
    /// The part of `input_tokens` read from the cache.
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
    /// What the session cost, where the agent reports it.
    pub cost_usd: Option<f64>,
    /// The agent's last message.
    pub answer: String,
    /// The session ran to its end rather than stopping on an error or a
    /// limit.
    pub finished: bool,
    /// The session stopped at the limit of turns the bench sets.
    pub turn_limit: bool,
    /// The first part of the person's own setup the session shows, if any:
    /// such a session measures that setup and not the variant.
    pub leak: Option<String>,
}

/// Reads the JSON lines an agent printed for one session.
/// `user_skills` are the names of the skills in the person's own skill
/// directory, which a session must not offer.
#[must_use]
pub fn read(agent: Agent, lines: &str, user_skills: &[String]) -> Transcript {
    let events: Vec<Value> = lines
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    match agent {
        Agent::ClaudeCode => claude_code(&events, user_skills),
        Agent::Codex => codex(&events),
    }
}

/// Claude Code's `stream-json`: the `init` event names what the session
/// loaded, and the `result` event closes it with the usage of the whole
/// session.
fn claude_code(events: &[Value], user_skills: &[String]) -> Transcript {
    let mut transcript = Transcript {
        leak: claude_code_leak(events, user_skills),
        ..Transcript::default()
    };
    if let Some(result) = events.iter().rev().find(|event| event["type"] == "result") {
        let usage = &result["usage"];
        let tokens = |field: &str| usage[field].as_u64().unwrap_or(0);
        transcript.input_tokens = tokens("input_tokens")
            + tokens("cache_creation_input_tokens")
            + tokens("cache_read_input_tokens");
        transcript.cached_input_tokens = tokens("cache_read_input_tokens");
        transcript.output_tokens = tokens("output_tokens");
        transcript.cost_usd = result["total_cost_usd"].as_f64();
        result["result"]
            .as_str()
            .unwrap_or_default()
            .clone_into(&mut transcript.answer);
        transcript.finished = result["subtype"] == "success";
        transcript.turn_limit = result["subtype"] == "error_max_turns";
    }
    transcript
}

fn claude_code_leak(events: &[Value], user_skills: &[String]) -> Option<String> {
    let Some(init) = events
        .iter()
        .find(|event| event["type"] == "system" && event["subtype"] == "init")
    else {
        return Some("the session did not start".to_owned());
    };
    let list = |field: &str| init[field].as_array().cloned().unwrap_or_default();
    if let Some(plugin) = list("plugins")
        .iter()
        .find(|plugin| plugin["path"] != "builtin")
    {
        return Some(format!(
            "a plugin loaded: {}",
            plugin["name"].as_str().unwrap_or_default()
        ));
    }
    if let Some(server) = list("mcp_servers").first() {
        return Some(format!(
            "an MCP server loaded: {}",
            server["name"].as_str().unwrap_or_default()
        ));
    }
    list("skills")
        .iter()
        .filter_map(Value::as_str)
        .find(|skill| user_skills.iter().any(|own| own == skill))
        .map(|skill| format!("a skill of the person loaded: {skill}"))
}

/// Codex's `exec --json`: each turn reports its usage when it completes,
/// and the agent's messages are items.
fn codex(events: &[Value]) -> Transcript {
    let mut transcript = Transcript::default();
    for event in events {
        match event["type"].as_str() {
            Some("turn.completed") => {
                let usage = &event["usage"];
                let tokens = |field: &str| usage[field].as_u64().unwrap_or(0);
                transcript.input_tokens += tokens("input_tokens");
                transcript.cached_input_tokens += tokens("cached_input_tokens");
                transcript.output_tokens += tokens("output_tokens");
                transcript.finished = true;
            }
            Some("turn.failed") => transcript.finished = false,
            Some("item.completed") => {
                let item = &event["item"];
                match item["type"].as_str() {
                    Some("agent_message") => {
                        item["text"]
                            .as_str()
                            .unwrap_or_default()
                            .clone_into(&mut transcript.answer);
                    }
                    Some("mcp_tool_call") if transcript.leak.is_none() => {
                        transcript.leak = Some(format!(
                            "an MCP tool called: {}",
                            item["server"].as_str().unwrap_or_default()
                        ));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    if !events.iter().any(|event| event["type"] == "thread.started") {
        transcript.leak = Some("the session did not start".to_owned());
    }
    transcript
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLAUDE_CODE: &str = r#"{"type":"system","subtype":"hook_started","hook_name":"SessionStart:startup"}
{"type":"system","subtype":"init","mcp_servers":[],"skills":["anb","debug"],"plugins":[{"name":"cc-plugin-verbs","path":"builtin"}]}
{"type":"assistant","message":{"content":[{"type":"text","text":"Reading the file."}]}}
{"type":"result","subtype":"success","is_error":false,"num_turns":5,"result":"I added removeOrder.","total_cost_usd":0.00396,"usage":{"input_tokens":8,"cache_creation_input_tokens":11156,"cache_read_input_tokens":75706,"output_tokens":1948}}
"#;

    const CODEX: &str = r#"{"type":"thread.started","thread_id":"01a2"}
{"type":"turn.started"}
{"type":"item.completed","item":{"id":"item_2","type":"agent_message","text":"Reading the notebook first."}}
{"type":"item.completed","item":{"id":"item_7","type":"agent_message","text":"Added removeOrder."}}
{"type":"turn.completed","usage":{"input_tokens":84933,"cached_input_tokens":73984,"output_tokens":816}}
"#;

    #[test]
    fn a_claude_code_session_reports_its_tokens_cost_and_last_message() {
        let transcript = read(Agent::ClaudeCode, CLAUDE_CODE, &[]);
        assert_eq!(
            transcript,
            Transcript {
                input_tokens: 86_870,
                cached_input_tokens: 75_706,
                output_tokens: 1_948,
                cost_usd: Some(0.00396),
                answer: "I added removeOrder.".to_owned(),
                finished: true,
                turn_limit: false,
                leak: None,
            }
        );
    }

    #[test]
    fn a_claude_code_session_stopped_by_its_turn_limit_is_not_finished() {
        let stopped = CLAUDE_CODE.replace(
            r#""subtype":"success","is_error":false"#,
            r#""subtype":"error_max_turns","is_error":true"#,
        );
        let transcript = read(Agent::ClaudeCode, &stopped, &[]);
        assert!(!transcript.finished);
        assert!(transcript.turn_limit);
    }

    #[test]
    fn a_claude_code_session_with_a_plugin_of_the_person_leaks() {
        let leaking = CLAUDE_CODE.replace(
            r#""path":"builtin""#,
            r#""path":"/home/user/.claude/plugins/notes""#,
        );
        assert_eq!(
            read(Agent::ClaudeCode, &leaking, &[]).leak.as_deref(),
            Some("a plugin loaded: cc-plugin-verbs")
        );
    }

    #[test]
    fn a_claude_code_session_with_an_mcp_server_leaks() {
        let leaking = CLAUDE_CODE.replace(
            r#""mcp_servers":[]"#,
            r#""mcp_servers":[{"name":"tracker","status":"connected"}]"#,
        );
        assert_eq!(
            read(Agent::ClaudeCode, &leaking, &[]).leak.as_deref(),
            Some("an MCP server loaded: tracker")
        );
    }

    #[test]
    fn a_claude_code_session_offering_a_skill_of_the_person_leaks() {
        let transcript = read(Agent::ClaudeCode, CLAUDE_CODE, &["debug".to_owned()]);
        assert_eq!(
            transcript.leak.as_deref(),
            Some("a skill of the person loaded: debug")
        );
    }

    #[test]
    fn a_session_that_never_started_did_not_finish_and_is_set_aside() {
        let transcript = read(Agent::ClaudeCode, "", &[]);
        assert!(!transcript.finished);
        assert_eq!(
            transcript.leak.as_deref(),
            Some("the session did not start")
        );
    }

    #[test]
    fn a_codex_session_reports_its_tokens_and_last_message() {
        let transcript = read(Agent::Codex, CODEX, &[]);
        assert_eq!(
            transcript,
            Transcript {
                input_tokens: 84_933,
                cached_input_tokens: 73_984,
                output_tokens: 816,
                cost_usd: None,
                answer: "Added removeOrder.".to_owned(),
                finished: true,
                turn_limit: false,
                leak: None,
            }
        );
    }

    #[test]
    fn a_codex_session_that_called_an_mcp_tool_leaks() {
        let leaking = CODEX.replace(
            r#"{"type":"turn.completed""#,
            "{\"type\":\"item.completed\",\"item\":{\"type\":\"mcp_tool_call\",\"server\":\"tracker\"}}\n{\"type\":\"turn.completed\"",
        );
        assert_eq!(
            read(Agent::Codex, &leaking, &[]).leak.as_deref(),
            Some("an MCP tool called: tracker")
        );
    }
}
