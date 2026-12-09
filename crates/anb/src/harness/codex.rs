//! Codex: hook entries in `.codex/hooks.json`, events as its hooks page
//! documents them, the reply in `hookSpecificOutput.additionalContext`
//! and the instruction block in `AGENTS.md`.

use super::agents_md::AGENTS_MD;
use super::hook_file::HookFile;
use super::{Change, Event, Harness, Hooks, Moment, Repository, Shell, block};
use anb_core::config::Delivery;
use anb_core::message::Message;
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

pub struct Codex;

impl Codex {
    /// The name `anb` knows Codex by, in `--agent` and in `ANB_AGENT`.
    pub const AGENT: &str = "codex";

    /// The thread of the Codex session that runs this command. Codex names
    /// it in `CODEX_THREAD_ID` to every shell command it runs, and its hooks
    /// receive the same id as `session_id`, which stands in for the
    /// `ANB_SESSION` a Codex hook has no way to export.
    #[must_use]
    pub fn thread() -> Option<String> {
        std::env::var("CODEX_THREAD_ID")
            .ok()
            .filter(|thread| !thread.is_empty())
    }
}

/// Where Codex reads a trusted project's hooks, from the repository root.
const HOOKS_JSON: &str = ".codex/hooks.json";

/// Codex's hooks page gives every shell command, unified exec included,
/// the tool name `Bash`, and hands a hook both that command and the patch
/// of `apply_patch` in `tool_input.command`.
const HOOKS: HookFile = HookFile {
    file: HOOKS_JSON,
    command: "anb hook --agent codex",
    touch: "apply_patch|Bash",
};

/// The lines of an `apply_patch` patch that name a file: one that is
/// added, changed, deleted, or the new path of a moved one.
const FILE_LINES: [&str; 4] = [
    "*** Add File: ",
    "*** Update File: ",
    "*** Delete File: ",
    "*** Move to: ",
];

/// The fields of a hook event that `anb hook` reads.
#[derive(Deserialize)]
struct HookInput {
    hook_event_name: String,
    session_id: Option<String>,
    cwd: Option<PathBuf>,
    source: Option<String>,
    prompt: Option<String>,
    tool_name: Option<String>,
    tool_input: Option<ToolInput>,
}

#[derive(Deserialize)]
struct ToolInput {
    /// The patch of `apply_patch`, or the command of `Bash`.
    command: Option<String>,
}

impl Harness for Codex {
    fn installation(
        &self,
        repository: &Repository,
        delivery: &Delivery,
    ) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![
            HOOKS.installation(repository, delivery)?,
            block::written(repository, AGENTS_MD, delivery)?,
        ])
    }

    fn removal(&self, repository: &Repository) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![
            HOOKS.removal(repository)?,
            block::removed(repository, AGENTS_MD)?,
        ])
    }

    fn stale_removal(&self, repository: &Repository) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![HOOKS.stale_removal(repository)?])
    }
}

impl Hooks for Codex {
    /// Codex's hooks page caps a hook text at roughly 2,500 tokens and
    /// replaces a longer one with a preview and a file path. Codex counts a
    /// text's tokens as its UTF-8 bytes divided by four, so the cut falls
    /// after 10,000 bytes: Codex 0.172.0 passed a text of 10,000 one-byte
    /// characters whole and replaced one of 10,001. No character takes more
    /// than four bytes, so 2,500 characters always fit.
    fn cap(&self) -> usize {
        2_500
    }

    fn event(&self, input: &[u8]) -> Option<Event> {
        let input: HookInput = serde_json::from_slice(input).ok()?;
        let moment = match input.hook_event_name.as_str() {
            "SessionStart" => Moment::SessionStart {
                fresh: matches!(
                    input.source.as_deref(),
                    Some("startup" | "clear" | "compact")
                ),
            },
            "UserPromptSubmit" => Moment::Prompt {
                prompt: input.prompt?,
            },
            "PreToolUse" => {
                let command = input.tool_input?.command?;
                match input.tool_name.as_deref()? {
                    "apply_patch" => Moment::Touch {
                        paths: patched(&command),
                    },
                    "Bash" => Moment::Command {
                        command,
                        shell: Shell::Posix,
                    },
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(Event {
            moment,
            session: input.session_id,
            directory: input.cwd,
            config_dir: None,
        })
    }

    /// `notice` goes into `systemMessage`, which the harness shows the
    /// person as a warning.
    fn reply(&self, moment: &Moment, text: &str, notice: Option<&str>) -> String {
        let event = match moment {
            Moment::SessionStart { .. } => "SessionStart",
            Moment::Touch { .. } | Moment::Command { .. } | Moment::Search { .. } => "PreToolUse",
            Moment::Prompt { .. } => "UserPromptSubmit",
        };
        let mut reply = json!({
            "hookSpecificOutput": { "hookEventName": event, "additionalContext": text }
        });
        if let Some(notice) = notice {
            reply["systemMessage"] = json!(notice);
        }
        format!("{reply}\n")
    }

    /// Codex's hooks page documents no way for a hook to set a variable
    /// for the commands of the session; Codex names the session to them
    /// itself, as [`Codex::thread`] reads.
    fn export_session(&self, _session: &str) {}
}

/// The files `patch` names, each once, in the order it names them.
/// Codex's parser accepts space around the marker that opens such a line.
fn patched(patch: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for line in patch.lines().map(str::trim) {
        let named = FILE_LINES
            .iter()
            .find_map(|marker| line.strip_prefix(marker))
            .map(PathBuf::from);
        if let Some(path) = named.filter(|path| !paths.contains(path)) {
            paths.push(path);
        }
    }
    paths
}
