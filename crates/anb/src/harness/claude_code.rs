//! Claude Code: hook entries in `.claude/settings.json`, events as its
//! hooks page documents them, and the reply in
//! `hookSpecificOutput.additionalContext`.

use super::{Directories, Edit, Event, Harness, Moment, RuleLinks};
use crate::fs_storage::NOTEBOOK_DIR;
use anb_core::config::Delivery;
use anb_core::message::Message;
use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstNode, CstRootNode};
use serde::Deserialize;
use serde_json::Value;
use serde_json::json;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Component, Path, PathBuf};

pub struct ClaudeCode;

/// Where Claude Code reads a project's hooks, from the repository root.
const SETTINGS: &str = ".claude/settings.json";

/// The command of anb's hook entries in Claude Code.
const COMMAND: &str = "anb hook --agent claude-code";

/// What the command of every hook entry anb writes begins with; an entry
/// whose command begins so is anb's, whoever wrote it.
const OWN_COMMAND: &str = "anb hook";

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
    /// Edits the settings file as text, so that its other hooks, its keys
    /// and their order and its layout stay as they were.
    fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edit, Box<Message>> {
        let wanted = wanted(delivery);
        let path = repository.join(SETTINGS);
        let Some(text) = read_settings(&path)? else {
            if wanted.is_empty() {
                return Ok(Edit::Unchanged);
            }
            fs::create_dir_all(repository.join(".claude")).map_err(|error| unwritable(&error))?;
            fs::write(&path, created(&wanted)).map_err(|error| unwritable(&error))?;
            return Ok(Edit::Wrote);
        };
        let refused = |not_json: bool| {
            let file = SETTINGS.to_owned();
            let entry = entries(&wanted).to_string();
            Box::new(if not_json {
                Message::NotJson { file, entry }
            } else {
                Message::BadHooks { file, entry }
            })
        };
        let value: Value = serde_json::from_str(&text).map_err(|_| refused(true))?;
        let mut present = own_entries(&value).ok_or_else(|| refused(false))?;
        let mut expected: Vec<(String, Option<String>, String)> = wanted
            .iter()
            .map(|(event, matcher)| {
                (
                    (*event).to_owned(),
                    matcher.map(str::to_owned),
                    COMMAND.to_owned(),
                )
            })
            .collect();
        present.sort();
        expected.sort();
        if present == expected {
            return Ok(Edit::Unchanged);
        }
        let root =
            CstRootNode::parse(&text, &ParseOptions::default()).map_err(|_| refused(true))?;
        remove_own(&root);
        let hooks = root
            .object_value_or_set()
            .object_value_or_create("hooks")
            .ok_or_else(|| refused(false))?;
        for (event, matcher) in &wanted {
            let groups = hooks
                .array_value_or_create(event)
                .ok_or_else(|| refused(false))?;
            groups.append(group(*matcher));
        }
        fs::write(&path, root.to_string()).map_err(|error| unwritable(&error))?;
        Ok(Edit::Wrote)
    }

    fn remove(&self, repository: &Path) -> Result<Edit, Box<Message>> {
        let path = repository.join(SETTINGS);
        let Some(text) = read_settings(&path)? else {
            return Ok(Edit::Unchanged);
        };
        let Ok(root) = CstRootNode::parse(&text, &ParseOptions::default()) else {
            return Ok(Edit::Unchanged);
        };
        if !remove_own(&root) {
            return Ok(Edit::Unchanged);
        }
        let emptied = root
            .object_value()
            .is_some_and(|settings| settings.properties().is_empty());
        let text = if emptied {
            "{}\n".to_owned()
        } else {
            root.to_string()
        };
        fs::write(&path, text).map_err(|error| unwritable(&error))?;
        Ok(Edit::Removed)
    }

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
                    path: input.tool_input?.file_path?,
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

/// The text of the settings file at `path`; `None` when there is none.
fn read_settings(path: &Path) -> Result<Option<String>, Box<Message>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Box::new(Message::Unreadable {
            path: SETTINGS.to_owned(),
            detail: error.to_string(),
        })),
    }
}

fn unwritable(error: &std::io::Error) -> Box<Message> {
    Box::new(Message::Unwritable {
        path: SETTINGS.to_owned(),
        detail: error.to_string(),
    })
}

/// The hook events of anb's entries, each with its matcher, for the
/// moments `delivery` switches on.
fn wanted(delivery: &Delivery) -> Vec<(&'static str, Option<&'static str>)> {
    let on = [
        delivery.session_start,
        delivery.prompt,
        delivery.first_touch,
    ];
    EVENTS
        .into_iter()
        .zip(on)
        .filter_map(|(event, on)| on.then_some(event))
        .collect()
}

/// The hook events anb's entries run on, each with its matcher, in the
/// order a settings file anb creates lists them.
const EVENTS: [(&str, Option<&str>); 3] = [
    ("SessionStart", None),
    ("UserPromptSubmit", None),
    ("PreToolUse", Some("Read|Edit|Write")),
];

/// The settings file anb creates where there is none, holding the entries
/// of `wanted`.
fn created(wanted: &[(&str, Option<&str>)]) -> String {
    let text = serde_json::to_string_pretty(&entries(wanted)).unwrap_or_default();
    format!("{text}\n")
}

/// The `hooks` setting that holds exactly the entries of `wanted`.
fn entries(wanted: &[(&str, Option<&str>)]) -> Value {
    let mut hooks = serde_json::Map::new();
    for (event, matcher) in wanted {
        let handlers = json!([{ "type": "command", "command": COMMAND }]);
        let group = match matcher {
            Some(matcher) => json!({ "matcher": matcher, "hooks": handlers }),
            None => json!({ "hooks": handlers }),
        };
        hooks.insert((*event).to_owned(), json!([group]));
    }
    json!({ "hooks": hooks })
}

/// One matcher group that runs anb's command.
fn group(matcher: Option<&str>) -> CstInputValue {
    let handlers = CstInputValue::Array(vec![CstInputValue::Object(vec![
        (
            "type".to_owned(),
            CstInputValue::String("command".to_owned()),
        ),
        (
            "command".to_owned(),
            CstInputValue::String(COMMAND.to_owned()),
        ),
    ])]);
    let mut group = Vec::new();
    if let Some(matcher) = matcher {
        group.push((
            "matcher".to_owned(),
            CstInputValue::String(matcher.to_owned()),
        ));
    }
    group.push(("hooks".to_owned(), handlers));
    CstInputValue::Object(group)
}

/// anb's entries in `settings`: the event, the matcher and the command of
/// each; `None` when its hooks are not lists of matcher groups.
fn own_entries(settings: &Value) -> Option<Vec<(String, Option<String>, String)>> {
    let mut found = Vec::new();
    let Some(hooks) = settings.as_object()?.get("hooks") else {
        return Some(found);
    };
    for (event, groups) in hooks.as_object()? {
        for group in groups.as_array()? {
            let group = group.as_object()?;
            let matcher = group
                .get("matcher")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let Some(handlers) = group.get("hooks") else {
                continue;
            };
            for handler in handlers.as_array()? {
                let command = handler.as_object()?.get("command").and_then(Value::as_str);
                if let Some(command) = command.filter(|command| command.starts_with(OWN_COMMAND)) {
                    found.push((event.clone(), matcher.clone(), command.to_owned()));
                }
            }
        }
    }
    Some(found)
}

/// Removes anb's entries from the settings in `root`, and each group, event
/// and `hooks` setting their removal leaves empty. Whether there were any.
fn remove_own(root: &CstRootNode) -> bool {
    let Some(setting) = root
        .object_value()
        .and_then(|settings| settings.get("hooks"))
    else {
        return false;
    };
    let Some(hooks) = setting.object_value() else {
        return false;
    };
    let mut removed = false;
    for event in hooks.properties() {
        let Some(groups) = event.array_value() else {
            continue;
        };
        let mut emptied = false;
        for group in groups.elements() {
            let Some(handlers) = group
                .as_object()
                .and_then(|group| group.array_value("hooks"))
            else {
                continue;
            };
            let own: Vec<CstNode> = handlers.elements().into_iter().filter(is_own).collect();
            if own.is_empty() {
                continue;
            }
            removed = true;
            own.into_iter().for_each(CstNode::remove);
            if handlers.elements().is_empty() {
                group.remove();
                emptied = true;
            }
        }
        if emptied && groups.elements().is_empty() {
            event.remove();
        }
    }
    if removed && hooks.properties().is_empty() {
        setting.remove();
    }
    removed
}

fn is_own(handler: &CstNode) -> bool {
    handler
        .as_object()
        .and_then(|handler| handler.get("command"))
        .and_then(|command| command.value())
        .and_then(|command| command.as_string_lit())
        .and_then(|command| command.decoded_value().ok())
        .is_some_and(|command| command.starts_with(OWN_COMMAND))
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
