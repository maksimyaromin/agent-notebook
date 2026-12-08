//! `references/messages.md`: an example of every diagnostic and refusal,
//! drawn as the command line draws it.

use crate::catalog;
use crate::report;
use anb_core::binding::{BadBinding, Lines};
use anb_core::config::{self, ConfigProblem, SettingsFile, Value};
use anb_core::history::Commit;
use anb_core::message::{
    Changes, ConfigDirFailure, ConfigDirSource, Form, Location, Message, Referrer, Renamed, Span,
    Titled,
};
use anb_core::notebook::Reference;
use anb_core::record::{Name, Type};
use semver::Version;
use std::fmt::Write as _;

const NOTEBOOK: &str = ".agent-notebook";
const SETTINGS: &str = ".agent-notebook/config.toml";
const DECISION: &str = "decision.git-answers-in-one-second";
const DECISION_FILE: &str = ".agent-notebook/decisions/decision.git-answers-in-one-second.md";
const RULE: &str = "decision.ship-only-paid-orders";
const RULE_FILE: &str = ".agent-notebook/rules/decision.ship-only-paid-orders.md";
const NOTE: &str = "note.git-version-floor";
const NOTE_FILE: &str = ".agent-notebook/notes/note.git-version-floor.md";
const TASK: &str = "task.check-asks-git-for-renames";
const TASK_FILE: &str = ".agent-notebook/tasks/task.check-asks-git-for-renames.md";
const BOUND_FILE: &str = "crates/anb/src/git.rs";
const BINDING: &str = "crates/anb/src/git.rs#L29-L35";

/// The text of `references/messages.md`.
pub fn render() -> String {
    let groups = [
        (
            catalog::SKILL_DIAGNOSTICS,
            catalog::SKILL_DIAGNOSTICS_INTRO,
            diagnostics(),
        ),
        (
            catalog::SKILL_REFUSALS,
            catalog::SKILL_REFUSALS_INTRO,
            refusals(),
        ),
    ];
    let mut text = format!(
        "{}\n\n{}\n\n",
        catalog::SKILL_MESSAGES_INTRO,
        catalog::SKILL_CONTENTS
    );
    for (heading, _, messages) in &groups {
        let _ = writeln!(text, "- {heading}: {}", codes(messages).join(", "));
    }
    for (heading, intro, messages) in &groups {
        let _ = write!(text, "\n## {heading}\n\n{intro}\n");
        let mut last = String::new();
        for message in messages {
            let code = code(message);
            if code != last {
                let _ = write!(text, "\n### {code}\n");
                last = code;
            }
            let mut drawn = Vec::new();
            let _ = report::diagnostic(message, false, &mut drawn);
            let _ = write!(text, "\n```text\n{}```\n", String::from_utf8_lossy(&drawn));
        }
    }
    text
}

/// The code of `message`, as `--json` prints it.
fn code(message: &Message) -> String {
    serde_json::to_value(message)
        .ok()
        .and_then(|value| value["code"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The codes of `messages`, each once, in order.
fn codes(messages: &[Message]) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for code in messages.iter().map(code) {
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes
}

fn name(text: &str) -> Name {
    Name::parse(text).expect("an example name")
}

fn at(file: &str, line: usize, column: usize, length: usize) -> Span {
    Span {
        file: file.to_owned(),
        line,
        column,
        length,
    }
}

/// The span of the binding in the example decision.
fn binding_span() -> Span {
    at(DECISION_FILE, 8, 11, BINDING.len())
}

fn commit(id: &str, date: &str, subject: &str) -> Commit {
    Commit {
        id: id.to_owned(),
        author: "Ada".to_owned(),
        date: date.to_owned(),
        subject: subject.to_owned(),
    }
}

fn renamed() -> Renamed {
    Renamed {
        to: "crates/anb/src/process.rs".to_owned(),
        commit: commit(
            "12e9722",
            "2026-12-08",
            "move the subprocess runner out of git.rs",
        ),
        similarity: 70,
    }
}

fn version(text: &str) -> Version {
    Version::parse(text).expect("an example version")
}

fn lines(first: usize, last: usize) -> Lines {
    Lines::new(first, last).expect("an example range")
}

/// What `anb check` and `anb skill --check` print, in the order of the
/// diagnostics of `check`.
#[allow(clippy::too_many_lines)]
fn diagnostics() -> Vec<Message> {
    vec![
        Message::NoFrontmatter {
            record: name(NOTE),
            file: NOTE_FILE.to_owned(),
        },
        Message::BadFrontmatter {
            record: name(NOTE),
            at: at(NOTE_FILE, 2, 8, 30),
            form: Form::Quoted,
        },
        Message::BadName {
            file: ".agent-notebook/notes/Git version floor.md".to_owned(),
        },
        Message::DuplicateName {
            name: name(NOTE),
            files: vec![
                NOTE_FILE.to_owned(),
                ".agent-notebook/archive/notes/note.git-version-floor.md".to_owned(),
            ],
        },
        Message::MissingField {
            record: name(NOTE),
            file: NOTE_FILE.to_owned(),
            field: "created".to_owned(),
        },
        Message::BadValue {
            record: name(NOTE),
            at: at(NOTE_FILE, 4, 10, 9),
            field: "created".to_owned(),
            value: "yesterday".to_owned(),
            form: Form::Date,
            values: Vec::new(),
            settings: None,
        },
        Message::MisplacedField {
            record: name(TASK),
            at: at(TASK_FILE, 6, 1, 5),
            field: "paths".to_owned(),
            record_type: Type::Task,
            declared_on: None,
        },
        Message::UnknownField {
            record: name(TASK),
            at: at(TASK_FILE, 6, 1, 7),
            field: "prority".to_owned(),
            near: Some("priority".to_owned()),
            settings: Some(SETTINGS.to_owned()),
        },
        Message::MissingRecord {
            record: name(DECISION),
            at: at(DECISION_FILE, 5, 7, 30),
            reference: Reference::Task,
            target: name("task.check-asks-git-for-moves"),
        },
        Message::MissingMention {
            record: name(DECISION),
            at: at(DECISION_FILE, 11, 40, 22),
            target: name("note.git-version-flor"),
        },
        Message::MissingLink {
            record: name(NOTE),
            at: at(NOTE_FILE, 6, 5, 11),
            target: "docs/git.md".to_owned(),
        },
        Message::LocalReference {
            record: name(DECISION),
            at: at(DECISION_FILE, 8, 5, 17),
            target: "note.my-git-setup".to_owned(),
        },
        Message::Cycle {
            record: name(DECISION),
            at: at(DECISION_FILE, 6, 13, 39),
            reference: Reference::Supersedes,
            names: vec![
                name(DECISION),
                name("decision.git-answers-in-five-seconds"),
                name(DECISION),
            ],
        },
        Message::Superseded {
            record: name(DECISION),
            file: DECISION_FILE.to_owned(),
            by: name("decision.git-answers-in-five-seconds"),
        },
        Message::SupersededTwice {
            record: name("decision.git-answers-in-five-seconds"),
            at: at(
                ".agent-notebook/decisions/decision.git-answers-in-five-seconds.md",
                5,
                13,
                35,
            ),
            target: name(DECISION),
            also: vec![at(
                ".agent-notebook/decisions/decision.git-answers-in-ten-seconds.md",
                5,
                13,
                35,
            )],
        },
        Message::BadBinding {
            record: name(DECISION),
            at: at(DECISION_FILE, 7, 5, 26),
            problem: BadBinding::NotABinding,
        },
        Message::BadBinding {
            record: name(RULE),
            at: at(RULE_FILE, 5, 5, 15),
            problem: BadBinding::TrailingSlash {
                pattern: "crates/anb/**".to_owned(),
            },
        },
        Message::RuleWithLines {
            record: name(RULE),
            at: at(RULE_FILE, 5, 5, BINDING.len()),
        },
        Message::NoChecksum {
            record: name(DECISION),
            at: at(DECISION_FILE, 7, 5, BINDING.len()),
            path: BOUND_FILE.to_owned(),
            lines: lines(29, 35),
        },
        Message::Moved {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            from: BINDING.to_owned(),
            places: vec![Location {
                path: "crates/anb/src/process.rs".to_owned(),
                lines: None,
            }],
            more: 0,
            renamed: Some(renamed()),
        },
        Message::Moved {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            from: BINDING.to_owned(),
            places: vec![Location {
                path: "crates/anb/src/process.rs".to_owned(),
                lines: Some(lines(12, 18)),
            }],
            more: 0,
            renamed: None,
        },
        Message::Moved {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            from: BINDING.to_owned(),
            places: vec![
                Location {
                    path: "crates/anb/src/hook.rs".to_owned(),
                    lines: Some(lines(40, 46)),
                },
                Location {
                    path: "crates/anb/src/process.rs".to_owned(),
                    lines: Some(lines(12, 18)),
                },
                Location {
                    path: "crates/anb/src/state.rs".to_owned(),
                    lines: Some(lines(88, 94)),
                },
            ],
            more: 1,
            renamed: None,
        },
        Message::Modified {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            path: BOUND_FILE.to_owned(),
            renamed: None,
            changes: Some(Changes {
                since: "3b12d9b".to_owned(),
                commits: vec![commit(
                    "4be1a07",
                    "2026-12-09",
                    "raise the git deadline to five seconds",
                )],
                count: 1,
            }),
        },
        Message::Modified {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            path: "crates/anb/src/process.rs".to_owned(),
            renamed: Some(renamed()),
            changes: None,
        },
        Message::Deleted {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            path: BOUND_FILE.to_owned(),
            pattern: false,
            removed_in: Some(commit("9d0e2f1", "2026-12-10", "remove the git subprocess")),
        },
        Message::Deleted {
            record: name(RULE),
            record_type: Type::Rule,
            at: at(RULE_FILE, 5, 5, 16),
            path: "crates/anb/src/hook/**".to_owned(),
            pattern: true,
            removed_in: None,
        },
        Message::RulesOverLimit {
            directory: ".agent-notebook/rules".to_owned(),
            settings: SETTINGS.to_owned(),
            size: 2_310,
            limit: 2_000,
            rules: 27,
        },
        Message::SharedBranch {
            record: name(TASK),
            at: at(TASK_FILE, 5, 9, 18),
            other: name("task.check-asks-git-for-copies"),
            branch: "feat/check-renames".to_owned(),
        },
        Message::BadConfig {
            file: SettingsFile::Team,
            directory: NOTEBOOK.to_owned(),
            problem: Box::new(ConfigProblem::BadValue {
                key: "delivery.rules".to_owned(),
                value: Value::String("lists".to_owned()),
                form: config::Form::OneOf(&["list", "native", "off"]),
                applies: Some(Value::String("list".to_owned())),
            }),
        },
        Message::BadConfig {
            file: SettingsFile::Team,
            directory: NOTEBOOK.to_owned(),
            problem: Box::new(ConfigProblem::NotASetting {
                key: "limits.rulez".to_owned(),
            }),
        },
        Message::CheckedByOlderVersion {
            file: SETTINGS.to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
        },
        Message::SkillDiffers {
            file: ".claude/skills/anb/SKILL.md".to_owned(),
            directory: ".claude/skills/anb".to_owned(),
        },
        Message::SetupDiffers {
            file: ".claude/settings.json".to_owned(),
        },
    ]
}

/// What a command prints when it refuses, before it writes anything.
#[allow(clippy::too_many_lines)]
fn refusals() -> Vec<Message> {
    let referrer = |record: &str, reference| Referrer {
        record: name(record),
        reference,
    };
    vec![
        Message::NoNotebook {
            directory: "/home/ada/anb".to_owned(),
        },
        Message::NoNotebookAt {
            path: "/home/ada/anb/notes".to_owned(),
        },
        Message::OlderFormat,
        Message::GlobalOlderFormat,
        Message::NewerFormat { format: 3 },
        Message::VersionTooOld {
            file: SETTINGS.to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: Some(
                ["npm", "install", "--global", "@supolka/agent-notebook@0.12.0"]
                    .map(str::to_owned)
                    .to_vec(),
            ),
        },
        Message::NoConsent,
        Message::UnknownInstall {
            path: "/home/ada/src/agent-notebook/target/release/anb".to_owned(),
            version: version("0.12.0"),
        },
        Message::UnsupportedUpdate {
            method: "npx".to_owned(),
            path: "/home/ada/.npm/_npx/3f9a1c/node_modules/@supolka/agent-notebook-linux-x64/bin/anb"
                .to_owned(),
            lockfile: None,
            version: version("0.12.0"),
        },
        Message::UnsupportedUpdate {
            method: "npm".to_owned(),
            path: "/home/ada/shop/node_modules/@supolka/agent-notebook-linux-x64/bin/anb".to_owned(),
            lockfile: Some("/home/ada/shop/package-lock.json".to_owned()),
            version: version("0.12.0"),
        },
        Message::UnsupportedUpdate {
            method: "mise".to_owned(),
            path: "/home/ada/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/node_modules/.mise/@supolka+agent-notebook-linux-x64@0.10.0/node_modules/@supolka/agent-notebook-linux-x64/bin/anb".to_owned(),
            lockfile: None,
            version: version("0.12.0"),
        },
        Message::UpdateFailed {
            command: ["npm", "install", "--global", "@supolka/agent-notebook@0.12.0"]
                .map(str::to_owned)
                .to_vec(),
            exit_code: Some(1),
            detail: None,
            running: version("0.11.4"),
        },
        Message::Shadowed {
            found: "0.11.4".to_owned(),
            path: "/usr/local/bin/anb".to_owned(),
            manager: "npm".to_owned(),
            version: version("0.12.0"),
            directory: "/home/ada/.local/share/npm/bin".to_owned(),
        },
        Message::CurrentFormat { format: 2 },
        Message::UncommittedChanges {
            directory: NOTEBOOK.to_owned(),
            files: vec![NOTE_FILE.to_owned()],
        },
        Message::NoRepository {
            directory: NOTEBOOK.to_owned(),
        },
        Message::UnfinishedMigration {
            directory: NOTEBOOK.to_owned(),
            journals: vec![".agent-notebook/.migrations.tmp/00000002.json".to_owned()],
        },
        Message::CopyExists {
            copy: "~/.agent-notebook.format-1".to_owned(),
        },
        Message::Unreadable {
            path: NOTE_FILE.to_owned(),
            detail: "Permission denied (os error 13)".to_owned(),
        },
        Message::Unwritable {
            path: "reports/anb-check.sarif".to_owned(),
            detail: "No such file or directory (os error 2)".to_owned(),
        },
        Message::NotManaged {
            file: ".claude/rules/agent-notebook".to_owned(),
            entry: ".claude/rules/agent-notebook -> ../../.agent-notebook/rules".to_owned(),
        },
        Message::NotManaged {
            file: ".git/hooks/pre-push".to_owned(),
            entry: "anb check || exit 1".to_owned(),
        },
        Message::SkillNotManaged {
            directory: ".claude/skills/anb/".to_owned(),
        },
        Message::NotJson {
            file: ".claude/settings.json".to_owned(),
            entry: r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb hook --agent claude-code"}]}]}}"#.to_owned(),
        },
        Message::BadHooks {
            file: ".claude/settings.json".to_owned(),
            entry: r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb hook --agent claude-code"}]}]}}"#.to_owned(),
        },
        Message::UnclosedBlock {
            file: "AGENTS.md".to_owned(),
        },
        Message::NoClaudeCode,
        Message::NotClaudeConfigDir {
            given: "~/.claude-team".to_owned(),
            path: "/home/alice/.claude-team".to_owned(),
            failure: ConfigDirFailure::NoClaudeJson,
            source: ConfigDirSource::Flag,
        },
        Message::NoLinks,
        Message::NoAuthor,
        Message::NoRecord {
            name: "decision.git-answers-in-one-sec".to_owned(),
            nearest: vec![name(DECISION)],
        },
        Message::NameTaken {
            name: name(DECISION),
            file: DECISION_FILE.to_owned(),
        },
        Message::NameInDestination {
            name: name(NOTE),
            file: "~/.agent-notebook/notes/note.git-version-floor.md".to_owned(),
        },
        Message::NoTask,
        Message::AmbiguousTask {
            text: "check git".to_owned(),
            tasks: vec![
                Titled {
                    name: name(TASK),
                    title: "check names the commit that renamed a bound file".to_owned(),
                },
                Titled {
                    name: name("task.check-asks-git-for-copies"),
                    title: "check names the commit that copied a bound file".to_owned(),
                },
            ],
        },
        Message::TasksOnBranch {
            branch: "feat/check-renames".to_owned(),
            tasks: vec![name(TASK), name("task.check-asks-git-for-copies")],
        },
        Message::ClosedTask {
            name: name(TASK),
            file: ".agent-notebook/archive/tasks/task.check-asks-git-for-renames.md".to_owned(),
        },
        Message::Archived {
            name: name(NOTE),
            file: ".agent-notebook/archive/notes/note.git-version-floor.md".to_owned(),
        },
        Message::NotArchived {
            name: name(NOTE),
            file: NOTE_FILE.to_owned(),
        },
        Message::CommittedReferrers {
            name: name(NOTE),
            referrers: vec![referrer(DECISION, Reference::Link)],
        },
        Message::LocalTargets {
            name: name(DECISION),
            targets: vec![name("note.my-git-setup")],
        },
        Message::LocalPath {
            name: name(DECISION),
            path: ".agent-notebook/local/files/task.check-asks-git-for-renames/timings.md".to_owned(),
        },
        Message::BoundToPaths {
            name: name(DECISION),
            paths: vec![BINDING.to_owned()],
        },
        Message::TargetsLeftBehind {
            name: name(NOTE),
            targets: vec![name(TASK)],
            global: false,
        },
        Message::ReferrersLeftBehind {
            name: name(NOTE),
            referrers: vec![referrer(DECISION, Reference::Mention)],
            global: false,
        },
        Message::NotATask {
            name: name(DECISION),
            record_type: Type::Decision,
        },
        Message::NoOutcome,
        Message::NoPaths,
        Message::UndeclaredField {
            field: "priority".to_owned(),
            record_type: Type::Task,
            declared: vec!["blocked-by".to_owned()],
            settings: SETTINGS.to_owned(),
        },
        Message::BadTag {
            tag: "Git Speed".to_owned(),
        },
        Message::NoSlug {
            text: "???".to_owned(),
        },
        Message::NoPath {
            path: "crates/anb/src/gti.rs".to_owned(),
        },
        Message::NoMatch {
            pattern: "crates/anb/src/hook/**".to_owned(),
        },
        Message::Outside {
            path: "../notes.md".to_owned(),
            notebook: None,
        },
        Message::Outside {
            path: NOTE_FILE.to_owned(),
            notebook: Some(NOTEBOOK.to_owned()),
        },
        Message::BadRange {
            path: BOUND_FILE.to_owned(),
            lines_in_file: 282,
            lines: lines(280, 290),
        },
        Message::BlankRange {
            path: BOUND_FILE.to_owned(),
            lines: lines(36, 37),
        },
        Message::AmbiguousLines {
            path: BOUND_FILE.to_owned(),
            lines: lines(40, 41),
            count: 3,
        },
        Message::NotText {
            path: "docs/diagram.png".to_owned(),
        },
        Message::LinesOnRule {
            binding: BINDING.to_owned(),
        },
        Message::NotABinding {
            binding: "https://github.com/rust-lang/git2-rs".to_owned(),
            problem: BadBinding::Url,
        },
        Message::AmbiguousBinding {
            record: name(DECISION),
            path: BOUND_FILE.to_owned(),
            bindings: vec![BINDING.to_owned(), "crates/anb/src/git.rs#L60-L72".to_owned()],
            failing: true,
        },
        Message::NoBinding {
            record: name(DECISION),
            binding: "crates/anb/src/git.rs#L60-L72".to_owned(),
            bindings: vec![BINDING.to_owned()],
        },
    ]
}
