//! Pi: an extension anb writes and owns, `.pi/extensions/agent-notebook.ts`,
//! that passes Pi's events to `anb hook --agent pi` and hands the text it
//! prints back to Pi, and the instruction block in `AGENTS.md`.

use super::agents_md::AGENTS_MD;
use super::{Edit, Edits, Event, Harness, Hooks, Moment, block};
use anb_core::config::Delivery;
use anb_core::message::Message;
use serde::Deserialize;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
    path: Option<PathBuf>,
}

impl Harness for Pi {
    fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edits, Box<Message>> {
        Ok(vec![
            (EXTENSION.into(), install_extension(repository, delivery)?),
            (
                AGENTS_MD.into(),
                block::write(repository, AGENTS_MD, delivery)?,
            ),
        ])
    }

    fn remove(&self, repository: &Path) -> Result<Edits, Box<Message>> {
        Ok(vec![
            (EXTENSION.into(), remove_extension(repository)?),
            (AGENTS_MD.into(), block::remove(repository, AGENTS_MD)?),
        ])
    }
}

/// The extension passes every event on, and `anb hook` honours the
/// moments `delivery` switches off, so one text serves every setting but
/// the one that switches all of them off.
fn install_extension(repository: &Path, delivery: &Delivery) -> Result<Edit, Box<Message>> {
    if !(delivery.session_start || delivery.first_touch || delivery.prompt) {
        return remove_extension(repository);
    }
    let path = repository.join(EXTENSION);
    match read_extension(&path)? {
        Some(text) if text == TEXT => return Ok(Edit::Unchanged),
        Some(text) if !text.starts_with(MARK) => {
            return Err(Box::new(Message::NotManaged {
                file: EXTENSION.to_owned(),
                entry: TEXT.to_owned(),
            }));
        }
        _ => {}
    }
    fs::create_dir_all(path.parent().unwrap_or(&path)).map_err(|error| unwritable(&error))?;
    fs::write(&path, TEXT).map_err(|error| unwritable(&error))?;
    Ok(Edit::Wrote)
}

fn remove_extension(repository: &Path) -> Result<Edit, Box<Message>> {
    let path = repository.join(EXTENSION);
    match read_extension(&path)? {
        Some(text) if text.starts_with(MARK) => {
            fs::remove_file(&path).map_err(|error| unwritable(&error))?;
            Ok(Edit::Removed)
        }
        _ => Ok(Edit::Unchanged),
    }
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
            "tool" if matches!(input.tool.as_deref(), Some("read" | "edit" | "write")) => {
                Moment::Touch {
                    paths: vec![input.input?.path?],
                }
            }
            _ => return None,
        };
        Some(Event {
            moment,
            session: input.session,
            directory: input.cwd,
        })
    }

    /// The text alone: the extension hands it to Pi in Pi's own return
    /// values.
    fn reply(&self, _moment: &Moment, text: &str) -> String {
        text.to_owned()
    }

    /// The extension does it: at each session start it sets `ANB_SESSION`
    /// and `ANB_AGENT` in Pi's environment, which Pi passes on to the shell
    /// commands of the session.
    fn export_session(&self, _session: &str) {}
}

/// The text of the extension at `path`; `None` when there is none.
fn read_extension(path: &Path) -> Result<Option<String>, Box<Message>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Box::new(Message::Unreadable {
            path: EXTENSION.to_owned(),
            detail: error.to_string(),
        })),
    }
}

fn unwritable(error: &std::io::Error) -> Box<Message> {
    Box::new(Message::Unwritable {
        path: EXTENSION.to_owned(),
        detail: error.to_string(),
    })
}
