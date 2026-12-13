//! The catalog on one page: a sample of every message, reply and help text
//! as the command line prints it. The snapshot is where the wording of the
//! whole tool is reviewed.

use anb::catalog;
use anb::report::{
    self, BindingStatus, Diagnostic, Format, HistoryAnswer, Link, Referral, Report, View,
    WorkingFile,
};
use anb::update::Requirement;
use anb_core::binding::{BadBinding, Lines};
use anb_core::check::{Change, Repair};
use anb_core::config::{self, ConfigProblem, SettingsFile, Value};
use anb_core::context::{self, BoundRecord, Session, SessionTask, Task, Touch};
use anb_core::history::Commit;
use anb_core::message::{
    Changes, ConfigDirFailure, ConfigDirSource, Form, Level, Location, Message, Referrer, Renamed,
    Span, Titled,
};
use anb_core::migrate::{FieldChange, FileText, Rewrite};
use anb_core::notebook::{Place, Reference};
use anb_core::record::{Entry, Name, Type};
use anb_core::write::{
    AuthorSource, GitChange, NextStep, Replaced, Reply, SetupAction, SetupFact, SetupFile,
    WorkingFiles, Written,
};
use semver::Version;
use std::fmt::Write as _;

const RULE: &str = ".agent-notebook/rules/decision.order-delete-keeps-invoices.md";
const DECISION: &str = ".agent-notebook/decisions/decision.git-answers-in-one-second.md";
const NOTE: &str = ".agent-notebook/notes/note.cart-total.md";
const TASK: &str = ".agent-notebook/tasks/task.abandoned-cart-loses-discount.md";

fn name(text: &str) -> Name {
    Name::parse(text).unwrap()
}

fn span(file: &str, line: usize, column: usize, length: usize) -> Span {
    Span {
        file: file.to_owned(),
        line,
        column,
        length,
    }
}

fn commit(id: &str, author: &str, date: &str, subject: &str) -> Commit {
    Commit {
        id: id.to_owned(),
        author: author.to_owned(),
        date: date.to_owned(),
        subject: subject.to_owned(),
    }
}

fn renamed(to: &str) -> Renamed {
    Renamed {
        to: to.to_owned(),
        commit: commit(
            "5b1f3c8a2",
            "Alice Baker",
            "2026-10-26",
            "move orders into shop",
        ),
        similarity: 70,
    }
}

fn place(path: &str, first: usize, last: usize) -> Location {
    Location {
        path: path.to_owned(),
        lines: Lines::new(first, last),
    }
}

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn npm_install(version: &str) -> Vec<String> {
    ["npm", "install", "--global"]
        .map(str::to_owned)
        .into_iter()
        .chain([format!("@supolka/agent-notebook@{version}")])
        .collect()
}

fn pnpm_add(version: &str) -> Vec<String> {
    ["pnpm", "add", "--global"]
        .map(str::to_owned)
        .into_iter()
        .chain([format!("@supolka/agent-notebook@{version}")])
        .collect()
}

fn requirement(command: Option<Vec<String>>) -> Requirement {
    Requirement {
        required: version("0.12.0"),
        version: version("0.11.4"),
        command,
    }
}

fn bad_config(file: SettingsFile, problem: ConfigProblem) -> Message {
    Message::BadConfig {
        file,
        directory: ".agent-notebook".to_owned(),
        problem: Box::new(problem),
    }
}

#[allow(clippy::too_many_lines)]
fn messages() -> Vec<Message> {
    let rule = name("decision.order-delete-keeps-invoices");
    let decision = name("decision.git-answers-in-one-second");
    let note = name("note.cart-total");
    let task = name("task.abandoned-cart-loses-discount");
    let deadline_raised = commit(
        "4be1a07",
        "Alice Baker",
        "2026-12-09",
        "raise the git deadline to five seconds",
    );
    vec![
        bad_config(
            SettingsFile::Team,
            ConfigProblem::BadValue {
                key: "delivery.rules".to_owned(),
                value: Value::String("lists".to_owned()),
                form: config::Form::OneOf(&["list", "native", "off"]),
                applies: Some(Value::String("list".to_owned())),
            },
        ),
        bad_config(
            SettingsFile::Local,
            ConfigProblem::BadValue {
                key: "delivery.deadline-ms".to_owned(),
                value: Value::Integer(0),
                form: config::Form::Count { min: 1 },
                applies: Some(Value::Integer(1000)),
            },
        ),
        bad_config(
            SettingsFile::Local,
            ConfigProblem::BadValue {
                key: "messages.max-nearest-names".to_owned(),
                value: Value::Integer(-1),
                form: config::Form::Count { min: 0 },
                applies: Some(Value::Integer(3)),
            },
        ),
        bad_config(
            SettingsFile::Team,
            ConfigProblem::BadValue {
                key: "session-start.rules-max-characters".to_owned(),
                value: Value::Integer(50_000_000_000),
                form: config::Form::Count { min: 0 },
                applies: Some(Value::Integer(10_000)),
            },
        ),
        bad_config(
            SettingsFile::Team,
            ConfigProblem::BadValue {
                key: "claude-config-dir".to_owned(),
                value: Value::String("tools/claude".to_owned()),
                form: config::Form::Directory,
                applies: None,
            },
        ),
        Message::NotClaudeConfigDir {
            given: "~/tools/claud".to_owned(),
            path: "/home/alice/tools/claud".to_owned(),
            failure: ConfigDirFailure::Missing,
            source: ConfigDirSource::Flag,
        },
        Message::NotClaudeConfigDir {
            given: "tools/claud".to_owned(),
            path: "/home/alice/tools/claud".to_owned(),
            failure: ConfigDirFailure::Missing,
            source: ConfigDirSource::Flag,
        },
        Message::NotClaudeConfigDir {
            given: "~/tools/claud".to_owned(),
            path: "/home/alice/tools/claud".to_owned(),
            failure: ConfigDirFailure::NotADirectory,
            source: ConfigDirSource::Setting,
        },
        Message::NotClaudeConfigDir {
            given: "~".to_owned(),
            path: "/home/alice".to_owned(),
            failure: ConfigDirFailure::NoClaudeJson,
            source: ConfigDirSource::Flag,
        },
        Message::NotClaudeConfigDir {
            given: "~/.claude".to_owned(),
            path: "/home/alice/.claude".to_owned(),
            failure: ConfigDirFailure::NoClaudeJson,
            source: ConfigDirSource::Default,
        },
        bad_config(
            SettingsFile::Team,
            ConfigProblem::NotASetting {
                key: "prompt.max-record".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Local,
            ConfigProblem::Ignored {
                key: "delivery.rules".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Extended(".claude/skills/our-method/anb.toml".to_owned()),
            ConfigProblem::Ignored {
                key: "format".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Team,
            ConfigProblem::GlobalOnly {
                key: "claude-config-dir".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Extended("team/anb.toml".to_owned()),
            ConfigProblem::GlobalOnly {
                key: "claude-config-dir".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Local,
            ConfigProblem::GlobalOnly {
                key: "claude-config-dir".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Extended(".claude/skills/review/anb.toml".to_owned()),
            ConfigProblem::Redeclared {
                field: "priority".to_owned(),
                first: ".claude/skills/our-method/anb.toml".to_owned(),
            },
        ),
        bad_config(
            SettingsFile::Extended(".claude/skills/our-method/anb.toml".to_owned()),
            ConfigProblem::Missing,
        ),
        bad_config(SettingsFile::Team, ConfigProblem::Malformed { line: 3 }),
        bad_config(SettingsFile::Local, ConfigProblem::Unreadable),
        Message::NewerFormat { format: 3 },
        Message::VersionTooOld {
            file: ".agent-notebook/config.toml".to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: Some(npm_install("0.12.0")),
        },
        Message::VersionTooOld {
            file: ".agent-notebook/config.toml".to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: None,
        },
        Message::CheckedByOlderVersion {
            file: ".agent-notebook/config.toml".to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: Some(npm_install("0.12.0")),
        },
        Message::CheckedByOlderVersion {
            file: ".agent-notebook/config.toml".to_owned(),
            line: 2,
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: None,
        },
        Message::ReadByOlderVersion {
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: Some(npm_install("0.12.0")),
        },
        Message::ReadByOlderVersion {
            required: version("0.12.0"),
            version: version("0.11.4"),
            command: None,
        },
        Message::NoConsent,
        Message::UnknownInstall {
            path: "/Users/bob/src/agent-notebook/target/release/anb".to_owned(),
            version: version("0.12.0"),
        },
        unsupported_update(
            "bunx",
            "/home/alice/.bun/install/cache/.bunx-1000/@supolka/agent-notebook@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            None,
        ),
        unsupported_update(
            "pnpm",
            "/home/alice/shop/node_modules/.pnpm/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            Some("/home/alice/shop/pnpm-lock.yaml"),
        ),
        unsupported_update(
            "mise",
            "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/node_modules/.mise/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            None,
        ),
        Message::UpdateFailed {
            command: pnpm_add("0.12.0"),
            exit_code: Some(1),
            detail: None,
            running: version("0.11.4"),
        },
        Message::UpdateFailed {
            command: pnpm_add("0.12.0"),
            exit_code: None,
            detail: Some("No such file or directory (os error 2)".to_owned()),
            running: version("0.11.4"),
        },
        Message::UpdateFailed {
            command: pnpm_add("0.12.0"),
            exit_code: None,
            detail: None,
            running: version("0.11.4"),
        },
        Message::Shadowed {
            found: "0.11.4".to_owned(),
            path: "/usr/local/bin/anb".to_owned(),
            manager: "npm".to_owned(),
            version: version("0.12.0"),
            directory: "/Users/alice/.nvm/versions/node/v24.22.1/bin".to_owned(),
        },
        bad_config(
            SettingsFile::Team,
            ConfigProblem::BadValue {
                key: "min-version".to_owned(),
                value: Value::String("0.12".to_owned()),
                form: config::Form::Version,
                applies: None,
            },
        ),
        Message::OlderFormat,
        Message::GlobalOlderFormat,
        Message::CurrentFormat { format: 2 },
        Message::UncommittedChanges {
            directory: ".agent-notebook".to_owned(),
            files: vec![
                ".agent-notebook/tasks/task.low-stock-warning.md".to_owned(),
                ".agent-notebook/tasks/task.price-every-item.md".to_owned(),
                ".agent-notebook/notes/note.cart-total.md".to_owned(),
                ".agent-notebook/notes/note.vendor-quote-for-search.md".to_owned(),
                ".agent-notebook/decisions/decision.search-vendor-shortlist.md".to_owned(),
            ],
        },
        Message::NoRepository {
            directory: ".agent-notebook".to_owned(),
        },
        Message::GitFailedForMigration {
            directory: ".agent-notebook".to_owned(),
            detail: Some("fatal: .git/index: index file smaller than expected".to_owned()),
        },
        Message::GitFailedForMigration {
            directory: ".agent-notebook".to_owned(),
            detail: None,
        },
        Message::NoRepositoryForHook {
            directory: "/home/alice/shop".to_owned(),
        },
        Message::GitFailed {
            directory: "/home/alice/shop".to_owned(),
            detail: Some("fatal: .git/index: index file smaller than expected".to_owned()),
        },
        Message::GitFailed {
            directory: "/home/alice/shop".to_owned(),
            detail: Some("git did not start: No such file or directory (os error 2)".to_owned()),
        },
        Message::GitFailed {
            directory: "/home/alice/shop".to_owned(),
            detail: None,
        },
        Message::GitFailedReading {
            directory: "/home/alice/shop".to_owned(),
            detail: Some("fatal: .git/index: index file smaller than expected".to_owned()),
        },
        Message::GitFailedReading {
            directory: "/home/alice/shop".to_owned(),
            detail: Some("git did not start: No such file or directory (os error 2)".to_owned()),
        },
        Message::UnfinishedMigration {
            directory: ".agent-notebook".to_owned(),
            journals: vec![".agent-notebook/.migrations.tmp/00000002.json".to_owned()],
        },
        Message::CopyExists {
            copy: "~/.agent-notebook.format-1".to_owned(),
        },
        Message::NoNotebook {
            directory: "/home/dev/project".to_owned(),
        },
        Message::NoNotebookAt {
            path: "/home/dev/project/project-notes".to_owned(),
        },
        Message::Unreadable {
            path: NOTE.to_owned(),
            detail: "Permission denied (os error 13)".to_owned(),
        },
        Message::Unwritable {
            path: "reports/gl-code-quality-report.json".to_owned(),
            detail: "No such file or directory (os error 2)".to_owned(),
        },
        Message::NotJson {
            file: ".claude/settings.json".to_owned(),
            entry: r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb hook --agent claude-code"}]}]}}"#.to_owned(),
        },
        Message::BadHooks {
            file: ".claude/settings.json".to_owned(),
            entry: r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb hook --agent claude-code"}]}]}}"#.to_owned(),
        },
        Message::SkillDiffers {
            file: ".claude/skills/anb/SKILL.md".to_owned(),
            directory: ".claude/skills/anb".to_owned(),
        },
        Message::NotManaged {
            file: ".claude/rules/agent-notebook".to_owned(),
            entry: ".claude/rules/agent-notebook -> ../../.agent-notebook/rules".to_owned(),
        },
        Message::UnclosedBlock {
            file: "AGENTS.md".to_owned(),
        },
        Message::NoFrontmatter {
            record: note.clone(),
            file: NOTE.to_owned(),
        },
        Message::BadFrontmatter {
            record: note.clone(),
            at: span(NOTE, 2, 8, 20),
            form: Form::Quoted,
        },
        Message::BadName {
            file: ".agent-notebook/notes/Cart Total.md".to_owned(),
        },
        Message::DuplicateName {
            name: note.clone(),
            files: vec![
                NOTE.to_owned(),
                ".agent-notebook/archive/notes/note.cart-total.md".to_owned(),
            ],
        },
        Message::LocalReference {
            record: note.clone(),
            at: span(NOTE, 6, 5, 13),
            target: "note.my-draft".to_owned(),
        },
        Message::MissingField {
            record: note.clone(),
            file: NOTE.to_owned(),
            field: "author".to_owned(),
        },
        Message::BadValue {
            record: note.clone(),
            at: span(NOTE, 4, 10, 10),
            field: "created".to_owned(),
            value: "03.11.2026".to_owned(),
            form: Form::Date,
            values: Vec::new(),
            settings: None,
        },
        Message::BadValue {
            record: task.clone(),
            at: span(TASK, 9, 11, 6),
            field: "priority".to_owned(),
            value: "urgent".to_owned(),
            form: Form::OneOf,
            values: vec!["1".to_owned(), "2".to_owned(), "3".to_owned()],
            settings: Some(".agent-notebook/config.toml".to_owned()),
        },
        Message::UnknownField {
            record: task.clone(),
            at: span(TASK, 9, 1, 7),
            field: "priorty".to_owned(),
            near: Some("priority".to_owned()),
            settings: Some(".agent-notebook/config.toml".to_owned()),
        },
        Message::UnknownField {
            record: task.clone(),
            at: span(TASK, 3, 1, 6),
            field: "titel".to_owned(),
            near: Some("title".to_owned()),
            settings: Some(".agent-notebook/config.toml".to_owned()),
        },
        Message::UnknownField {
            record: task.clone(),
            at: span(TASK, 10, 1, 8),
            field: "estimate".to_owned(),
            near: None,
            settings: Some(".agent-notebook/config.toml".to_owned()),
        },
        Message::MisplacedField {
            record: note.clone(),
            at: span(NOTE, 5, 1, 6),
            field: "branch".to_owned(),
            record_type: Type::Note,
            declared_on: None,
        },
        Message::MisplacedField {
            record: note.clone(),
            at: span(NOTE, 5, 1, 8),
            field: "priority".to_owned(),
            record_type: Type::Note,
            declared_on: Some(vec!["task".to_owned()]),
        },
        Message::MissingRecord {
            record: decision.clone(),
            at: span(DECISION, 6, 7, 30),
            reference: Reference::Task,
            target: name("task.check-asks-git-for-renames"),
        },
        Message::MissingMention {
            record: note.clone(),
            at: span(NOTE, 7, 14, 17),
            target: name("note.order-ledger"),
        },
        Message::MissingLink {
            record: note.clone(),
            at: span(NOTE, 6, 5, 23),
            target: "docs/order-model.md".to_owned(),
        },
        Message::Cycle {
            record: task.clone(),
            at: span(TASK, 5, 7, 29),
            reference: Reference::Task,
            names: vec![task.clone(), name("task.price-every-item"), task.clone()],
        },
        Message::Superseded {
            record: name("decision.payment-fallback-order"),
            file: ".agent-notebook/decisions/decision.payment-fallback-order.md".to_owned(),
            by: name("decision.payment-falls-back-by-price"),
        },
        Message::SupersededTwice {
            record: name("decision.payment-falls-back-by-price"),
            at: span(
                ".agent-notebook/decisions/decision.payment-falls-back-by-price.md",
                6,
                13,
                28,
            ),
            target: name("decision.payment-fallback-order"),
            also: vec![span(
                ".agent-notebook/decisions/decision.payment-falls-back-by-latency.md",
                6,
                13,
                28,
            )],
        },
        Message::BadBinding {
            record: note.clone(),
            at: span(NOTE, 7, 5, 12),
            problem: BadBinding::NotABinding,
        },
        Message::BadBinding {
            record: note.clone(),
            at: span(NOTE, 7, 5, 15),
            problem: BadBinding::TrailingSlash {
                pattern: "src/cart/**".to_owned(),
            },
        },
        Message::BadBinding {
            record: note.clone(),
            at: span(NOTE, 7, 5, 30),
            problem: BadBinding::Url,
        },
        Message::RuleWithLines {
            record: rule.clone(),
            at: span(RULE, 7, 13, 30),
        },
        Message::NoChecksum {
            record: decision.clone(),
            at: span(DECISION, 8, 5, 29),
            path: "crates/anb/src/git.rs".to_owned(),
            lines: Lines::new(29, 35).unwrap(),
        },
        Message::Moved {
            record: rule.clone(),
            record_type: Type::Rule,
            at: span(RULE, 7, 5, 45),
            from: "src/orders/order-api.ts".to_owned(),
            places: vec![place(
                "src/orders/order-management.ts",
                0,
                0,
            )],
            more: 0,
            renamed: Some(renamed(
                "src/orders/order-management.ts",
            )),
        },
        Message::Moved {
            record: note.clone(),
            record_type: Type::Note,
            at: span(NOTE, 7, 5, 18),
            from: "src/cart/**".to_owned(),
            places: vec![place("src/billing/**", 0, 0)],
            more: 0,
            renamed: Some(renamed("src/billing/**")),
        },
        Message::Moved {
            record: decision.clone(),
            record_type: Type::Decision,
            at: span(DECISION, 8, 11, 29),
            from: "crates/anb/src/git.rs#L29-L35".to_owned(),
            places: vec![place("crates/anb/src/process.rs", 1, 7)],
            more: 0,
            renamed: None,
        },
        Message::Moved {
            record: decision.clone(),
            record_type: Type::Decision,
            at: span(DECISION, 8, 11, 29),
            from: "crates/anb/src/git.rs#L29-L35".to_owned(),
            places: vec![
                place("crates/anb/src/hook.rs", 10, 16),
                place("crates/anb/src/process.rs", 1, 7),
                place("crates/anb/src/setup.rs", 40, 46),
            ],
            more: 2,
            renamed: None,
        },
        Message::Modified {
            record: decision.clone(),
            record_type: Type::Decision,
            at: span(DECISION, 9, 15, 16),
            path: "crates/anb/src/git.rs".to_owned(),
            renamed: None,
            changes: Some(Changes {
                since: "9c41d2e".to_owned(),
                commits: vec![deadline_raised.clone()],
                count: 1,
            }),
        },
        Message::Modified {
            record: decision.clone(),
            record_type: Type::Decision,
            at: span(DECISION, 9, 15, 16),
            path: "crates/anb/src/process.rs".to_owned(),
            renamed: Some(Renamed {
                to: "crates/anb/src/process.rs".to_owned(),
                commit: commit("51c0e2a", "Alice Baker", "2026-12-05", "rename git.rs"),
                similarity: 64,
            }),
            changes: Some(Changes {
                since: "9c41d2e".to_owned(),
                commits: vec![
                    deadline_raised.clone(),
                    commit("51c0e2a", "Alice Baker", "2026-12-05", "rename git.rs"),
                    commit(
                        "3f1aa20",
                        "Bob Carter",
                        "2026-12-04",
                        "poll every millisecond",
                    ),
                ],
                count: 5,
            }),
        },
        Message::Modified {
            record: decision.clone(),
            record_type: Type::Decision,
            at: span(DECISION, 9, 15, 16),
            path: "crates/anb/src/git.rs".to_owned(),
            renamed: None,
            changes: None,
        },
        Message::Deleted {
            record: note.clone(),
            record_type: Type::Note,
            at: span(NOTE, 7, 5, 45),
            path: "src/shop/shop-constants.ts".to_owned(),
            pattern: false,
            removed_in: Some(commit(
                "7d02c1e",
                "Bob Carter",
                "2026-11-20",
                "drop the constants",
            )),
        },
        Message::Deleted {
            record: note.clone(),
            record_type: Type::Note,
            at: span(NOTE, 7, 5, 45),
            path: "src/shop/shop-constants.ts".to_owned(),
            pattern: false,
            removed_in: None,
        },
        Message::Deleted {
            record: rule.clone(),
            record_type: Type::Rule,
            at: span(RULE, 7, 5, 21),
            path: "src/shop/**".to_owned(),
            pattern: true,
            removed_in: None,
        },
        Message::RulesOverLimit {
            directory: ".agent-notebook/rules/".to_owned(),
            settings: ".agent-notebook/config.toml".to_owned(),
            size: 4212,
            limit: 4000,
            rules: 68,
        },
        Message::RulesOverLimit {
            directory: ".agent-notebook/rules/".to_owned(),
            settings: ".agent-notebook/config.toml".to_owned(),
            size: 4212,
            limit: 4000,
            rules: 1,
        },
        Message::SharedBranch {
            record: task.clone(),
            at: span(TASK, 7, 9, 22),
            other: name("task.price-every-item"),
            branch: "fix/abandoned-cart-discount".to_owned(),
        },
        Message::NoAuthor,
        Message::NoRecord {
            name: "decision.git-answers-in-one-seconds".to_owned(),
            nearest: vec![
                decision.clone(),
                name("decision.git-asks-for-renames"),
                name("note.git-history"),
            ],
        },
        Message::NameTaken {
            name: note.clone(),
            file: NOTE.to_owned(),
        },
        Message::Archived {
            name: name("decision.payment-fallback-order"),
            file: ".agent-notebook/archive/decisions/decision.payment-fallback-order.md".to_owned(),
        },
        Message::NotATask {
            name: note.clone(),
            record_type: Type::Note,
        },
        Message::NoPaths,
        Message::UndeclaredField {
            field: "priority".to_owned(),
            record_type: Type::Task,
            declared: vec!["blocked-by".to_owned(), "hold".to_owned()],
            settings: ".agent-notebook/config.toml".to_owned(),
        },
        Message::UndeclaredField {
            field: "priority".to_owned(),
            record_type: Type::Note,
            declared: Vec::new(),
            settings: "~/.agent-notebook/config.toml".to_owned(),
        },
        Message::NoPath {
            path: "src/constants.ts".to_owned(),
        },
        Message::NoMatch {
            pattern: "src/shop/**".to_owned(),
        },
        Message::Outside {
            path: "../elsewhere.rs".to_owned(),
            notebook: None,
        },
        Message::Outside {
            path: ".agent-notebook/config.toml".to_owned(),
            notebook: Some(".agent-notebook/".to_owned()),
        },
        Message::BadRange {
            path: "crates/anb/src/git.rs".to_owned(),
            lines_in_file: 122,
            lines: Lines::new(120, 125).unwrap(),
        },
        Message::BlankRange {
            path: "src/lib.rs".to_owned(),
            lines: Lines::new(4, 6).unwrap(),
        },
        Message::AmbiguousLines {
            path: "src/lib.rs".to_owned(),
            lines: Lines::new(1, 1).unwrap(),
            count: 2,
        },
        Message::NotText {
            path: "assets/logo.png".to_owned(),
        },
        Message::LinesOnRule {
            binding: "crates/anb/src/git.rs#L29-L35".to_owned(),
        },
        Message::AmbiguousBinding {
            record: decision.clone(),
            path: "crates/anb/src/git.rs".to_owned(),
            bindings: vec![
                "crates/anb/src/git.rs#L29-L35".to_owned(),
                "crates/anb/src/git.rs#L40-L41".to_owned(),
            ],
            failing: true,
        },
        Message::AmbiguousBinding {
            record: decision.clone(),
            path: "crates/anb/src/git.rs".to_owned(),
            bindings: vec![
                "crates/anb/src/git.rs#L29-L35".to_owned(),
                "crates/anb/src/git.rs#L40-L41".to_owned(),
            ],
            failing: false,
        },
        Message::NoBinding {
            record: decision.clone(),
            binding: "crates/anb/src/lib.rs".to_owned(),
            bindings: vec!["crates/anb/src/git.rs#L29-L35".to_owned()],
        },
        Message::NotABinding {
            binding: "https://github.com/rust-lang/cargo/blob/master/Cargo.toml".to_owned(),
            problem: BadBinding::Url,
        },
        Message::NotABinding {
            binding: "crates/anb/src/git.rs#Lx".to_owned(),
            problem: BadBinding::NotABinding,
        },
        Message::NoSlug {
            text: "???".to_owned(),
        },
        Message::BadTag {
            tag: "billing,cart".to_owned(),
        },
        Message::NoTask,
        Message::TasksOnBranch {
            branch: "fix/cart".to_owned(),
            tasks: vec![task.clone(), name("task.price-rounding")],
        },
        Message::AmbiguousTask {
            text: "stock warning".to_owned(),
            tasks: vec![
                Titled {
                    name: name("task.low-stock-warning-follows-the-current-stock"),
                    title: "The low stock warning follows the current stock alone".to_owned(),
                },
                Titled {
                    name: name("task.stock-warning-email-per-warehouse"),
                    title: "The stock warning email is sent per warehouse".to_owned(),
                },
            ],
        },
        Message::ClosedTask {
            name: task.clone(),
            file: ".agent-notebook/archive/tasks/task.abandoned-cart-loses-discount.md".to_owned(),
        },
        Message::NotArchived {
            name: rule.clone(),
            file: RULE.to_owned(),
        },
        Message::NoOutcome,
        Message::CommittedReferrers {
            name: name("decision.search-vendor-shortlist"),
            referrers: vec![
                Referrer {
                    record: name("task.choose-a-search-vendor"),
                    reference: Reference::Link,
                },
                Referrer {
                    record: name("decision.search-index-is-rebuilt-nightly"),
                    reference: Reference::Mention,
                },
            ],
        },
        Message::LocalTargets {
            name: name("note.vendor-quote-for-search"),
            targets: vec![name("task.compare-search-vendors")],
        },
        Message::LocalTargets {
            name: name("note.vendor-quote-for-search"),
            targets: vec![
                name("task.compare-search-vendors"),
                name("note.vendor-contacts"),
            ],
        },
        Message::LocalPath {
            name: name("note.vendor-quote-for-search"),
            path: ".agent-notebook/local/files/task.compare-search-vendors/quote.pdf".to_owned(),
        },
        Message::BoundToPaths {
            name: name("decision.prices-follow-the-supplier"),
            paths: vec!["src/cart/cart-total.ts".to_owned()],
        },
        Message::TargetsLeftBehind {
            name: name("decision.emails-are-in-english"),
            targets: vec![name("task.translate-the-emails")],
            global: false,
        },
        Message::TargetsLeftBehind {
            name: name("decision.emails-are-in-english"),
            targets: vec![
                name("note.email-style"),
                name("decision.emails-in-any-language"),
            ],
            global: true,
        },
        Message::ReferrersLeftBehind {
            name: name("decision.emails-are-in-english"),
            referrers: vec![Referrer {
                record: name("task.translate-the-emails"),
                reference: Reference::Task,
            }],
            global: false,
        },
        Message::ReferrersLeftBehind {
            name: name("decision.emails-are-in-english"),
            referrers: vec![
                Referrer {
                    record: name("note.email-style"),
                    reference: Reference::Link,
                },
                Referrer {
                    record: name("decision.emails-in-any-language"),
                    reference: Reference::Supersedes,
                },
            ],
            global: true,
        },
        Message::NameInDestination {
            name: name("decision.emails-are-in-english"),
            file: "~/.agent-notebook/archive/decisions/decision.emails-are-in-english.md"
                .to_owned(),
        },
    ]
}

/// A sample of every reply, and of what `show` and `list` print.
fn replies() -> String {
    let decision = name("decision.git-answers-in-one-second");
    let mut replies = vec![
        Reply::Wrote {
            directory: ".claude/skills/anb".to_owned(),
        },
        Reply::Installed {
            version: version("0.12.0"),
            path: "/Users/alice/.nvm/versions/node/v24.22.1/bin/anb".to_owned(),
            next: None,
        },
        Reply::Installed {
            version: version("0.12.0"),
            path: "/Users/alice/.nvm/versions/node/v24.22.1/bin/anb".to_owned(),
            next: Some(
                ["anb", "add", "note", "Retries reuse the invoice key"]
                    .map(str::to_owned)
                    .to_vec(),
            ),
        },
        Reply::Unchanged {
            version: version("0.12.0"),
            required: Some(version("0.12.0")),
        },
        Reply::Unchanged {
            version: version("0.12.0"),
            required: None,
        },
        Reply::Added {
            record: decision.clone(),
            record_type: Type::Decision,
            file: DECISION.to_owned(),
            author: "Alice Baker".to_owned(),
            author_from: AuthorSource::GitUserName,
            task: Some(name("task.check-asks-git-for-renames")),
            bindings: vec![Written {
                path: "crates/anb/src/git.rs#L29-L35".to_owned(),
                checksum: Some("0e574e0c0e6a14d3".parse().unwrap()),
            }],
            archived: Some(name("decision.git-waits-for-ever")),
            empty_body: false,
        },
        Reply::Added {
            record: name("note.built-by-the-pipeline"),
            record_type: Type::Note,
            file: ".agent-notebook/notes/note.built-by-the-pipeline.md".to_owned(),
            author: "Release Pipeline".to_owned(),
            author_from: AuthorSource::AnbAuthor,
            task: None,
            bindings: vec![Written {
                path: "src/cart/**".to_owned(),
                checksum: None,
            }],
            archived: None,
            empty_body: false,
        },
        Reply::Added {
            record: name("rule.a-cart-is-priced-once"),
            record_type: Type::Rule,
            file: ".agent-notebook/rules/rule.a-cart-is-priced-once.md".to_owned(),
            author: "Alice Baker".to_owned(),
            author_from: AuthorSource::GitUserName,
            task: None,
            bindings: Vec::new(),
            archived: None,
            empty_body: true,
        },
        Reply::Bound {
            record: decision.clone(),
            binding: Written {
                path: "crates/anb/src/git.rs#L29-L35".to_owned(),
                checksum: Some("0ac859eabf68986d".parse().unwrap()),
            },
            replaced: Some(Replaced::Checksum("0e574e0c0e6a14d3".parse().unwrap())),
        },
        Reply::Bound {
            record: decision.clone(),
            binding: Written {
                path: "crates/anb/src/process.rs#L29-L35".to_owned(),
                checksum: Some("0ac859eabf68986d".parse().unwrap()),
            },
            replaced: Some(Replaced::Path("crates/anb/src/git.rs#L29-L35".to_owned())),
        },
        Reply::Removed {
            record: decision.clone(),
            binding: "crates/anb/src/git.rs#L29-L35".to_owned(),
        },
        Reply::Started {
            record: name("task.low-stock-warning-follows-the-current-stock"),
            file: ".agent-notebook/tasks/task.low-stock-warning-follows-the-current-stock.md"
                .to_owned(),
            assignee: Some("Bob Carter".to_owned()),
            branch: Some("fix/low-stock-warning-for-every-warehouse".to_owned()),
            branch_written: true,
            next_step: Some(NextStep {
                position: 3,
                count: 3,
                text: "the order view keeps the summed total, and its test says so".to_owned(),
            }),
        },
        Reply::Started {
            record: name("task.price-every-item"),
            file: ".agent-notebook/tasks/task.price-every-item.md".to_owned(),
            assignee: Some("Alice Baker".to_owned()),
            branch: Some("fix/cart".to_owned()),
            branch_written: false,
            next_step: None,
        },
        Reply::Logged {
            record: name("task.low-stock-warning-follows-the-current-stock"),
            entry: Entry {
                date: "2026-12-03".to_owned(),
                author: "Bob Carter".to_owned(),
                agent: Some("claude-code".to_owned()),
                text: "The order view keeps the summed total; its test states it.".to_owned(),
            },
        },
        Reply::Logged {
            record: name("task.price-every-item"),
            entry: Entry {
                date: "2026-12-04".to_owned(),
                author: "Alice Baker".to_owned(),
                agent: None,
                text: "Two findings:\nthe cart double counts\nthe cache hides it".to_owned(),
            },
        },
        Reply::Closed {
            record: name("task.low-stock-warning-follows-the-current-stock"),
            file:
                ".agent-notebook/archive/tasks/task.low-stock-warning-follows-the-current-stock.md"
                    .to_owned(),
            kept: vec![name("decision.stock-notification-is-per-warehouse")],
            archived: vec![name("note.stock-research")],
            files: Some(WorkingFiles {
                directory:
                    ".agent-notebook/local/files/task.low-stock-warning-follows-the-current-stock"
                        .to_owned(),
                count: 3,
                bytes: 48_213,
            }),
            unchecked: 1,
        },
        Reply::Closed {
            record: name("task.price-every-item"),
            file: ".agent-notebook/archive/tasks/task.price-every-item.md".to_owned(),
            kept: Vec::new(),
            archived: Vec::new(),
            files: None,
            unchecked: 2,
        },
        Reply::Archived {
            record: name("decision.invoice-origins"),
            file: ".agent-notebook/archive/decisions/decision.invoice-origins.md".to_owned(),
            referrers: vec![name("decision.order-delete-keeps-invoices")],
        },
        Reply::Archived {
            record: name("decision.payment-fallback-order"),
            file: ".agent-notebook/archive/decisions/decision.payment-fallback-order.md".to_owned(),
            referrers: vec![decision.clone(), name("note.cart-total")],
        },
        Reply::Restored {
            record: name("decision.invoice-origins"),
            file: ".agent-notebook/decisions/decision.invoice-origins.md".to_owned(),
        },
        Reply::Moved {
            record: name("note.vendor-quote-for-search"),
            from: ".agent-notebook/local/notes/note.vendor-quote-for-search.md".to_owned(),
            to: ".agent-notebook/notes/note.vendor-quote-for-search.md".to_owned(),
            git: GitChange::NewFile,
        },
        Reply::Moved {
            record: name("decision.search-vendor-shortlist"),
            from: ".agent-notebook/decisions/decision.search-vendor-shortlist.md".to_owned(),
            to: ".agent-notebook/local/decisions/decision.search-vendor-shortlist.md".to_owned(),
            git: GitChange::DeletedFile,
        },
        Reply::SetUp {
            found: Vec::new(),
            found_nothing: false,
            files: vec![
                SetupFile {
                    file: "~/.agent-notebook/config.toml".to_owned(),
                    action: SetupAction::Wrote,
                    target: None,
                    facts: vec![SetupFact::Setting {
                        key: "claude-config-dir".to_owned(),
                        value: "\"~/.claude-shop\"".to_owned(),
                    }],
                },
                SetupFile {
                    file: "~/.claude/rules/agent-notebook".to_owned(),
                    action: SetupAction::Removed,
                    target: None,
                    facts: Vec::new(),
                },
                SetupFile {
                    file: "~/.claude-shop/rules/agent-notebook".to_owned(),
                    action: SetupAction::Linked,
                    target: Some("~/.agent-notebook/rules".to_owned()),
                    facts: vec![
                        SetupFact::NoRules { personal: false },
                        SetupFact::ConfigDirVariable {
                            value: "/home/alice/.claude-work".to_owned(),
                        },
                    ],
                },
            ],
            check: false,
        },
        Reply::SetUp {
            found: vec![".claude/".to_owned()],
            found_nothing: false,
            files: vec![SetupFile {
                file: "~/.claude/rules/agent-notebook".to_owned(),
                action: SetupAction::Skipped,
                target: None,
                facts: vec![SetupFact::NotClaudeConfigDir {
                    directory: "~/.claude".to_owned(),
                    failure: ConfigDirFailure::Missing,
                }],
            }],
            check: false,
        },
        Reply::SetUp {
            found: Vec::new(),
            found_nothing: false,
            files: vec![
                SetupFile {
                    file: ".claude/settings.json".to_owned(),
                    action: SetupAction::Removed,
                    target: None,
                    facts: vec![SetupFact::OnlyHookEntries {
                        events: vec!["SessionStart".to_owned(), "PreToolUse".to_owned()],
                    }],
                },
                SetupFile {
                    file: ".codex/hooks.json".to_owned(),
                    action: SetupAction::Removed,
                    target: None,
                    facts: vec![SetupFact::OnlyHookEntries {
                        events: vec!["SessionStart".to_owned()],
                    }],
                },
                SetupFile {
                    file: ".git/info/exclude".to_owned(),
                    action: SetupAction::Removed,
                    target: None,
                    facts: vec![SetupFact::Line {
                        line: "/.claude/rules/agent-notebook-local".to_owned(),
                    }],
                },
            ],
            check: false,
        },
        Reply::SetUp {
            found: Vec::new(),
            found_nothing: false,
            files: vec![SetupFile {
                file: ".claude/rules/agent-notebook".to_owned(),
                action: SetupAction::Linked,
                target: Some("../../.agent-notebook/rules".to_owned()),
                facts: vec![SetupFact::RulesWithoutPaths {
                    count: 1,
                    characters: 119,
                    home: false,
                }],
            }],
            check: true,
        },
        Reply::Moved {
            record: name("decision.emails-are-in-english"),
            from: ".agent-notebook/local/decisions/decision.emails-are-in-english.md".to_owned(),
            to: "~/.agent-notebook/decisions/decision.emails-are-in-english.md".to_owned(),
            git: GitChange::Nothing,
        },
    ];
    replies.extend(migrations());
    let mut out = Vec::new();
    report::replies(&replies, false, false, &mut out).unwrap();
    report::status_line(&catalog::blocking(), false, &mut out).unwrap();
    report::status_line(&catalog::running(&npm_install("0.12.0")), false, &mut out).unwrap();
    let view = View {
        name: name("decision.order-delete-keeps-invoices"),
        record_type: Type::Rule,
        place: Place::Shared,
        file: RULE.to_owned(),
        bindings: vec![
            BindingStatus {
                path: "src/orders/order-api.ts".to_owned(),
                status: "moved".to_owned(),
                to: vec!["src/orders/order-management.ts".to_owned()],
            },
            BindingStatus {
                path: "src/orders/**".to_owned(),
                status: "unchanged".to_owned(),
                to: Vec::new(),
            },
            BindingStatus {
                path: "crates/anb/src/git.rs#L29-L35".to_owned(),
                status: "modified".to_owned(),
                to: Vec::new(),
            },
        ],
        links_to: vec![
            Link {
                record: name("decision.invoice-origins"),
                place: Some(Place::Archive),
            },
            Link {
                record: name("note.my-draft"),
                place: Some(Place::Local),
            },
            Link {
                record: name("note.gone"),
                place: None,
            },
        ],
        superseded_by: vec![Referral {
            record: name("decision.order-delete-removes-everywhere"),
            place: Place::Shared,
            reference: Reference::Supersedes,
        }],
        named_by: vec![Referral {
            record: name("decision.refund-removes-confirmed-orders"),
            place: Place::Archive,
            reference: Reference::Mention,
        }],
        records: Vec::new(),
        files: vec![WorkingFile {
            path: ".agent-notebook/local/files/task.price-every-item/stock-research.md".to_owned(),
            size: 12_345,
        }],
        text: "---\ntitle: A deleted order leaves the invoices already sent as they were\n---\n"
            .to_owned(),
    };
    report::show(&view, false, &mut out).unwrap();
    let mut text = String::from_utf8(out).unwrap();
    for line in [
        catalog::listed_record(
            &decision,
            "A git call that does not answer in one second is abandoned",
            Place::Shared,
        ),
        catalog::listed_record(
            &name("task.stock-warning-email"),
            "The stock warning email is sent per warehouse",
            Place::Archive,
        ),
        catalog::listed_count(1, 0, Some(Type::Rule)),
        catalog::listed_count(3, 1_204, None),
        catalog::listed_count(0, 0, Some(Type::Task)),
    ] {
        let _ = writeln!(text, "{line}");
    }
    text
}

/// A migration of a notebook of 93 records, the global notebook's
/// migration and its dry run, and a dry run of two records with every
/// change a field can undergo.
#[allow(clippy::too_many_lines)]
fn migrations() -> Vec<Reply> {
    let counted = [
        (Place::Shared, Type::Task, 12),
        (Place::Shared, Type::Rule, 6),
        (Place::Shared, Type::Decision, 9),
        (Place::Shared, Type::Note, 7),
        (Place::Archive, Type::Task, 40),
        (Place::Archive, Type::Rule, 2),
        (Place::Archive, Type::Decision, 14),
        (Place::Archive, Type::Note, 3),
    ];
    let mut records = Vec::new();
    for (place, record_type, count) in counted {
        for index in 0..count {
            records.push(Rewrite {
                record: name(&format!("{}.record-{index}", record_type.word())),
                record_type,
                place,
                from: String::new(),
                to: String::new(),
                changes: Vec::new(),
            });
        }
    }
    let migrated = Reply::Migrated {
        notebook: ".agent-notebook".to_owned(),
        copy: None,
        records,
        settings: ".agent-notebook/config.toml".to_owned(),
        min_version: Some(Version::new(0, 12, 0)),
        fields: ["priority", "blocked-by", "to", "reason", "hold", "closed"]
            .map(str::to_owned)
            .to_vec(),
        removed: vec![".agent-notebook/.lock".to_owned()],
        directories: Vec::new(),
        files: Vec::new(),
        parts: vec![
            SetupFile {
                file: ".claude/settings.json".to_owned(),
                action: SetupAction::Wrote,
                target: None,
                facts: vec![
                    SetupFact::HookEntries {
                        events: vec!["SessionStart".to_owned(), "PreToolUse".to_owned()],
                    },
                    SetupFact::EarlierEntryReplaced {
                        command: "anb hook".to_owned(),
                        events: vec!["SessionStart".to_owned()],
                    },
                ],
            },
            SetupFile {
                file: "CLAUDE.md".to_owned(),
                action: SetupAction::Wrote,
                target: None,
                facts: vec![SetupFact::Block, SetupFact::EarlierLineRemoved],
            },
        ],
        dry_run: false,
    };
    let dropped = |field: &str, value: &str| FieldChange::Dropped {
        field: field.to_owned(),
        value: value.to_owned(),
    };
    let global = Reply::Migrated {
        notebook: "~/.agent-notebook".to_owned(),
        copy: Some("~/.agent-notebook.format-1".to_owned()),
        records: Vec::new(),
        settings: "~/.agent-notebook/config.toml".to_owned(),
        min_version: None,
        fields: Vec::new(),
        removed: Vec::new(),
        directories: Vec::new(),
        files: Vec::new(),
        parts: Vec::new(),
        dry_run: false,
    };
    let global_planned = Reply::Migrated {
        notebook: "~/.agent-notebook".to_owned(),
        copy: Some("~/.agent-notebook.format-1".to_owned()),
        records: Vec::new(),
        settings: "~/.agent-notebook/config.toml".to_owned(),
        min_version: None,
        fields: Vec::new(),
        removed: Vec::new(),
        directories: Vec::new(),
        files: Vec::new(),
        parts: Vec::new(),
        dry_run: true,
    };
    let planned = Reply::Migrated {
        notebook: ".agent-notebook".to_owned(),
        copy: None,
        records: vec![
            Rewrite {
                record: name("decision.order-delete-keeps-invoices"),
                record_type: Type::Rule,
                place: Place::Shared,
                from: ".agent-notebook/decisions/decision.order-delete-keeps-invoices.md"
                    .to_owned(),
                to: RULE.to_owned(),
                changes: vec![
                    dropped("id", "decision.order-delete-keeps-invoices"),
                    dropped("type", "decision"),
                    dropped("state", "active"),
                    dropped("kind", "rule"),
                    FieldChange::Renamed {
                        field: "by".to_owned(),
                        to: "author".to_owned(),
                    },
                    FieldChange::Bound {
                        field: "link".to_owned(),
                        binding: "src/orders/**".to_owned(),
                    },
                    FieldChange::Linked {
                        field: "link".to_owned(),
                        target: "https://tracker.example.com/shop/issues/2".to_owned(),
                    },
                ],
            },
            Rewrite {
                record: name("question.who-pays-for-retries"),
                record_type: Type::Note,
                place: Place::Shared,
                from: ".agent-notebook/notes/question.who-pays-for-retries.md".to_owned(),
                to: ".agent-notebook/notes/question.who-pays-for-retries.md".to_owned(),
                changes: vec![FieldChange::Tagged {
                    field: "type".to_owned(),
                    tag: "question".to_owned(),
                }],
            },
        ],
        settings: ".agent-notebook/config.toml".to_owned(),
        min_version: Some(Version::new(0, 12, 0)),
        fields: vec!["priority".to_owned()],
        removed: vec![
            ".agent-notebook/.lock".to_owned(),
            ".agent-notebook/.sessions.tmp/0952.json".to_owned(),
        ],
        directories: vec![
            ".agent-notebook/.sessions.tmp".to_owned(),
            ".agent-notebook/decisions".to_owned(),
        ],
        files: vec![
            FileText {
                path: ".agent-notebook/config".to_owned(),
                text: "format: 2\n".to_owned(),
            },
            FileText {
                path: ".agent-notebook/.gitignore".to_owned(),
                text: "local/\n".to_owned(),
            },
        ],
        parts: vec![
            SetupFile {
                file: ".codex/hooks.json".to_owned(),
                action: SetupAction::Wrote,
                target: None,
                facts: vec![
                    SetupFact::HookEntries {
                        events: vec!["SessionStart".to_owned(), "PreToolUse".to_owned()],
                    },
                    SetupFact::EarlierEntryReplaced {
                        command: "anb hook".to_owned(),
                        events: vec!["SessionStart".to_owned()],
                    },
                ],
            },
            SetupFile {
                file: "AGENTS.md".to_owned(),
                action: SetupAction::Wrote,
                target: None,
                facts: vec![SetupFact::Block, SetupFact::EarlierLineRemoved],
            },
        ],
        dry_run: true,
    };
    vec![migrated, global, global_planned, planned]
}

/// Twelve record lines, each long enough for any span of the samples.
fn record_lines() -> String {
    let mut text = String::new();
    for line in 1..=12 {
        let _ = writeln!(
            text,
            "line {line:02} of the record, long enough to underline any part of it that a sample names"
        );
    }
    text
}

fn rendered(report: &Report, format: Format) -> String {
    let mut out = Vec::new();
    report::write(report, format, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

/// Every help text of the command line, one per line.
fn helps() -> String {
    [
        catalog::ABOUT,
        catalog::CHECK_ABOUT,
        catalog::FIX_HELP,
        catalog::OUTPUT_FORMAT_HELP,
        catalog::OUTPUT_FILE_HELP,
        catalog::ADD_ABOUT,
        catalog::TYPE_HELP,
        catalog::TITLE_HELP,
        catalog::BODY_HELP,
        catalog::BODY_FILE_HELP,
        catalog::PATH_HELP,
        catalog::LINK_HELP,
        catalog::TAG_HELP,
        catalog::FIELD_HELP,
        catalog::FIELD_FORM,
        catalog::TASK_HELP,
        catalog::NO_TASK_HELP,
        catalog::SUPERSEDES_HELP,
        catalog::ASSIGNEE_HELP,
        catalog::NAME_HELP,
        catalog::AGENT_HELP,
        catalog::LOCAL_HELP,
        catalog::GLOBAL_HELP,
        catalog::JSON_HELP,
        catalog::BIND_ABOUT,
        catalog::RECORD_HELP,
        catalog::BINDINGS_HELP,
        catalog::REPLACE_HELP,
        catalog::REMOVE_HELP,
        catalog::SHOW_ABOUT,
        catalog::SHOW_GLOBAL_HELP,
        catalog::LIST_ABOUT,
        catalog::LIST_TEXT_HELP,
        catalog::LIST_TAG_HELP,
        catalog::LIST_AUTHOR_HELP,
        catalog::LIST_ASSIGNEE_HELP,
        catalog::LIST_PATH_HELP,
        catalog::LIST_TASK_HELP,
        catalog::LIST_FIELD_HELP,
        catalog::ARCHIVE_HELP,
        catalog::LIST_LOCAL_HELP,
        catalog::LIST_GLOBAL_HELP,
        catalog::LIMIT_HELP,
        catalog::START_ABOUT,
        catalog::START_TASK_HELP,
        catalog::LOG_ABOUT,
        catalog::LOG_TEXT_HELP,
        catalog::LOG_TASK_HELP,
        catalog::CLOSE_ABOUT,
        catalog::CLOSE_TASK_HELP,
        catalog::OUTCOME_HELP,
        catalog::WITH_RECORDS_HELP,
        catalog::KEEP_RECORDS_HELP,
        catalog::ARCHIVE_ABOUT,
        catalog::RESTORE_ABOUT,
        catalog::NAMES_HELP,
        catalog::NOTEBOOK_HELP,
        catalog::MOVE_ABOUT,
        catalog::MOVE_NAMES_HELP,
        catalog::MOVE_SHARED_HELP,
        catalog::MOVE_LOCAL_HELP,
        catalog::MOVE_GLOBAL_HELP,
        catalog::CONTEXT_ABOUT,
        catalog::CONTEXT_PATHS_HELP,
        catalog::CONTEXT_PROMPT_HELP,
        catalog::HOOK_ABOUT,
        catalog::HOOK_AGENT_HELP,
        catalog::MIGRATE_ABOUT,
        catalog::MIGRATE_GLOBAL_HELP,
        catalog::DRY_RUN_HELP,
        catalog::SKILL_ABOUT,
        catalog::SKILL_DIRECTORY_HELP,
        catalog::SKILL_CHECK_HELP,
        catalog::SKILL_COMMANDS_INTRO,
        catalog::SKILL_MESSAGES_INTRO,
        catalog::SKILL_CONTENTS,
        catalog::SKILL_OPTION,
        catalog::SKILL_GLOBAL_OPTIONS,
        catalog::SKILL_MEANING,
        catalog::SKILL_ONE_REPLY,
        catalog::SKILL_DIAGNOSTICS,
        catalog::SKILL_DIAGNOSTICS_INTRO,
        catalog::SKILL_REFUSALS,
        catalog::SKILL_REFUSALS_INTRO,
    ]
    .join("\n")
}

/// The texts a check prints for CI beside its diagnostics: the note for a
/// history question that failed, and the title of GitHub's group of
/// annotations.
fn ci_texts() -> String {
    [
        catalog::HISTORY_FAILED.to_owned(),
        catalog::annotations(1),
        catalog::annotations(12),
    ]
    .join("\n")
}

/// The details the filesystem adapter gives a storage error it raises itself.
fn storage_details() -> String {
    [
        catalog::SYMLINK_NOT_A_RECORD,
        catalog::SYMLINK_NOT_A_DIRECTORY,
        catalog::SYMLINK_NOT_PRIVATE,
        catalog::PRIVATE_IGNORE_FILE,
    ]
    .join("\n")
}

/// Every text of the setup wizard: its questions and options, the two
/// notes and the closing command.
fn wizard_texts() -> String {
    use anb::setup::{self, Agent, Forge, Level, Options};
    use anb_core::write::{SetupAction, SetupFact, SetupFile};
    let file = |file: &str, action, facts| SetupFile {
        file: file.to_owned(),
        action,
        target: None,
        facts,
    };
    let files = [
        file(".agent-notebook/config.toml", SetupAction::Wrote, vec![]),
        file(
            ".claude/settings.json",
            SetupAction::Wrote,
            vec![SetupFact::HookEntries {
                events: vec!["SessionStart".to_owned(), "UserPromptSubmit".to_owned()],
            }],
        ),
        file("AGENTS.md", SetupAction::Wrote, vec![SetupFact::Block]),
        file("CLAUDE.md", SetupAction::Unchanged, vec![]),
        file(".codex/hooks.json", SetupAction::Removed, vec![]),
    ];
    let nowhere = setup::found(&setup::Site {
        repository: "/nonexistent".into(),
        notebook: "/nonexistent/.agent-notebook".into(),
        name: ".agent-notebook".to_owned(),
        home: None,
        claude_config_dir: None,
    });
    let plan = setup::plan(
        &nowhere,
        Options {
            agents: Some(vec![Agent::ClaudeCode, Agent::Pi]),
            level: Some(Level::Session),
            forges: Some(vec![Forge::Gitlab]),
            git_hook: true,
            ..Options::default()
        },
    );
    let mut lines = vec![
        catalog::WIZARD_TITLE.to_owned(),
        catalog::WIZARD_FOUND.to_owned(),
        catalog::found_note(&nowhere),
        catalog::WIZARD_AGENTS.to_owned(),
    ];
    for agent in Agent::ALL {
        let (label, hint) = catalog::agent_option(agent);
        lines.push(format!("{label} ({hint})"));
    }
    lines.extend(
        [
            catalog::WIZARD_LEVEL,
            catalog::WIZARD_LEVEL_FULL,
            catalog::WIZARD_LEVEL_SESSION,
            catalog::WIZARD_CHECK,
            catalog::forge_name(Forge::Github),
            catalog::forge_name(Forge::Gitlab),
            catalog::WIZARD_GIT_HOOK,
            catalog::WIZARD_WRITES,
        ]
        .map(str::to_owned),
    );
    lines.push(catalog::writes_note(&files));
    lines.extend([catalog::WIZARD_WRITE, catalog::WIZARD_CANCELLED].map(str::to_owned));
    lines.push(catalog::setup_command(&plan));
    let offer = requirement(Some(npm_install("0.12.0")));
    lines.extend([
        catalog::offer_question(&offer),
        format!(
            "{} ({})",
            catalog::OFFER_INSTALL,
            catalog::offer_hint(&npm_install("0.12.0"))
        ),
        catalog::OFFER_DECLINE.to_owned(),
    ]);
    lines.join("\n")
}

/// `count` missing links, among them with `global` the one to the global
/// notebook's rules: the session's configuration directory, and the one
/// setup links into when it is another.
fn missing(count: usize, global: Option<(&str, Option<&str>)>) -> catalog::MissingLinks {
    catalog::MissingLinks {
        count,
        global: global.map(
            |(config_dir, setup_config_dir)| catalog::MissingGlobalLink {
                config_dir: config_dir.to_owned(),
                setup_config_dir: setup_config_dir.map(str::to_owned),
            },
        ),
    }
}

/// Every session text: the session start in each of its forms, the first
/// touch with every fact a binding can bring, and the prompt's lines.
#[allow(clippy::too_many_lines)]
fn session_texts() -> String {
    let entry = |date: &str, text: &str| Entry {
        date: date.to_owned(),
        author: "Bob Carter".to_owned(),
        agent: Some("claude-code".to_owned()),
        text: text.to_owned(),
    };
    let task = Task {
        name: name("task.abandoned-cart-loses-discount"),
        title: "An abandoned cart loses its discount".to_owned(),
        file: TASK.to_owned(),
        assignee: Some("Bob Carter".to_owned()),
        next_step: Some(NextStep {
            position: 2,
            count: 3,
            text: "price the abandoned cart".to_owned(),
        }),
        log: vec![
            entry("2026-11-11", "Reproduced on main."),
            entry(
                "2026-11-12",
                "The discount ends before the cart.\nThe fix is in review.",
            ),
        ],
    };
    let many_rules = Session {
        task: SessionTask::None,
        rules: (1..=8)
            .map(|rule| format!("Rule {rule} of the repository, which states what it asks"))
            .collect(),
        local: Vec::new(),
        global: Vec::new(),
        older_format: Vec::new(),
        errors: Some(1),
    };
    let started = Session {
        task: SessionTask::One(Box::new(task)),
        rules: vec!["Do not ship an order until its payment is confirmed".to_owned()],
        local: Vec::new(),
        global: vec!["Never refund without a receipt".to_owned()],
        older_format: Vec::new(),
        errors: Some(2),
    };
    let several = Session {
        task: SessionTask::Several {
            branch: "fix/shipping".to_owned(),
            tasks: vec![
                name("task.abandoned-cart-loses-discount"),
                name("task.price-every-item"),
                name("task.price-shipping"),
            ],
        },
        rules: Vec::new(),
        local: Vec::new(),
        global: Vec::new(),
        older_format: Vec::new(),
        errors: Some(1),
    };
    let beside_older_global = Session {
        task: SessionTask::None,
        rules: vec!["Do not ship an order until its payment is confirmed".to_owned()],
        local: Vec::new(),
        global: Vec::new(),
        older_format: vec!["~/.agent-notebook".to_owned()],
        errors: Some(1),
    };
    let bound =
        |record: &str, record_type: Type, file: &str, status: context::BindingStatus| BoundRecord {
            name: name(record),
            title: "A git call that does not answer in one second is abandoned".to_owned(),
            record_type,
            file: file.to_owned(),
            status,
        };
    let touched = Touch {
        path: "crates/anb/src/git.rs".to_owned(),
        records: vec![
            bound(
                "decision.git-answers-in-one-second",
                Type::Rule,
                RULE,
                context::BindingStatus::Unchanged,
            ),
            bound(
                "decision.git-answers-in-one-second",
                Type::Decision,
                DECISION,
                context::BindingStatus::Modified,
            ),
            bound(
                "decision.git-answers-in-one-second",
                Type::Decision,
                DECISION,
                context::BindingStatus::Moved,
            ),
            bound(
                "decision.git-answers-in-one-second",
                Type::Decision,
                DECISION,
                context::BindingStatus::Deleted,
            ),
        ],
        notes: 2,
    };
    let one = Touch {
        path: "crates/anb/src/git.rs".to_owned(),
        records: vec![bound(
            "decision.git-answers-in-one-second",
            Type::Decision,
            DECISION,
            context::BindingStatus::Unchanged,
        )],
        notes: 1,
    };
    let notes_only = Touch {
        path: "crates/anb/src/git.rs".to_owned(),
        records: Vec::new(),
        notes: 1,
    };
    let matched = |record: &str| Titled {
        name: name(record),
        title: "A git call that does not answer in one second is abandoned".to_owned(),
    };
    [
        catalog::session_start(&started, ".agent-notebook", None),
        catalog::session_start(
            &started,
            ".agent-notebook",
            Some(&requirement(Some(npm_install("0.12.0")))),
        ),
        catalog::session_start(&several, ".agent-notebook", Some(&requirement(None))),
        vec![catalog::notice(&requirement(None))],
        catalog::first_touch(&touched),
        catalog::first_touch(&one),
        catalog::first_touch(&notes_only),
        catalog::prompt(&[matched("decision.git-answers-in-one-second")]),
        catalog::prompt(&[
            matched("decision.git-answers-in-one-second"),
            matched("decision.git-answers-in-five-seconds"),
        ]),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(1, None),
            None,
            &[],
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(2, None),
            None,
            &[],
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(1, Some(("~/tools/claude", None))),
            None,
            &[],
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(1, Some(("~/tools/claude", Some("~/.claude")))),
            None,
            &[],
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(2, Some(("~/tools/claude", Some("~/.claude")))),
            None,
            &[],
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(3, Some(("~/tools/claude", Some("~/.claude")))),
            None,
            &[],
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(0, None),
            None,
            &[],
            600,
        ),
        catalog::hook_session_start(
            &many_rules,
            ".agent-notebook",
            &missing(0, None),
            None,
            &[],
            400,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(0, None),
            None,
            &catalog::git_failed_lines(Some("fatal: .git/index: index file smaller than expected")),
            10_000,
        ),
        catalog::hook_session_start(
            &started,
            ".agent-notebook",
            &missing(0, None),
            None,
            &catalog::git_failed_lines(None),
            600,
        ),
        vec![catalog::git_failed_notice(Some(
            "git did not start: No such file or directory (os error 2)",
        ))],
        vec![catalog::git_failed_notice(None)],
        catalog::hook_first_touch(&one, false, 10_000).lines,
        catalog::hook_first_touch(&touched, true, 400).lines,
        catalog::hook_session_start(
            &beside_older_global,
            ".agent-notebook",
            &missing(1, None),
            None,
            &[],
            10_000,
        ),
        vec![catalog::UNREADABLE_NOTEBOOK.to_owned()],
        vec![catalog::UNKNOWN_HOOK_COMMAND.to_owned()],
        vec![catalog::EARLIER_HOOK_COMMAND.to_owned()],
        catalog::older_format_session(".agent-notebook", &Version::new(0, 11, 0)),
        vec![catalog::OLDER_FORMAT_NOTICE.to_owned()],
        catalog::instruction_block(true),
        catalog::instruction_block(false),
    ]
    .iter()
    .map(|lines| lines.join("\n"))
    .collect::<Vec<_>>()
    .join("\n\n")
}

#[test]
fn every_text_of_the_catalog() {
    let diagnostics = messages()
        .into_iter()
        .map(|message| Diagnostic {
            level: message.level(),
            message,
        })
        .collect();
    let changes = vec![
        Change {
            record: name("decision.order-delete-keeps-invoices"),
            repair: Repair::Rewritten {
                old: "src/orders/order-api.ts".to_owned(),
                new: "src/orders/order-management.ts".to_owned(),
            },
        },
        Change {
            record: name("decision.git-answers-in-one-second"),
            repair: Repair::Checksum {
                binding: "crates/anb/src/git.rs#L29-L35".to_owned(),
                checksum: "0e574e0c0e6a14d3".parse().unwrap(),
            },
        },
        Change {
            record: name("decision.payment-fallback-order"),
            repair: Repair::Archived {
                by: name("decision.payment-falls-back-by-price"),
            },
        },
    ];
    let report = Report {
        diagnostics,
        changes,
        records: 19_526,
        bindings: 1,
        fixable: 6,
        history: HistoryAnswer::Absent,
        styled: false,
        source: &|_| Some(record_lines()),
    };
    let clean = Report {
        diagnostics: vec![Diagnostic {
            message: messages().swap_remove(0),
            level: Level::Warning,
        }],
        changes: Vec::new(),
        records: 1,
        bindings: 0,
        fixable: 0,
        history: HistoryAnswer::Answered,
        styled: false,
        source: &|_| Some(record_lines()),
    };
    let help = helps();
    insta::assert_snapshot!(format!(
        "{}\n{}\n{}\n{}\n{help}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}",
        rendered(&report, Format::Full),
        rendered(&report, Format::Concise),
        rendered(&clean, Format::Full),
        replies(),
        wizard_texts(),
        session_texts(),
        catalog::SKILL,
        storage_details(),
        ci_texts(),
    ));
}

/// A harness lists only a skill's name and description, so the description
/// alone decides whether an agent reads the skill.
#[test]
fn the_skill_description_says_when_it_applies_within_the_agent_skills_cap() {
    let description = catalog::SKILL
        .lines()
        .find_map(|line| line.strip_prefix("description: "))
        .expect("the frontmatter has a description");

    assert!(description.starts_with("Use when "), "{description}");
    assert!(description.chars().count() < 1024, "{description}");
}

/// A list inside a message has three items and then a count of the rest.
mod a_list_of_more_than_three {
    use super::*;

    #[test]
    fn names_three_files_and_counts_the_rest() {
        let files: Vec<String> = (1..=5)
            .map(|copy| format!(".agent-notebook/notes/copy-{copy}/note.cart-total.md"))
            .collect();
        let text = catalog::text(&Message::DuplicateName {
            name: name("note.cart-total"),
            files,
        });
        assert_eq!(
            text.notes,
            [
                ".agent-notebook/notes/copy-1/note.cart-total.md",
                ".agent-notebook/notes/copy-2/note.cart-total.md",
                ".agent-notebook/notes/copy-3/note.cart-total.md",
                "and 2 more files",
            ]
        );
    }

    #[test]
    fn counts_one_more_file_in_the_singular() {
        let files: Vec<String> = (1..=4)
            .map(|copy| format!(".agent-notebook/notes/copy-{copy}/note.cart-total.md"))
            .collect();
        let text = catalog::text(&Message::DuplicateName {
            name: name("note.cart-total"),
            files,
        });
        assert_eq!(
            text.notes.last().map(String::as_str),
            Some("and 1 more file")
        );
    }

    #[test]
    fn names_three_values_and_counts_the_rest() {
        let text = catalog::text(&Message::BadValue {
            record: name("task.abandoned-cart-loses-discount"),
            at: span(TASK, 9, 11, 6),
            field: "priority".to_owned(),
            value: "urgent".to_owned(),
            form: Form::OneOf,
            values: ["1", "2", "3", "4", "5"].map(str::to_owned).to_vec(),
            settings: Some(".agent-notebook/config.toml".to_owned()),
        });
        assert_eq!(
            text.label.as_deref(),
            Some("expected one of 1, 2, 3 and 2 more")
        );
    }
}

#[test]
fn a_diagnostic_drawn_without_its_file_names_the_column_its_excerpt_underlines() {
    let mut drawn = Vec::new();
    report::diagnostic(
        &Message::MissingRecord {
            record: name("note.cart-total"),
            at: span(NOTE, 5, 7, 9),
            reference: Reference::Task,
            target: name("task.gone"),
        },
        false,
        &mut drawn,
    )
    .unwrap();
    let drawn = String::from_utf8(drawn).unwrap();
    assert!(drawn.contains(&format!("--> {NOTE}:5:7\n")), "{drawn}");
}

#[test]
fn the_notice_names_the_update_where_anb_can_install_the_version() {
    assert_eq!(
        catalog::notice(&requirement(Some(npm_install("0.12.0")))),
        "agent-notebook: this notebook requires anb 0.12.0 or newer; running anb 0.11.4. Run `anb update 0.12.0`."
    );
}

#[test]
fn an_unknown_install_whose_path_anb_cannot_find_names_no_path() {
    let text = catalog::text(&Message::UnknownInstall {
        path: String::new(),
        version: version("0.12.0"),
    });
    assert_eq!(text.notes, Vec::<String>::new());
}

/// `message` drawn as a refusal, without colour.
fn refused(message: &Message) -> String {
    let mut drawn = Vec::new();
    report::refusal(message, false, &mut drawn).unwrap();
    String::from_utf8(drawn).unwrap()
}

fn unsupported_update(method: &str, path: &str, lockfile: Option<&str>) -> Message {
    Message::UnsupportedUpdate {
        method: method.to_owned(),
        path: path.to_owned(),
        lockfile: lockfile.map(str::to_owned),
        version: version("0.12.0"),
    }
}

#[test]
fn a_cached_install_is_run_again_at_the_version() {
    assert_eq!(
        refused(&unsupported_update(
            "npx",
            "/home/alice/.npm/_npx/3f9a1c/node_modules/@supolka/agent-notebook-linux-x64/bin/anb",
            None
        )),
        "\
error[unsupported-update]: anb update does not update cached installs
 |
 = note: this anb is /home/alice/.npm/_npx/3f9a1c/node_modules/@supolka/agent-notebook-linux-x64/bin/anb
 = help: run `npx --yes @supolka/agent-notebook@0.12.0`
"
    );
}

#[test]
fn each_cached_install_is_run_again_by_its_own_command() {
    let help = |method| catalog::text(&unsupported_update(method, "/tmp/anb", None)).helps;
    assert_eq!(
        help("pnpm dlx"),
        ["run `pnpm dlx @supolka/agent-notebook@0.12.0`"]
    );
    assert_eq!(
        help("bunx"),
        ["run `bunx --package @supolka/agent-notebook@0.12.0 anb`"]
    );
    assert_eq!(
        help("yarn dlx"),
        ["run `yarn dlx --package @supolka/agent-notebook@0.12.0 anb`"]
    );
}

#[test]
fn an_install_pinned_by_a_lockfile_points_at_the_lockfile() {
    assert_eq!(
        refused(&unsupported_update(
            "npm",
            "/home/alice/shop/node_modules/@supolka/agent-notebook-linux-x64/bin/anb",
            Some("/home/alice/shop/package-lock.json")
        )),
        "\
error[unsupported-update]: anb update does not update installs pinned by a lockfile
--> /home/alice/shop/package-lock.json
 = note: this anb is /home/alice/shop/node_modules/@supolka/agent-notebook-linux-x64/bin/anb
 = help: install `@supolka/agent-notebook@0.12.0` with your package manager in /home/alice/shop
"
    );
}

#[test]
fn a_mise_install_names_the_version_for_its_configuration() {
    assert_eq!(
        refused(&unsupported_update(
            "mise",
            "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/node_modules/.mise/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            None
        )),
        "\
error[unsupported-update]: anb update does not change mise configuration
 |
 = note: this anb is /home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/node_modules/.mise/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb
 = help: set the version of `@supolka/agent-notebook` to `0.12.0` in your mise configuration
"
    );
}

#[test]
fn an_install_that_did_not_start_gives_the_reason_of_the_system() {
    assert_eq!(
        refused(&Message::UpdateFailed {
            command: npm_install("0.12.0"),
            exit_code: None,
            detail: Some("No such file or directory (os error 2)".to_owned()),
            running: version("0.11.4"),
        }),
        "\
error[update-failed]: `npm install --global @supolka/agent-notebook@0.12.0` did not start
 |
 = note: No such file or directory (os error 2)
"
    );
}

#[test]
fn an_install_stopped_by_a_signal_is_one_line() {
    assert_eq!(
        refused(&Message::UpdateFailed {
            command: npm_install("0.12.0"),
            exit_code: None,
            detail: None,
            running: version("0.11.4"),
        }),
        "error[update-failed]: `npm install --global @supolka/agent-notebook@0.12.0` was stopped before it exited\n"
    );
}

/// An error always has at least one way to resolve it, except an install
/// that `anb update` ran: the package manager's output, the system's
/// reason or the path in the note says what to fix.
#[test]
fn every_error_but_a_failed_install_has_a_help_line() {
    let without: Vec<String> = messages()
        .iter()
        .filter(|message| message.level() == Level::Error)
        .filter(|message| {
            !matches!(
                message,
                Message::UpdateFailed { .. } | Message::Shadowed { .. }
            )
        })
        .map(catalog::text)
        .filter(|text| text.helps.is_empty())
        .map(|text| text.headline)
        .collect();
    assert!(without.is_empty(), "{without:#?}");
}

#[test]
fn every_code_has_a_section_in_the_messages_reference() {
    let skill = anb::skill::Skill::render();
    let (_, reference) = skill
        .files()
        .find(|(file, _)| *file == "references/messages.md")
        .expect("the messages reference");
    for message in messages() {
        let code = serde_json::to_value(&message).unwrap()["code"]
            .as_str()
            .unwrap()
            .to_owned();
        let heading = format!("### {code}");
        assert!(reference.lines().any(|line| line == heading), "{heading}");
    }
}
