//! Claude Code: hook entries in `.claude/settings.json`, events as its
//! hooks page documents them, and the reply in
//! `hookSpecificOutput.additionalContext`.

use super::agents_md::AGENTS_MD;
use super::hook_file::HookFile;
use super::{Directories, Edit, Edits, Event, Harness, Hooks, Moment, RuleLinks, block};
use crate::fs_storage::NOTEBOOK_DIR;
use anb_core::config::Delivery;
use anb_core::message::Message;
use serde::Deserialize;
use serde_json::json;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

pub struct ClaudeCode;

/// Where Claude Code reads a project's hooks, from the repository root.
const SETTINGS: &str = ".claude/settings.json";

/// Where Claude Code reads a project's instructions, from the repository
/// root, in the order this adapter looks for them.
const CLAUDE_MD: [&str; 2] = ["CLAUDE.md", ".claude/CLAUDE.md"];

const HOOKS: HookFile = HookFile {
    file: SETTINGS,
    command: "anb hook --agent claude-code",
    touch: "Read|Edit|Write",
};

/// The name of two links: in the project's `.claude/rules/`, the one to
/// the notebook's `rules/`; in the home directory's, the one to the
/// global notebook's.
const SHARED_LINK: &str = "agent-notebook";
/// The link to the notebook's `local/rules/`, in the project's
/// `.claude/rules/`.
const LOCAL_LINK: &str = "agent-notebook-local";

/// The name `anb` knows Claude Code by, in `--agent` and in `ANB_AGENT`.
const AGENT: &str = "claude-code";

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
    file_path: Option<PathBuf>,
}

impl Harness for ClaudeCode {
    fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edits, Box<Message>> {
        let mut edits = vec![(SETTINGS.into(), HOOKS.install(repository, delivery)?)];
        let instructions = instructions(repository);
        if let Some(importing) = instructions.importing {
            edits.push((importing.into(), Edit::Unchanged));
        }
        let file = instructions.block;
        edits.push((file.into(), block::write(repository, file, delivery)?));
        Ok(edits)
    }

    fn remove(&self, repository: &Path) -> Result<Edits, Box<Message>> {
        let mut edits = vec![(SETTINGS.into(), HOOKS.remove(repository)?)];
        let file = instructions(repository).block;
        edits.push((file.into(), block::remove(repository, file)?));
        Ok(edits)
    }

    /// Claude Code loads the rule files under `.claude/rules/` of the
    /// project and of the home directory, and follows a link there to a
    /// directory.
    fn rule_links(&self, directories: &Directories) -> Option<RuleLinks> {
        let project = directories.repository.join(".claude/rules");
        let notebook = directories.notebook;
        Some(RuleLinks {
            shared: is_link_to(&project.join(SHARED_LINK), &notebook.join("rules")),
            local: is_link_to(&project.join(LOCAL_LINK), &notebook.join("local/rules")),
            global: directories.home.is_some_and(|home| {
                is_link_to(
                    &home.join(".claude/rules").join(SHARED_LINK),
                    &home.join(NOTEBOOK_DIR).join("rules"),
                )
            }),
        })
    }

    /// The links in the project point at the notebook by a path relative
    /// to themselves, so that they hold in every clone; the link in the home
    /// directory points at the global notebook by its full path.
    fn link_rules(&self, directories: &Directories) -> Result<Vec<PathBuf>, Box<Message>> {
        let repository = directories.repository;
        let project = repository.join(".claude/rules");
        let mut wanted = vec![
            (
                project.join(SHARED_LINK),
                directories.notebook.join("rules"),
            ),
            (
                project.join(LOCAL_LINK),
                directories.notebook.join("local/rules"),
            ),
        ];
        if let Some(home) = directories.home {
            wanted.push((
                home.join(".claude/rules").join(SHARED_LINK),
                home.join(NOTEBOOK_DIR).join("rules"),
            ));
        }
        let shown = |path: &Path| match (path.strip_prefix(repository), directories.home) {
            (Ok(inside), _) => inside.display().to_string(),
            (Err(_), Some(home)) => path.strip_prefix(home).map_or_else(
                |_| path.display().to_string(),
                |inside| format!("~/{}", inside.display()),
            ),
            (Err(_), None) => path.display().to_string(),
        };
        let pointers: Vec<(PathBuf, PathBuf)> = wanted
            .into_iter()
            .filter(|(link, target)| !is_link_to(link, target))
            .map(|(link, target)| {
                let pointer = match (
                    link.strip_prefix(repository),
                    target.strip_prefix(repository),
                ) {
                    (Ok(_), Ok(_)) => relative(link.parent().unwrap_or(&link), &target),
                    _ => target,
                };
                (link, pointer)
            })
            .collect();
        for (link, pointer) in &pointers {
            if fs::symlink_metadata(link).is_ok() {
                return Err(Box::new(Message::NotManaged {
                    file: shown(link),
                    entry: format!("{} -> {}", shown(link), shown(pointer)),
                }));
            }
        }
        let mut written = Vec::new();
        for (link, pointer) in pointers {
            let unwritable = |error: std::io::Error| {
                Box::new(Message::Unwritable {
                    path: shown(&link),
                    detail: error.to_string(),
                })
            };
            fs::create_dir_all(link.parent().unwrap_or(&link)).map_err(unwritable)?;
            symlink_directory(&pointer, &link).map_err(unwritable)?;
            written.push(link);
        }
        Ok(written)
    }
}

impl Hooks for ClaudeCode {
    /// Claude Code replaces a longer hook text with a file path and a
    /// preview of its first 2,000 characters, and does not ask the model to
    /// read the file.
    fn cap(&self) -> usize {
        10_000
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
            "PreToolUse"
                if matches!(input.tool_name.as_deref(), Some("Read" | "Edit" | "Write")) =>
            {
                Moment::Touch {
                    paths: vec![input.tool_input?.file_path?],
                }
            }
            _ => return None,
        };
        Some(Event {
            moment,
            session: input.session_id,
            directory: input.cwd,
        })
    }

    fn reply(&self, moment: &Moment, text: &str) -> String {
        let event = match moment {
            Moment::SessionStart { .. } => "SessionStart",
            Moment::Touch { .. } => "PreToolUse",
            Moment::Prompt { .. } => "UserPromptSubmit",
        };
        let reply = json!({
            "hookSpecificOutput": { "hookEventName": event, "additionalContext": text }
        });
        format!("{reply}\n")
    }

    /// Appends the exports to the file `CLAUDE_ENV_FILE` names, which
    /// Claude Code gives a session-start hook and runs before each shell
    /// command of the session. An export the file already ends with is not
    /// written again.
    fn export_session(&self, session: &str) {
        let Some(path) = std::env::var_os("CLAUDE_ENV_FILE") else {
            return;
        };
        let Ok(session) = shlex::try_quote(session) else {
            return;
        };
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let mut text = String::new();
        for export in [
            format!("export ANB_SESSION={session}"),
            format!("export ANB_AGENT={AGENT}"),
        ] {
            let variable = &export[..=export.find('=').unwrap_or_default()];
            let last = existing
                .lines()
                .rev()
                .find(|line| line.starts_with(variable));
            if last != Some(export.as_str()) {
                text.push_str(&export);
                text.push('\n');
            }
        }
        if text.is_empty() {
            return;
        }
        if !existing.is_empty() && !existing.ends_with('\n') {
            text.insert(0, '\n');
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = file.write_all(text.as_bytes());
        }
    }
}

/// The files of a project's instructions that the block concerns.
struct Instructions {
    /// The file the block goes into.
    block: &'static str,
    /// A `CLAUDE.md` that hands `AGENTS.md` to Claude Code, by an import
    /// or by being a link to it, and stays as it is.
    importing: Option<&'static str>,
}

/// Where the block goes: the project's `CLAUDE.md`, or `AGENTS.md` where
/// Claude Code reads that instead. Claude Code reads `AGENTS.md` itself
/// only when no `CLAUDE.md` exists, so a `CLAUDE.md` written beside it
/// would hide the team's `AGENTS.md` from Claude Code.
fn instructions(repository: &Path) -> Instructions {
    let agents_md = repository.join(AGENTS_MD);
    let found = CLAUDE_MD
        .into_iter()
        .find(|file| fs::symlink_metadata(repository.join(file)).is_ok());
    match found {
        Some(file) if imports_agents_md(&repository.join(file), &agents_md) => Instructions {
            block: AGENTS_MD,
            importing: Some(file),
        },
        Some(file) => Instructions {
            block: file,
            importing: None,
        },
        None if agents_md.exists() => Instructions {
            block: AGENTS_MD,
            importing: None,
        },
        None => Instructions {
            block: CLAUDE_MD[0],
            importing: None,
        },
    }
}

/// Whether the `CLAUDE.md` at `path` imports `agents_md` with an `@`
/// path or is a link to it. Claude Code skips an import inside a code span or
/// a fenced code block, and reads a path relative to the importing file.
fn imports_agents_md(path: &Path, agents_md: &Path) -> bool {
    if fs::read_link(path).is_ok() {
        return matches!(
            (path.canonicalize(), agents_md.canonicalize()),
            (Ok(linked), Ok(agents_md)) if linked == agents_md
        );
    }
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let directory = path.parent().unwrap_or(path);
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let outside_spans = line.split('`').step_by(2);
        let imports = outside_spans.flat_map(|prose| {
            prose
                .split_whitespace()
                .filter_map(|word| word.strip_prefix('@'))
        });
        if imports
            .into_iter()
            .any(|import| normalize(&directory.join(import)) == normalize(agents_md))
        {
            return true;
        }
    }
    false
}

/// Whether `link` is a link to the directory `target`. A link whose
/// target does not exist yet still counts, so that a directory created
/// later is loaded through it.
fn is_link_to(link: &Path, target: &Path) -> bool {
    let Ok(pointed) = std::fs::read_link(link) else {
        return false;
    };
    let pointed = link.parent().unwrap_or(link).join(pointed);
    if normalize(&pointed) == normalize(target) {
        return true;
    }
    matches!(
        (pointed.canonicalize(), target.canonicalize()),
        (Ok(pointed), Ok(target)) if pointed == target
    )
}

/// `path` with `.` and `..` resolved by its names alone.
fn normalize(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normal.pop();
            }
            other => normal.push(other),
        }
    }
    normal
}

/// The path that leads from the directory `from` to `to`, both under one
/// root.
fn relative(from: &Path, to: &Path) -> PathBuf {
    let (from, to) = (normalize(from), normalize(to));
    let from: Vec<Component> = from.components().collect();
    let to: Vec<Component> = to.components().collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut path = PathBuf::new();
    for _ in shared..from.len() {
        path.push("..");
    }
    for component in &to[shared..] {
        path.push(component);
    }
    path
}

#[cfg(unix)]
fn symlink_directory(pointer: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(pointer, link)
}

#[cfg(windows)]
fn symlink_directory(pointer: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(pointer, link)
}
