//! Pi: an extension anb writes and owns, `.pi/extensions/agent-notebook.ts`,
//! that passes Pi's events to `anb hook --agent pi` and hands the text it
//! prints back to Pi, and the instruction block in `AGENTS.md`.

use super::agents_md::AGENTS_MD;
use super::{After, Change, Edit, Event, Harness, Hooks, Moment, Part, Repository, Shell, block};
use anb_core::config::Delivery;
use anb_core::message::Message;
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

pub struct Pi;

/// Where Pi loads a project's extensions from, from the repository root.
const EXTENSION: &str = ".pi/extensions/agent-notebook.ts";

/// The extension anb writes. Its first line is the mark by which anb knows
/// the file as its own.
const TEXT: &str = include_str!("pi/agent-notebook.ts");

const MARK: &str = "// managed-by: anb\n";

/// An event as the extension sends it.
#[derive(Deserialize)]
struct ExtensionEvent {
    event: String,
    session: Option<String>,
    cwd: Option<PathBuf>,
    source: Option<String>,
    prompt: Option<String>,
    tool: Option<String>,
    input: Option<ToolInput>,
}

#[derive(Deserialize)]
struct ToolInput {
    /// The file of `read`, `edit` and `write`, or the file or the
    /// directory `grep` searches.
    path: Option<PathBuf>,
    /// The command of `bash` and `powershell`.
    command: Option<String>,
}

impl Harness for Pi {
    fn installation(
        &self,
        repository: &Repository,
        delivery: &Delivery,
    ) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![
            extension_installation(repository, delivery)?,
            block::written(repository, AGENTS_MD, delivery)?,
        ])
    }

    fn removal(&self, repository: &Repository) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![
            extension_removal(repository)?,
            block::removed(repository, AGENTS_MD)?,
        ])
    }
}

/// The extension passes every event on, and `anb hook` honours the
/// moments `delivery` switches off, so one text serves every setting but
/// the one that switches all of them off.
fn extension_installation(
    repository: &Repository,
    delivery: &Delivery,
) -> Result<Change, Box<Message>> {
    if !(delivery.session_start || delivery.first_touch || delivery.prompt) {
        return extension_removal(repository);
    }
    let change = |edit, present, after| Change {
        file: EXTENSION.into(),
        edit,
        present,
        part: Part::File,
        after,
    };
    match repository.read(EXTENSION)? {
        Some(text) if text == TEXT => Ok(change(Edit::Unchanged, true, After::Same)),
        Some(text) if !text.starts_with(MARK) => Err(Box::new(Message::NotManaged {
            file: EXTENSION.to_owned(),
            entry: TEXT.to_owned(),
        })),
        existing => Ok(change(
            Edit::Wrote,
            existing.is_some(),
            After::Text(TEXT.to_owned()),
        )),
    }
}

fn extension_removal(repository: &Repository) -> Result<Change, Box<Message>> {
    let ours = repository
        .read(EXTENSION)?
        .is_some_and(|text| text.starts_with(MARK));
    Ok(Change {
        file: EXTENSION.into(),
        edit: if ours { Edit::Removed } else { Edit::Unchanged },
        present: ours,
        part: Part::File,
        after: if ours { After::Deleted } else { After::Same },
    })
}

impl Hooks for Pi {
    /// Pi's extension page names no limit on the text an extension adds to
    /// a message or to a tool's result.
    fn cap(&self) -> usize {
        usize::MAX
    }

    fn event(&self, input: &[u8]) -> Option<Event> {
        let input: ExtensionEvent = serde_json::from_slice(input).ok()?;
        let moment = match input.event.as_str() {
            // A reload and a resume keep the conversation, and a fork keeps it
            // up to the entry it forks at.
            "session_start" => Moment::SessionStart {
                fresh: matches!(input.source.as_deref(), Some("startup" | "new" | "compact")),
            },
            "prompt" => Moment::Prompt {
                prompt: input.prompt?,
            },
            "tool" => {
                let tool = input.input?;
                match input.tool.as_deref()? {
                    "read" | "edit" | "write" => Moment::Touch {
                        paths: vec![tool.path?],
                    },
                    "bash" => Moment::Command {
                        command: tool.command?,
                        shell: Shell::Posix,
                    },
                    "powershell" => Moment::Command {
                        command: tool.command?,
                        shell: Shell::PowerShell,
                    },
                    "grep" => Moment::Search { path: tool.path? },
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(Event {
            moment,
            session: input.session,
            directory: input.cwd,
            config_dir: None,
        })
    }

    /// One JSON object: the extension hands `text` to Pi in Pi's own return
    /// values, and `notice` to the person as a notification.
    fn reply(&self, _moment: &Moment, text: &str, notice: Option<&str>) -> String {
        let mut reply = json!({ "text": text });
        if let Some(notice) = notice {
            reply["notice"] = json!(notice);
        }
        format!("{reply}\n")
    }

    /// The extension does it: at each session start it sets `ANB_SESSION`
    /// and `ANB_AGENT` in Pi's environment, which Pi passes on to the shell
    /// commands of the session.
    fn export_session(&self, _session: &str) {}
}
