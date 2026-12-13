//! A JSON file of hook entries in the shape Claude Code and Codex share:
//! `hooks`, then an event name, then a list of matcher groups, each with
//! its `hooks` handlers.

use super::command::{self, Shell};
use super::{After, Change, EarlierEntry, Edit, Part, Repository};
use anb_core::config::Delivery;
use anb_core::message::Message;
use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstNode, CstRootNode};
use serde_json::Value;
use serde_json::json;

/// Whether `words`, an anb command line from its subcommand on, is the hook
/// command of an earlier release: `hook` without `--agent`, as 0.10's
/// setup wrote it, or `status --hook`, as the releases before 0.10 wrote
/// it. This release has neither command.
pub(crate) fn is_earlier_command<S: AsRef<str>>(words: &[S]) -> bool {
    let has = |wanted: fn(&str) -> bool| words.iter().any(|word| wanted(word.as_ref()));
    match words.first().map(AsRef::as_ref) {
        Some("hook") => !has(|word| word == "--agent" || word.starts_with("--agent=")),
        Some("status") => has(|word| word == "--hook"),
        _ => false,
    }
}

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
    /// Installing anb's entries. The file is edited as text, so that its
    /// other hooks, its keys and their order and its layout stay as they
    /// were.
    pub fn installation(
        &self,
        repository: &Repository,
        delivery: &Delivery,
    ) -> Result<Change, Box<Message>> {
        let wanted = self.wanted(delivery);
        let change = |edit, present, after, replaced| Change {
            file: self.file.into(),
            edit,
            present,
            part: Part::HookEntries {
                events: wanted
                    .iter()
                    .map(|(event, _)| (*event).to_owned())
                    .collect(),
                replaced,
            },
            after,
        };
        let Some(text) = repository.read(self.file)? else {
            if wanted.is_empty() {
                return Ok(change(Edit::Unchanged, false, After::Same, Vec::new()));
            }
            return Ok(change(
                Edit::Wrote,
                false,
                After::Text(self.created(&wanted)),
                Vec::new(),
            ));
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
        let present = own_entries(&value).ok_or_else(|| refused(false))?;
        let replaced = earlier_entries(&present);
        let installed = !present.is_empty();
        let root =
            CstRootNode::parse(&text, &ParseOptions::default()).map_err(|_| refused(true))?;
        let mut unserved = wanted.clone();
        let removed = remove_own(&root, |event, matcher, command| {
            let served = unserved
                .iter()
                .position(|wanted| *wanted == (event, matcher) && self.is_run_by(command));
            match served {
                Some(served) => {
                    unserved.remove(served);
                    false
                }
                None => is_anb(command),
            }
        });
        if removed.is_empty() && unserved.is_empty() {
            return Ok(change(Edit::Unchanged, installed, After::Same, Vec::new()));
        }
        let hooks = root
            .object_value_or_set()
            .object_value_or_create("hooks")
            .ok_or_else(|| refused(false))?;
        for (event, matcher) in &unserved {
            let groups = hooks
                .array_value_or_create(event)
                .ok_or_else(|| refused(false))?;
            groups.append(self.group(*matcher));
        }
        Ok(change(
            Edit::Wrote,
            installed,
            After::Text(root.to_string()),
            replaced,
        ))
    }

    /// Whether `command` runs the hook command of this file's entries,
    /// alone or inside a longer shell line.
    fn is_run_by(&self, command: &str) -> bool {
        let own: Vec<&str> = self.command.split_whitespace().skip(1).collect();
        hook_call(command).is_some_and(|call| call.iter().take(own.len()).eq(own.iter()))
    }

    /// Taking anb's entries out, and each group, event and `hooks` setting
    /// their removal leaves empty; the file too when nothing else is left in
    /// it, since everything in it was anb's.
    pub fn removal(&self, repository: &Repository) -> Result<Change, Box<Message>> {
        self.removal_of(repository, is_anb)
    }

    /// Taking out anb's entries whose command this release does not have,
    /// as [`HookFile::removal`] takes out all of anb's.
    pub fn stale_removal(&self, repository: &Repository) -> Result<Change, Box<Message>> {
        self.removal_of(repository, is_stale)
    }

    fn removal_of(
        &self,
        repository: &Repository,
        removed: fn(&str) -> bool,
    ) -> Result<Change, Box<Message>> {
        let unchanged = Change {
            file: self.file.into(),
            edit: Edit::Unchanged,
            present: false,
            part: Part::HookEntries {
                events: Vec::new(),
                replaced: Vec::new(),
            },
            after: After::Same,
        };
        let Some(text) = repository.read(self.file)? else {
            return Ok(unchanged);
        };
        let Ok(root) = CstRootNode::parse(&text, &ParseOptions::default()) else {
            return Ok(unchanged);
        };
        let events = remove_own(&root, |_, _, command| removed(command));
        if events.is_empty() {
            return Ok(unchanged);
        }
        let emptied = root
            .object_value()
            .is_some_and(|settings| settings.properties().is_empty());
        Ok(Change {
            edit: Edit::Removed,
            present: true,
            part: Part::HookEntries {
                events,
                replaced: Vec::new(),
            },
            after: if emptied {
                After::Deleted
            } else {
                After::Text(root.to_string())
            },
            ..unchanged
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
                if let Some(command) = command.filter(|command| is_anb(command)) {
                    found.push((event.clone(), matcher.clone(), command.to_owned()));
                }
            }
        }
    }
    Some(found)
}

/// The entries of an earlier release among `entries`, each command once
/// with its events, in the order the file lists them.
fn earlier_entries(entries: &[(String, Option<String>, String)]) -> Vec<EarlierEntry> {
    let mut earlier: Vec<EarlierEntry> = Vec::new();
    for (event, _, command) in entries.iter().filter(|(_, _, command)| is_stale(command)) {
        match earlier.iter_mut().find(|entry| entry.command == *command) {
            Some(entry) => entry.events.push(event.clone()),
            None => earlier.push(EarlierEntry {
                command: command.clone(),
                events: vec![event.clone()],
            }),
        }
    }
    earlier
}

/// Removes the entries `chosen` from the settings in `root`, and each
/// group, event and `hooks` setting their removal leaves empty. `chosen`
/// is asked about each entry once, in the order of the file, with its
/// event, its matcher and its command. The event of each entry it removed.
fn remove_own(
    root: &CstRootNode,
    mut chosen: impl FnMut(&str, Option<&str>, &str) -> bool,
) -> Vec<String> {
    let mut removed = Vec::new();
    let Some(setting) = root
        .object_value()
        .and_then(|settings| settings.get("hooks"))
    else {
        return removed;
    };
    let Some(hooks) = setting.object_value() else {
        return removed;
    };
    for event in hooks.properties() {
        let name = event
            .name()
            .and_then(|name| name.decoded_value().ok())
            .unwrap_or_default();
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
            let matcher = string(&group, "matcher");
            let own: Vec<CstNode> = handlers
                .elements()
                .into_iter()
                .filter(|handler| {
                    string(handler, "command")
                        .is_some_and(|command| chosen(&name, matcher.as_deref(), &command))
                })
                .collect();
            if own.is_empty() {
                continue;
            }
            removed.extend(own.iter().map(|_| name.clone()));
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
    if !removed.is_empty() && hooks.properties().is_empty() {
        setting.remove();
    }
    removed
}

/// The string under `key` of the object `node`.
fn string(node: &CstNode, key: &str) -> Option<String> {
    node.as_object()
        .and_then(|object| object.get(key))
        .and_then(|property| property.value())
        .and_then(|value| value.as_string_lit())
        .and_then(|value| value.decoded_value().ok())
}

/// The words after `anb` where `command` names anb's hook command: a word
/// whose file name is `anb`, followed by the word `hook`, or by `status
/// --hook` as the releases before 0.10 wrote it. The line is split into
/// words as a shell splits it and is not parsed further. A guard around
/// the call, a directory before `anb` and a redirection after it leave
/// the two words side by side; a quoted mention is one word and does not
/// count; an unquoted mention, as in `echo anb hook`, counts as a call
/// does. The words run to the end of the line, past the end of the call.
fn hook_call(command: &str) -> Option<Vec<String>> {
    let words = command::words(command, Shell::Posix);
    let mut rest = words.as_slice();
    while let [program, call @ ..] = rest {
        let named_anb = program.rsplit('/').next() == Some("anb");
        let hook = matches!(call, [first, ..] if first == "hook")
            || matches!(call, [first, second, ..] if first == "status" && second == "--hook");
        if named_anb && hook {
            return Some(call.to_vec());
        }
        rest = call;
    }
    None
}

/// Whether the entry that runs `command` is anb's, whoever wrote it.
fn is_anb(command: &str) -> bool {
    hook_call(command).is_some()
}

fn is_stale(command: &str) -> bool {
    hook_call(command).is_some_and(|call| is_earlier_command(&call))
}
