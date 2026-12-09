//! Claude Code: hook entries in `.claude/settings.json`, events as its
//! hooks page documents them, and the reply in
//! `hookSpecificOutput.additionalContext`.

use super::agents_md::AGENTS_MD;
use super::hook_file::HookFile;
use super::{
    After, Change, Directories, Edit, Event, Harness, Hooks, LinkPlace, Moment, Part, Repository,
    RuleLinks, Shell, block, normalize,
};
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
    touch: "Read|Edit|Write|Grep|Bash|PowerShell",
};

/// The name of two links: in the project's `.claude/rules/`, the one to
/// the notebook's `rules/`; in the configuration directory's `rules/`, the
/// one to the global notebook's.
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
    transcript_path: Option<PathBuf>,
    source: Option<String>,
    prompt: Option<String>,
    tool_name: Option<String>,
    tool_input: Option<ToolInput>,
}

#[derive(Deserialize)]
struct ToolInput {
    /// The file of Read, Edit and Write.
    file_path: Option<PathBuf>,
    /// The command of Bash and PowerShell.
    command: Option<String>,
    /// The file or the directory Grep searches.
    path: Option<PathBuf>,
}

impl Harness for ClaudeCode {
    fn installation(
        &self,
        repository: &Repository,
        delivery: &Delivery,
    ) -> Result<Vec<Change>, Box<Message>> {
        let mut changes = vec![HOOKS.installation(repository, delivery)?];
        let instructions = instructions(repository);
        if let Some(importing) = instructions.importing {
            changes.push(Change {
                file: importing.into(),
                edit: Edit::Unchanged,
                present: false,
                part: Part::Imports(instructions.block),
                after: After::Same,
            });
        }
        changes.push(block::written(repository, instructions.block, delivery)?);
        Ok(changes)
    }

    fn removal(&self, repository: &Repository) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![
            HOOKS.removal(repository)?,
            block::removed(repository, instructions(repository).block)?,
        ])
    }

    fn stale_removal(&self, repository: &Repository) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![HOOKS.stale_removal(repository)?])
    }

    /// Claude Code loads the rule files under `.claude/rules/` of the
    /// project and of the home directory, and follows a link there to a
    /// directory.
    fn rule_links(&self, directories: &Directories) -> Option<RuleLinks> {
        let [shared, local] = project_links(directories);
        Some(RuleLinks {
            shared: is_link_to(&shared.0, &shared.1),
            local: is_link_to(&local.0, &local.1),
            global: home_link(directories).map(|(link, target)| is_link_to(&link, &target)),
        })
    }

    /// The links in the project point at the notebook by a path relative
    /// to themselves, so that they hold in every clone; the link in the home
    /// directory points at the global notebook by its full path.
    fn linking(
        &self,
        directories: &Directories,
        place: LinkPlace,
    ) -> Result<Vec<Change>, Box<Message>> {
        let repository = directories.repository;
        let mut changes = Vec::new();
        for (link, target) in links(directories, place) {
            let pointer = match place {
                LinkPlace::Project => relative(link.parent().unwrap_or(&link), &target),
                LinkPlace::Home => target.clone(),
            };
            let file = link
                .strip_prefix(repository)
                .map_or_else(|_| link.clone(), Path::to_path_buf);
            let present = is_link_to(&link, &target);
            if !present && fs::symlink_metadata(&link).is_ok() {
                return Err(Box::new(Message::NotManaged {
                    file: shown(&link, directories),
                    entry: format!(
                        "{} -> {}",
                        shown(&link, directories),
                        shown(&pointer, directories)
                    ),
                }));
            }
            changes.push(Change {
                file,
                edit: if present {
                    Edit::Unchanged
                } else {
                    Edit::Wrote
                },
                present,
                part: Part::Link { target },
                after: if present {
                    After::Same
                } else {
                    After::Link(pointer)
                },
            });
        }
        Ok(changes)
    }

    fn unlinking(&self, directories: &Directories, place: LinkPlace) -> Vec<Change> {
        let repository = directories.repository;
        links(directories, place)
            .into_iter()
            .filter(|(link, target)| is_link_to(link, target))
            .map(|(link, target)| Change {
                file: link
                    .strip_prefix(repository)
                    .map_or_else(|_| link.clone(), Path::to_path_buf),
                edit: Edit::Removed,
                present: true,
                part: Part::Link { target },
                after: After::Unlinked,
            })
            .collect()
    }
}

/// Each link at `place` with the directory it points at.
fn links(directories: &Directories, place: LinkPlace) -> Vec<(PathBuf, PathBuf)> {
    match place {
        LinkPlace::Project => project_links(directories).into(),
        LinkPlace::Home => home_link(directories).into_iter().collect(),
    }
}

fn project_links(directories: &Directories) -> [(PathBuf, PathBuf); 2] {
    let project = directories.repository.join(".claude/rules");
    [
        (
            project.join(SHARED_LINK),
            directories.notebook.join("rules"),
        ),
        (
            project.join(LOCAL_LINK),
            directories.notebook.join("local/rules"),
        ),
    ]
}

fn home_link(directories: &Directories) -> Option<(PathBuf, PathBuf)> {
    let (Some(home), Some(config_dir)) = (directories.home, directories.config_dir) else {
        return None;
    };
    Some((
        config_dir.join("rules").join(SHARED_LINK),
        home.join(NOTEBOOK_DIR).join("rules"),
    ))
}

/// `path` as messages name it: from the repository root inside it, from
/// `~` inside the home directory, else whole.
fn shown(path: &Path, directories: &Directories) -> String {
    match (path.strip_prefix(directories.repository), directories.home) {
        (Ok(inside), _) => super::shown(inside),
        (Err(_), Some(home)) => path.strip_prefix(home).map_or_else(
            |_| super::shown(path),
            |inside| format!("~/{}", super::shown(inside)),
        ),
        (Err(_), None) => super::shown(path),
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
            "PreToolUse" => {
                let tool = input.tool_input?;
                match input.tool_name.as_deref()? {
                    "Read" | "Edit" | "Write" => Moment::Touch {
                        paths: vec![tool.file_path?],
                    },
                    "Bash" => Moment::Command {
                        command: tool.command?,
                        shell: Shell::Posix,
                    },
                    "PowerShell" => Moment::Command {
                        command: tool.command?,
                        shell: Shell::PowerShell,
                    },
                    "Grep" => Moment::Search { path: tool.path? },
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(Event {
            moment,
            session: input.session_id,
            directory: input.cwd,
            config_dir: input.transcript_path.as_deref().and_then(config_dir_of),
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

/// The configuration directory of the session whose transcript is
/// `transcript`: Claude Code keeps it at
/// `<directory>/projects/<project>/<session>.jsonl`, and a hook input names
/// it even where the session's environment lost `CLAUDE_CONFIG_DIR`. A
/// leading `~/` is the home directory. `None` for a path of another shape.
fn config_dir_of(transcript: &Path) -> Option<PathBuf> {
    let transcript = match transcript.strip_prefix("~") {
        Ok(rest) => {
            PathBuf::from(std::env::var_os("HOME").filter(|home| !home.is_empty())?).join(rest)
        }
        Err(_) => transcript.to_path_buf(),
    };
    if !transcript.is_absolute() {
        return None;
    }
    let projects = transcript.parent()?.parent()?;
    if projects.file_name()? != "projects" {
        return None;
    }
    projects.parent().map(normalize)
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
fn instructions(repository: &Repository) -> Instructions {
    let found = CLAUDE_MD.into_iter().find(|file| repository.exists(file));
    match found {
        Some(file) if imports_agents_md(repository, file) => Instructions {
            block: AGENTS_MD,
            importing: Some(file),
        },
        Some(file) => Instructions {
            block: file,
            importing: None,
        },
        None if !matches!(repository.read(AGENTS_MD), Ok(None)) => Instructions {
            block: AGENTS_MD,
            importing: None,
        },
        None => Instructions {
            block: CLAUDE_MD[0],
            importing: None,
        },
    }
}

/// Whether the `CLAUDE.md` at `file` imports `AGENTS.md` with an `@`
/// path or is a link to it. Claude Code skips an import inside a code span or
/// a fenced code block, and reads a path relative to the importing file.
fn imports_agents_md(repository: &Repository, file: &str) -> bool {
    let path = repository.root().join(file);
    let agents_md = repository.root().join(AGENTS_MD);
    if repository.is_link(file) {
        return matches!(
            (path.canonicalize(), agents_md.canonicalize()),
            (Ok(linked), Ok(agents_md)) if linked == agents_md
        );
    }
    let Ok(Some(text)) = repository.read(file) else {
        return false;
    };
    let directory = path.parent().unwrap_or(&path);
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
            .any(|import| normalize(&directory.join(import)) == normalize(&agents_md))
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
