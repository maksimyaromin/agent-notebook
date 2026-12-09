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
const DECISION: &str = "decision.a-charge-is-never-retried";
const DECISION_FILE: &str = ".agent-notebook/decisions/decision.a-charge-is-never-retried.md";
const RULE: &str = "decision.parcel-weights-include-the-packaging";
const RULE_FILE: &str = ".agent-notebook/rules/decision.parcel-weights-include-the-packaging.md";
const NOTE: &str = "note.provider-status-codes";
const NOTE_FILE: &str = ".agent-notebook/notes/note.provider-status-codes.md";
const TASK: &str = "task.handle-timeouts-of-the-payment-provider";
const TASK_FILE: &str = ".agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md";
const BOUND_FILE: &str = "src/gateway.js";
const BINDING: &str = "src/gateway.js#L3-L9";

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
        to: "src/provider.js".to_owned(),
        commit: commit(
            "12e9722",
            "2026-12-08",
            "refactor: move the provider client to src/provider.js",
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
            at: at(NOTE_FILE, 2, 8, 22),
            form: Form::Quoted,
        },
        Message::BadName {
            file: ".agent-notebook/notes/Provider status codes.md".to_owned(),
        },
        Message::DuplicateName {
            name: name(NOTE),
            files: vec![
                NOTE_FILE.to_owned(),
                ".agent-notebook/archive/notes/note.provider-status-codes.md".to_owned(),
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
            at: at(DECISION_FILE, 6, 7, 43),
            reference: Reference::Task,
            target: name("task.handle-timeout-of-the-payment-provider"),
        },
        Message::MissingMention {
            record: name(DECISION),
            at: at(DECISION_FILE, 12, 5, 25),
            target: name("note.provider-status-cods"),
        },
        Message::MissingLink {
            record: name(NOTE),
            at: at(NOTE_FILE, 6, 5, 16),
            target: "docs/provider.md".to_owned(),
        },
        Message::LocalReference {
            record: name(DECISION),
            at: at(DECISION_FILE, 8, 5, 27),
            target: "note.my-provider-test-setup".to_owned(),
        },
        Message::Cycle {
            record: name(DECISION),
            at: at(DECISION_FILE, 6, 13, 47),
            reference: Reference::Supersedes,
            names: vec![
                name(DECISION),
                name("decision.a-charge-is-retried-with-a-request-key"),
                name(DECISION),
            ],
        },
        Message::Superseded {
            record: name(DECISION),
            file: DECISION_FILE.to_owned(),
            by: name("decision.a-charge-is-retried-with-a-request-key"),
        },
        Message::SupersededTwice {
            record: name("decision.a-charge-is-retried-with-a-request-key"),
            at: at(
                ".agent-notebook/decisions/decision.a-charge-is-retried-with-a-request-key.md",
                5,
                13,
                34,
            ),
            target: name(DECISION),
            also: vec![at(
                ".agent-notebook/decisions/decision.a-charge-is-retried-after-confirmed-failure.md",
                5,
                13,
                34,
            )],
        },
        Message::BadBinding {
            record: name(DECISION),
            at: at(DECISION_FILE, 8, 5, 20),
            problem: BadBinding::NotABinding,
        },
        Message::BadBinding {
            record: name(RULE),
            at: at(RULE_FILE, 6, 5, 13),
            problem: BadBinding::TrailingSlash {
                pattern: "src/shipping/**".to_owned(),
            },
        },
        Message::RuleWithLines {
            record: name(RULE),
            at: at(RULE_FILE, 6, 5, 29),
        },
        Message::NoChecksum {
            record: name(DECISION),
            at: at(DECISION_FILE, 8, 5, BINDING.len()),
            path: BOUND_FILE.to_owned(),
            lines: lines(3, 9),
        },
        Message::Moved {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            from: BINDING.to_owned(),
            places: vec![Location {
                path: "src/provider.js".to_owned(),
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
                path: "src/provider.js".to_owned(),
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
                    path: "src/backup-gateway.js".to_owned(),
                    lines: Some(lines(3, 9)),
                },
                Location {
                    path: "src/provider.js".to_owned(),
                    lines: Some(lines(12, 18)),
                },
                Location {
                    path: "src/test-gateway.js".to_owned(),
                    lines: Some(lines(5, 11)),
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
                    "feat: retry a charge with a request key",
                )],
                count: 1,
            }),
        },
        Message::Modified {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            path: "src/provider.js".to_owned(),
            renamed: Some(renamed()),
            changes: None,
        },
        Message::Deleted {
            record: name(DECISION),
            record_type: Type::Decision,
            at: binding_span(),
            path: BOUND_FILE.to_owned(),
            pattern: false,
            removed_in: Some(commit(
                "9d0e2f1",
                "2026-12-10",
                "refactor: remove the provider client",
            )),
        },
        Message::Deleted {
            record: name(RULE),
            record_type: Type::Rule,
            at: at(RULE_FILE, 6, 5, 15),
            path: "src/shipping/**".to_owned(),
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
            at: at(TASK_FILE, 5, 9, 22),
            other: name("task.handle-errors-of-the-payment-provider"),
            branch: "feat/provider-timeouts".to_owned(),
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
                key: "prompt.max-record".to_owned(),
            }),
        },
        Message::CheckedByOlderVersion {
            file: SETTINGS.to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: Some(
                [
                    "npm",
                    "install",
                    "--global",
                    "@supolka/agent-notebook@0.12.0",
                ]
                .map(str::to_owned)
                .to_vec(),
            ),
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
            directory: "/home/ada/shop".to_owned(),
        },
        Message::NoNotebookAt {
            path: "/home/ada/shop/notes".to_owned(),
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
            path: "/home/ada/tools/anb".to_owned(),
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
        Message::NoRepositoryForHook {
            directory: "/home/alice/shop".to_owned(),
        },
        Message::GitUnanswered {
            directory: NOTEBOOK.to_owned(),
            detail: Some("fatal: .git/index: index file smaller than expected".to_owned()),
        },
        Message::GitUnansweredForHook {
            directory: "/home/alice/shop".to_owned(),
            // git's documented wording for a repository another user owns;
            // a run on one account cannot produce it to copy from.
            detail: Some(
                "fatal: detected dubious ownership in repository at '/home/alice/shop'".to_owned(),
            ),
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
            given: "~/tools/claud".to_owned(),
            path: "/home/ada/tools/claud".to_owned(),
            failure: ConfigDirFailure::Missing,
            source: ConfigDirSource::Flag,
        },
        Message::NoLinks,
        Message::NoAuthor,
        Message::NoRecord {
            name: "decision.a-charge-is-never-retrid".to_owned(),
            nearest: vec![name(DECISION)],
        },
        Message::NameTaken {
            name: name(DECISION),
            file: DECISION_FILE.to_owned(),
        },
        Message::NameInDestination {
            name: name(NOTE),
            file: "~/.agent-notebook/notes/note.provider-status-codes.md".to_owned(),
        },
        Message::NoTask,
        Message::AmbiguousTask {
            text: "handle provider".to_owned(),
            tasks: vec![
                Titled {
                    name: name(TASK),
                    title: "Handle timeouts of the payment provider".to_owned(),
                },
                Titled {
                    name: name("task.handle-errors-of-the-payment-provider"),
                    title: "Handle errors of the payment provider".to_owned(),
                },
            ],
        },
        Message::TasksOnBranch {
            branch: "feat/provider-timeouts".to_owned(),
            tasks: vec![name(TASK), name("task.handle-errors-of-the-payment-provider")],
        },
        Message::ClosedTask {
            name: name(TASK),
            file: ".agent-notebook/archive/tasks/task.handle-timeouts-of-the-payment-provider.md".to_owned(),
        },
        Message::Archived {
            name: name(NOTE),
            file: ".agent-notebook/archive/notes/note.provider-status-codes.md".to_owned(),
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
            targets: vec![name("note.my-provider-test-setup")],
        },
        Message::LocalPath {
            name: name(DECISION),
            path: ".agent-notebook/local/files/task.handle-timeouts-of-the-payment-provider/timings.md".to_owned(),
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
            tag: "Provider Status".to_owned(),
        },
        Message::NoSlug {
            text: "???".to_owned(),
        },
        Message::NoPath {
            path: "src/gatway.js".to_owned(),
        },
        Message::NoMatch {
            pattern: "src/shipping/**".to_owned(),
        },
        Message::Outside {
            path: "../provider-notes.md".to_owned(),
            notebook: None,
        },
        Message::Outside {
            path: NOTE_FILE.to_owned(),
            notebook: Some(NOTEBOOK.to_owned()),
        },
        Message::BadRange {
            path: BOUND_FILE.to_owned(),
            lines_in_file: 17,
            lines: lines(16, 20),
        },
        Message::BlankRange {
            path: BOUND_FILE.to_owned(),
            lines: lines(10, 10),
        },
        Message::AmbiguousLines {
            path: BOUND_FILE.to_owned(),
            lines: lines(8, 9),
            count: 2,
        },
        Message::NotText {
            path: "docs/provider-flow.png".to_owned(),
        },
        Message::LinesOnRule {
            binding: "src/shipping/weights.js#L3-L9".to_owned(),
        },
        Message::NotABinding {
            binding: "https://payments.example.com/v1".to_owned(),
            problem: BadBinding::Url,
        },
        Message::AmbiguousBinding {
            record: name(DECISION),
            path: BOUND_FILE.to_owned(),
            bindings: vec![BINDING.to_owned(), "src/gateway.js#L11-L17".to_owned()],
            failing: true,
        },
        Message::NoBinding {
            record: name(DECISION),
            binding: "src/gateway.js#L11-L17".to_owned(),
            bindings: vec![BINDING.to_owned()],
        },
    ]
}
