//! A JSON file of hook entries in the shape Claude Code and Codex share:
//! `hooks`, then an event name, then a list of matcher groups, each with
//! its `hooks` handlers.

use super::Edit;
use anb_core::config::Delivery;
use anb_core::message::Message;
use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstNode, CstRootNode};
use serde_json::Value;
use serde_json::json;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// What the command of every hook entry anb writes begins with; an entry
/// whose command begins so is anb's, whoever wrote it.
const OWN_COMMAND: &str = "anb hook";

/// One harness's file of hook entries.
pub(super) struct HookFile {
    /// From the repository root.
    pub file: &'static str,
    /// The command of anb's entries.
    pub command: &'static str,
    /// The matcher of anb's `PreToolUse` entry: the tools whose input names
    /// the files they read or change.
    pub touch: &'static str,
}

impl HookFile {
    /// Edits the file as text, so that its other hooks, its keys and their
    /// order and its layout stay as they were.
    pub fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edit, Box<Message>> {
        let wanted = self.wanted(delivery);
        let path = repository.join(self.file);
        let Some(text) = self.read(&path)? else {
            if wanted.is_empty() {
                return Ok(Edit::Unchanged);
            }
            if let Some(directory) = path.parent() {
                fs::create_dir_all(directory).map_err(|error| self.unwritable(&error))?;
            }
            fs::write(&path, self.created(&wanted)).map_err(|error| self.unwritable(&error))?;
            return Ok(Edit::Wrote);
        };
        let refused = |not_json: bool| {
            let file = self.file.to_owned();
            let entry = self.entries(&wanted).to_string();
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
                    self.command.to_owned(),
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
            groups.append(self.group(*matcher));
        }
        fs::write(&path, root.to_string()).map_err(|error| self.unwritable(&error))?;
        Ok(Edit::Wrote)
    }

    pub fn remove(&self, repository: &Path) -> Result<Edit, Box<Message>> {
        let path = repository.join(self.file);
        let Some(text) = self.read(&path)? else {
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
        fs::write(&path, text).map_err(|error| self.unwritable(&error))?;
        Ok(Edit::Removed)
    }

    /// The text of the file at `path`; `None` when there is none.
    fn read(&self, path: &Path) -> Result<Option<String>, Box<Message>> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Box::new(Message::Unreadable {
                path: self.file.to_owned(),
                detail: error.to_string(),
            })),
        }
    }

    fn unwritable(&self, error: &std::io::Error) -> Box<Message> {
        Box::new(Message::Unwritable {
            path: self.file.to_owned(),
            detail: error.to_string(),
        })
    }

    /// The hook events of anb's entries, each with its matcher, for the
    /// moments `delivery` switches on, in the order a file anb creates
    /// lists them.
    fn wanted(&self, delivery: &Delivery) -> Vec<(&'static str, Option<&'static str>)> {
        [
            (delivery.session_start, ("SessionStart", None)),
            (delivery.prompt, ("UserPromptSubmit", None)),
            (delivery.first_touch, ("PreToolUse", Some(self.touch))),
        ]
        .into_iter()
        .filter_map(|(on, event)| on.then_some(event))
        .collect()
    }

    /// The file anb creates where there is none, holding the entries of
    /// `wanted`.
    fn created(&self, wanted: &[(&str, Option<&str>)]) -> String {
        let text = serde_json::to_string_pretty(&self.entries(wanted)).unwrap_or_default();
        format!("{text}\n")
    }

    /// The `hooks` setting that holds exactly the entries of `wanted`.
    fn entries(&self, wanted: &[(&str, Option<&str>)]) -> Value {
        let mut hooks = serde_json::Map::new();
        for (event, matcher) in wanted {
            let handlers = json!([{ "type": "command", "command": self.command }]);
            let group = match matcher {
                Some(matcher) => json!({ "matcher": matcher, "hooks": handlers }),
                None => json!({ "hooks": handlers }),
            };
            hooks.insert((*event).to_owned(), json!([group]));
        }
        json!({ "hooks": hooks })
    }

    /// One matcher group that runs anb's command.
    fn group(&self, matcher: Option<&str>) -> CstInputValue {
        let handlers = CstInputValue::Array(vec![CstInputValue::Object(vec![
            (
                "type".to_owned(),
                CstInputValue::String("command".to_owned()),
            ),
            (
                "command".to_owned(),
                CstInputValue::String(self.command.to_owned()),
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
