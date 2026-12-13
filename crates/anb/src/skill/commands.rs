//! `references/commands.md`: every command with its synopsis and its
//! options, read from the clap definitions, and one reply, written by the
//! catalog from an example of what the command returns.

use crate::catalog;
use crate::cli::Cli;
use crate::harness::{ClaudeCode, Hooks as _, Moment};
use crate::report::{self, BindingStatus, Diagnostic, Format, HistoryAnswer, Report, View};
use anb_core::MemoryStorage;
use anb_core::binding::Checksum;
use anb_core::context::{Session, SessionTask, Task};
use anb_core::history::Commit;
use anb_core::message::{Changes, Message, Span};
use anb_core::migrate::{FieldChange, Rewrite};
use anb_core::notebook::{Notebook, Place, Query};
use anb_core::record::{Entry, Name, Type};
use anb_core::write::{
    AuthorSource, GitChange, NextStep, Replaced, Reply, SetupAction, SetupFact, SetupFile, Written,
};
use clap::{Arg, CommandFactory as _};
use std::fmt::Write as _;

const DECISION: &str = "decision.a-charge-is-never-retried";
const DECISION_FILE: &str = ".agent-notebook/decisions/decision.a-charge-is-never-retried.md";
const TASK: &str = "task.handle-timeouts-of-the-payment-provider";
const TASK_FILE: &str = ".agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md";
const BINDING: &str = "src/gateway.js#L3-L9";
const CHECKSUM: &str = "087cabf57a444494";
const AUTHOR: &str = "Ada";
const DATE: &str = "2026-12-03";

/// The decision the examples read, show and check.
const DECISION_TEXT: &str = "---
title: A charge is never retried
author: Ada
agent: claude-code
created: 2026-12-03
task: task.handle-timeouts-of-the-payment-provider
paths:
  - path: src/gateway.js#L3-L9
    checksum: 087cabf57a444494
---
`charge` sends each charge to the payment provider once and returns its answer, declined or not. A charge sent again after a timeout can take the customer's money twice, so `chargeStatus` asks the provider what became of it instead.
";

/// The text of `references/commands.md`.
pub fn render() -> String {
    let mut cli = Cli::command().bin_name("anb");
    cli.build();
    let mut sections = String::new();
    let globals: Vec<&Arg> = cli
        .get_arguments()
        .filter(|arg| arg.is_global_set())
        .collect();
    let _ = writeln!(sections, "## {}\n", catalog::SKILL_GLOBAL_OPTIONS);
    options(&mut sections, &globals);
    let mut names = Vec::new();
    for command in cli.get_subcommands_mut() {
        let name = command.get_name().to_owned();
        if name == "help" {
            continue;
        }
        let _ = writeln!(sections, "## anb {name}\n");
        if let Some(about) = command.get_about() {
            let _ = writeln!(sections, "{about}.\n");
        }
        let usage = command.render_usage().to_string();
        let usage = usage.strip_prefix("Usage: ").unwrap_or(&usage);
        let _ = writeln!(sections, "```text\n{usage}\n```\n");
        let own: Vec<&Arg> = command
            .get_arguments()
            .filter(|arg| {
                !arg.is_global_set() && !matches!(arg.get_id().as_str(), "help" | "version")
            })
            .collect();
        options(&mut sections, &own);
        if let Some(reply) = reply(&name) {
            let _ = writeln!(
                sections,
                "{}\n\n```text\n{reply}```\n",
                catalog::SKILL_ONE_REPLY
            );
        }
        names.push(name);
    }
    let mut text = format!("{}\n\n", catalog::SKILL_COMMANDS_INTRO);
    let _ = writeln!(text, "{}\n", catalog::SKILL_CONTENTS);
    let _ = writeln!(text, "- {}", catalog::SKILL_GLOBAL_OPTIONS);
    for name in &names {
        let _ = writeln!(text, "- anb {name}");
    }
    text.push('\n');
    text.push_str(sections.trim_end());
    text.push('\n');
    text
}

/// A table of `args`, each with its help and the values it takes.
fn options(out: &mut String, args: &[&Arg]) {
    if args.is_empty() {
        return;
    }
    let _ = writeln!(
        out,
        "| {} | {} |\n|---|---|",
        catalog::SKILL_OPTION,
        catalog::SKILL_MEANING
    );
    for arg in args {
        let help = arg.get_help().map(ToString::to_string).unwrap_or_default();
        let values: Vec<String> = arg
            .get_possible_values()
            .iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| format!("`{}`", value.get_name()))
            .collect();
        let help = if values.is_empty() {
            help
        } else {
            format!("{help}: {}", values.join(", "))
        };
        let _ = writeln!(out, "| `{}` | {help} |", spelling(arg));
    }
    out.push('\n');
}

/// How `arg` is written on the command line.
fn spelling(arg: &Arg) -> String {
    let value = arg
        .get_value_names()
        .and_then(|names| names.first())
        .map_or_else(|| arg.get_id().as_str().to_uppercase(), ToString::to_string);
    match arg.get_long() {
        Some(long) if arg.get_action().takes_values() => format!("--{long} <{value}>"),
        Some(long) => format!("--{long}"),
        None => format!("<{value}>"),
    }
}

fn name(text: &str) -> Name {
    Name::parse(text).expect("an example name")
}

fn decision_binding() -> Written {
    Written {
        path: BINDING.to_owned(),
        checksum: Some(CHECKSUM.parse::<Checksum>().expect("an example checksum")),
    }
}

/// The command line and the reply of an example run of `command`.
#[allow(clippy::too_many_lines)]
fn reply(command: &str) -> Option<String> {
    let (line, printed) = match command {
        "setup" => ("anb setup --yes", replied(&set_up())),
        "check" => ("anb check", checked()),
        "add" => (
            "anb add decision \"A charge is never retried\" --path src/gateway.js#L3-L9 --body \"A charge sent again after a timeout can take the customer's money twice.\"",
            replied(&Reply::Added {
                record: name(DECISION),
                record_type: Type::Decision,
                file: DECISION_FILE.to_owned(),
                author: AUTHOR.to_owned(),
                author_from: AuthorSource::GitUserName,
                task: Some(name(TASK)),
                bindings: vec![decision_binding()],
                archived: None,
                empty_body: false,
            }),
        ),
        "bind" => (
            "anb bind decision.a-charge-is-never-retried src/gateway.js#L3-L9",
            replied(&Reply::Bound {
                record: name(DECISION),
                binding: decision_binding(),
                replaced: Some(Replaced::Checksum(
                    "1c97f4f4f9b3c5b9".parse().expect("an example checksum"),
                )),
            }),
        ),
        "show" => ("anb show decision.a-charge-is-never-retried", shown()),
        "list" => ("anb list decisions charge", listed()),
        "start" => (
            "anb start handle timeouts",
            replied(&Reply::Started {
                record: name(TASK),
                file: TASK_FILE.to_owned(),
                assignee: Some(AUTHOR.to_owned()),
                branch: Some("feat/provider-timeouts".to_owned()),
                branch_written: true,
                next_step: Some(NextStep {
                    position: 2,
                    count: 3,
                    text: "look up the charge status after a timeout".to_owned(),
                }),
            }),
        ),
        "log" => (
            "anb log \"The provider completed the charge after the request timed out. A status lookup found it.\"",
            replied(&Reply::Logged {
                record: name(TASK),
                entry: Entry {
                    date: DATE.to_owned(),
                    author: AUTHOR.to_owned(),
                    agent: Some("claude-code".to_owned()),
                    text: "The provider completed the charge after the request timed out. A status lookup found it."
                        .to_owned(),
                },
            }),
        ),
        "close" => (
            "anb close --outcome \"Done: a timeout triggers a status lookup. The charge is never sent again.\"",
            replied(&Reply::Closed {
                record: name(TASK),
                file: ".agent-notebook/archive/tasks/task.handle-timeouts-of-the-payment-provider.md".to_owned(),
                kept: vec![name(DECISION)],
                archived: Vec::new(),
                files: None,
                unchecked: 0,
            }),
        ),
        "update" => (
            "anb update --yes",
            replied(&Reply::Installed {
                version: semver::Version::new(0, 12, 0),
                path: "/home/ada/.local/share/npm/bin/anb".to_owned(),
                next: None,
            }),
        ),
        "archive" => (
            "anb archive note.provider-status-codes",
            replied(&Reply::Archived {
                record: name("note.provider-status-codes"),
                file: ".agent-notebook/archive/notes/note.provider-status-codes.md".to_owned(),
                referrers: Vec::new(),
            }),
        ),
        "restore" => (
            "anb restore note.provider-status-codes",
            replied(&Reply::Restored {
                record: name("note.provider-status-codes"),
                file: ".agent-notebook/notes/note.provider-status-codes.md".to_owned(),
            }),
        ),
        "move" => (
            "anb move note.provider-status-codes --shared",
            replied(&Reply::Moved {
                record: name("note.provider-status-codes"),
                from: ".agent-notebook/local/notes/note.provider-status-codes.md".to_owned(),
                to: ".agent-notebook/notes/note.provider-status-codes.md".to_owned(),
                git: GitChange::NewFile,
            }),
        ),
        "context" => ("anb context", session_start()),
        "hook" => (
            "anb hook --agent claude-code",
            format!(
                "{}\n",
                ClaudeCode.reply(
                    &Moment::SessionStart { fresh: true },
                    "agent-notebook: no current task",
                    None
                )
            ),
        ),
        "migrate" => ("anb migrate", migrated()),
        "skill" => (
            "anb skill .claude/skills/anb",
            replied(&Reply::Wrote {
                directory: ".claude/skills/anb".to_owned(),
            }),
        ),
        _ => return None,
    };
    Some(format!("$ {line}\n{printed}"))
}

fn replied(reply: &Reply) -> String {
    let mut out = Vec::new();
    let _ = report::replies(std::slice::from_ref(reply), false, false, &mut out);
    String::from_utf8(out).unwrap_or_default()
}

fn checked() -> String {
    let diagnostic = Message::Modified {
        record: name(DECISION),
        record_type: Type::Decision,
        at: Span {
            file: DECISION_FILE.to_owned(),
            line: 8,
            column: 11,
            length: BINDING.len(),
        },
        path: "src/gateway.js".to_owned(),
        renamed: None,
        changes: Some(Changes {
            since: "3b12d9b".to_owned(),
            commits: vec![Commit {
                id: "4be1a07".to_owned(),
                author: AUTHOR.to_owned(),
                date: "2026-12-09".to_owned(),
                subject: "feat: retry a charge with a request key".to_owned(),
            }],
            count: 1,
        }),
    };
    let report = Report {
        diagnostics: vec![Diagnostic {
            level: diagnostic.level(),
            message: diagnostic,
        }],
        changes: Vec::new(),
        records: 12,
        bindings: 9,
        fixable: 0,
        history: HistoryAnswer::Answered,
        styled: false,
        source: &|file| (file == DECISION_FILE).then(|| DECISION_TEXT.to_owned()),
    };
    let mut out = Vec::new();
    let _ = report::write(&report, Format::Full, &mut out);
    String::from_utf8(out).unwrap_or_default()
}

fn shown() -> String {
    let view = View {
        name: name(DECISION),
        record_type: Type::Decision,
        place: Place::Shared,
        file: DECISION_FILE.to_owned(),
        bindings: vec![BindingStatus::of(BINDING.to_owned(), None)],
        links_to: Vec::new(),
        superseded_by: Vec::new(),
        named_by: Vec::new(),
        records: Vec::new(),
        files: Vec::new(),
        text: DECISION_TEXT.to_owned(),
    };
    let mut out = Vec::new();
    let _ = report::show(&view, false, &mut out);
    String::from_utf8(out).unwrap_or_default()
}

fn listed() -> String {
    let storage = MemoryStorage::from_files([
        (
            "decisions/decision.a-charge-is-never-retried.md",
            DECISION_TEXT,
        ),
        (
            "decisions/decision.a-charge-status-is-never-cached.md",
            "---\ntitle: A charge status is never cached\nauthor: Ada\ncreated: 2026-12-02\n---\n",
        ),
    ]);
    let Ok(notebook) = Notebook::load(&storage, ".agent-notebook") else {
        return String::new();
    };
    let selected = notebook.select(&Query {
        places: vec![Place::Shared, Place::Local],
        record_type: Some(Type::Decision),
        text: vec!["charge".to_owned()],
        tag: None,
        author: None,
        assignee: None,
        path: None,
        task: None,
        fields: Vec::new(),
    });
    let mut out = Vec::new();
    let _ = report::list(&selected, None, Some(Type::Decision), false, &mut out);
    String::from_utf8(out).unwrap_or_default()
}

fn session_start() -> String {
    let session = Session {
        task: SessionTask::One(Box::new(Task {
            name: name(TASK),
            title: "Handle timeouts of the payment provider".to_owned(),
            file: TASK_FILE.to_owned(),
            assignee: None,
            next_step: Some(NextStep {
                position: 2,
                count: 3,
                text: "look up the charge status after a timeout".to_owned(),
            }),
            log: vec![Entry {
                date: DATE.to_owned(),
                author: AUTHOR.to_owned(),
                agent: Some("claude-code".to_owned()),
                text: "The provider completed the charge after the request timed out. A status lookup found it.".to_owned(),
            }],
        })),
        rules: vec!["Parcel weights include the packaging".to_owned()],
        local: Vec::new(),
        global: Vec::new(),
        older_format: Vec::new(),
        errors: Some(1),
    };
    let mut text = catalog::session_start(&session, ".agent-notebook", None).join("\n");
    text.push('\n');
    text
}

fn migrated() -> String {
    replied(&Reply::Migrated {
        notebook: ".agent-notebook".to_owned(),
        copy: None,
        records: vec![Rewrite {
            record: name("decision.parcel-weights-include-the-packaging"),
            record_type: Type::Rule,
            place: Place::Shared,
            from: ".agent-notebook/decisions/decision.parcel-weights-include-the-packaging.md"
                .to_owned(),
            to: ".agent-notebook/rules/decision.parcel-weights-include-the-packaging.md".to_owned(),
            changes: vec![FieldChange::Dropped {
                field: "kind".to_owned(),
                value: "rule".to_owned(),
            }],
        }],
        settings: ".agent-notebook/config.toml".to_owned(),
        min_version: Some(semver::Version::new(0, 12, 0)),
        fields: Vec::new(),
        removed: Vec::new(),
        directories: Vec::new(),
        files: Vec::new(),
        parts: Vec::new(),
        dry_run: false,
    })
}

/// The default setup in a repository with Claude Code, whose `CLAUDE.md`
/// imports `AGENTS.md`, and GitHub Actions.
fn set_up() -> Reply {
    let file = |file: &str, action, facts| SetupFile {
        file: file.to_owned(),
        action,
        target: None,
        facts,
    };
    let events = ["SessionStart", "UserPromptSubmit", "PreToolUse"];
    Reply::SetUp {
        found: vec![".claude/".to_owned(), ".github/workflows/".to_owned()],
        found_nothing: false,
        files: vec![
            file(
                ".agent-notebook/config.toml",
                SetupAction::Wrote,
                Vec::new(),
            ),
            file(".agent-notebook/.gitignore", SetupAction::Wrote, Vec::new()),
            file(
                ".claude/settings.json",
                SetupAction::Wrote,
                vec![SetupFact::HookEntries {
                    events: events.map(str::to_owned).to_vec(),
                }],
            ),
            file(".claude/skills/anb/", SetupAction::Wrote, Vec::new()),
            file(
                "CLAUDE.md",
                SetupAction::Unchanged,
                vec![SetupFact::Imports {
                    file: "AGENTS.md".to_owned(),
                }],
            ),
            file("AGENTS.md", SetupAction::Wrote, vec![SetupFact::Block]),
            file(
                ".github/workflows/agent-notebook.yml",
                SetupAction::Wrote,
                Vec::new(),
            ),
        ],
        check: false,
    }
}
