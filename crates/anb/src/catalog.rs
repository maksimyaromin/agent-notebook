//! Every sentence the command line prints.
//!
//! The Core returns typed values and never words them. This module is the
//! one place that does: [`text`] matches every [`Message`] once, so a
//! message cannot exist without its sentence. [`report`](crate::report)
//! lays the words out.

use crate::fs_storage::NOTEBOOK_DIR;
use crate::harness::block::{BEGIN, END};
use crate::install;
use crate::report::{BindingStatus, View};
use crate::settings;
use crate::setup::{Agent, Forge, Found, Level, Plan};
use crate::update::Requirement;
use anb_core::binding::BadBinding;
use anb_core::check::{Change, Repair};
use anb_core::config::{self, ConfigProblem, RulesDelivery, SettingsFile, Value};
use anb_core::context::{self, Session, SessionTask, Touch};
use anb_core::history::Commit;
use anb_core::message::{
    Changes, ConfigDirFailure, ConfigDirSource, Form, Location, Message, Referrer, Renamed, Titled,
};
use anb_core::migrate::{FieldChange, FileText, Rewrite};
use anb_core::notebook::{Place, Reference};
use anb_core::record::{BUILT_IN_FIELDS, Entry, Name, Type};
use anb_core::write::{
    AuthorSource, GitChange, NextStep, Replaced, Reply, SetupAction, SetupFact, SetupFile,
    WorkingFiles, Written,
};
use semver::Version;

pub const ABOUT: &str = "agent-notebook: one notebook for a team and all its coding agents";
pub const CHECK_ABOUT: &str = "Check every record and binding of the notebook against the code";
pub const FIX_HELP: &str = "Apply every repair that needs no judgment, then report what is left";
pub const OUTPUT_FORMAT_HELP: &str = "The encoding of the report";
pub const OUTPUT_FILE_HELP: &str =
    "Write the report to this file and the full report to standard output";

pub const ADD_ABOUT: &str = "Write a new record";
pub const TYPE_HELP: &str = "The type of the record";
pub const TITLE_HELP: &str = "The title, the one line a reader gets before opening the file";
pub const BODY_HELP: &str = "The body of the record";
pub const BODY_FILE_HELP: &str = "Read the body from this file, or from standard input with -";
pub const PATH_HELP: &str =
    "Bind the record to a path or a pattern, or to lines as <path>#L<first>-L<last>";
pub const LINK_HELP: &str = "Link a record name, a URL or a path of the repository";
pub const TAG_HELP: &str = "Tag the record";
pub const FIELD_HELP: &str = "Set a declared field";
pub const FIELD_FORM: &str = "a field is written as <name>=<value>";
pub const TASK_HELP: &str = "Name the task the record comes from; the current task by default";
pub const NO_TASK_HELP: &str = "Name no task, not even the current one";
pub const SUPERSEDES_HELP: &str = "Name the record this one replaces, which moves to the archive";
pub const ASSIGNEE_HELP: &str = "Name the person who works on the task";
pub const NAME_HELP: &str = "Name the record with this slug instead of the title's";
pub const AGENT_HELP: &str = "Name the agent that writes the record; ANB_AGENT by default";
pub const LOCAL_HELP: &str = "Write the record under local/, on this machine only";
pub const GLOBAL_HELP: &str = "Write the record in the global notebook in the home directory";
pub const JSON_HELP: &str = "Print the typed fields as JSON";
pub const NOTEBOOK_HELP: &str =
    "Use the notebook in this directory instead of .agent-notebook; ANB_NOTEBOOK by default";
pub const NOTEBOOK_GLOBAL_HELP: &str = "Use the global notebook in the home directory";
pub const BIND_ABOUT: &str = "Write or replace a binding of a record and compute its checksum";
pub const RECORD_HELP: &str = "The name of the record";
pub const BINDINGS_HELP: &str = "A path or a pattern, or lines as <path>#L<first>-L<last>";
pub const REPLACE_HELP: &str = "The binding the first new binding replaces";
pub const REMOVE_HELP: &str = "Remove this binding from the record";
pub const SHOW_ABOUT: &str = "Print a record with what its file cannot say about itself";
pub const SHOW_GLOBAL_HELP: &str =
    "Look in the global notebook as well, when the project has no record of that name";
pub const LIST_ABOUT: &str = "List records by type, text, tag, person, path, task or field";
pub const LIST_TEXT_HELP: &str = "tasks, rules, decisions or notes, then text whose every part begins a word of the name or the title";
pub const LIST_TAG_HELP: &str = "Select the records with this tag";
pub const LIST_AUTHOR_HELP: &str = "Select the records this person wrote";
pub const LIST_ASSIGNEE_HELP: &str = "Select the tasks assigned to this person";
pub const LIST_PATH_HELP: &str =
    "Select the records bound to this file; a directory stands for the files under it";
pub const LIST_TASK_HELP: &str = "Select the records that name this task";
pub const LIST_FIELD_HELP: &str =
    "Select the records that carry a declared field, or carry it with a value as <name>=<value>";
pub const ARCHIVE_HELP: &str = "List the archive as well";
pub const LIST_LOCAL_HELP: &str = "List only the records under local/";
pub const LIST_GLOBAL_HELP: &str = "List the global notebook in the home directory";
pub const LIMIT_HELP: &str = "Print at most this many records";
pub const LOG_ABOUT: &str = "Append an entry to the log of a task";
pub const LOG_TEXT_HELP: &str = "The entry; it may have several lines";
pub const LOG_TASK_HELP: &str = "The task whose log it goes to; the current task by default";
pub const ARCHIVE_ABOUT: &str = "Move records to the archive";
pub const RESTORE_ABOUT: &str = "Move records from the archive back to the working set";
pub const NAMES_HELP: &str = "The names of the records";
pub const CLOSE_ABOUT: &str = "Write a task's outcome and move it to the archive";
pub const CLOSE_TASK_HELP: &str = "The task to close; the current task by default";
pub const OUTCOME_HELP: &str = "How the task ended: done, dropped or replaced, and why";
pub const WITH_RECORDS_HELP: &str = "Move the records that name the task to the archive as well";
pub const KEEP_RECORDS_HELP: &str = "Keep the records that name the task in the working set";
pub const START_ABOUT: &str = "Make a task the current task";
pub const START_TASK_HELP: &str =
    "The task's name, or text whose every part begins a word of its name or title";
pub const MIGRATE_ABOUT: &str = "Rewrite a format 1 notebook in format 2";
pub const MIGRATE_GLOBAL_HELP: &str =
    "Migrate the global notebook in the home directory, after a copy of it beside it";
pub const DRY_RUN_HELP: &str = "Print every move and every field change, and write nothing";
pub const MOVE_ABOUT: &str =
    "Move records between the shared notebook, local/ and the global notebook";
pub const MOVE_NAMES_HELP: &str = "The names of the records, moved together";
pub const MOVE_SHARED_HELP: &str = "Move them to the shared notebook, committed with the code";
pub const MOVE_LOCAL_HELP: &str = "Move them under local/, on this machine only";
pub const MOVE_GLOBAL_HELP: &str = "Move them to the global notebook in the home directory";
pub const CONTEXT_ABOUT: &str =
    "Print the text a session starts with, or what a file or a message brings to it";
pub const HOOK_ABOUT: &str = "Read a hook event of an agent's harness on standard input and print what it brings to the session";
pub const HOOK_AGENT_HELP: &str = "The agent whose harness runs the hook";
pub const SETUP_ABOUT: &str =
    "Create the notebook, and install anb into the agents and the CI this repository uses";
pub const SETUP_YES_HELP: &str = "Install the default setup without questions";
pub const SETUP_AGENT_HELP: &str =
    "Install for this agent in place of the agents found; once for each, `none` for no agent";
pub const SETUP_LEVEL_HELP: &str = "What a session receives: the session-start and first-touch texts, or the session-start text alone";
pub const SETUP_RULES_HELP: &str = "How rules reach a session: as a list of titles, loaded by Claude Code itself through links, or not at all";
pub const SETUP_CI_HELP: &str =
    "Run the check in this forge's CI in place of the forge found; `none` for no CI";
pub const SETUP_GIT_HOOK_HELP: &str = "Run the check before every push from this clone";
pub const SETUP_EXTENDS_HELP: &str = "Add a settings file to `extends`";
pub const SETUP_GLOBAL_HELP: &str = "Create the global notebook; with --rules, link its rules where Claude Code loads them in every project, or remove that link";
pub const SETUP_CLAUDE_CONFIG_DIR_HELP: &str = "Claude Code's configuration directory, where the link to the global notebook's rules goes; without this flag, anb uses the one recorded earlier, else ~/.claude";
pub const SETUP_REMOVE_HELP: &str =
    "Take out every part anb installed, or the parts of the agents named";
pub const SETUP_CHECK_HELP: &str =
    "List what setup would write, write nothing, and exit 1 when an installed part differs";
pub const WIZARD_TITLE: &str = "agent-notebook setup";
pub const WIZARD_FOUND: &str = "Found in this repository";
pub const WIZARD_AGENTS: &str = "Which agents receive the notebook?";
pub const WIZARD_LEVEL: &str = "What does a session receive?";
pub const WIZARD_LEVEL_FULL: &str = "Session start and first touch";
pub const WIZARD_LEVEL_SESSION: &str = "Session start alone";
pub const WIZARD_CHECK: &str = "Where does the check run?";
pub const WIZARD_GIT_HOOK: &str = "A pre-push hook in this clone";
pub const WIZARD_WRITES: &str = "This setup writes";
pub const WIZARD_WRITE: &str = "Write these files?";
pub const WIZARD_CANCELLED: &str = "Operation cancelled.";
pub const UPDATE_ABOUT: &str = "Install the version the notebook requires";
pub const UPDATE_VERSION_HELP: &str =
    "The version to install; the notebook's min-version by default";
pub const UPDATE_YES_HELP: &str = "Install without asking; use only with a person's consent";
pub const OFFER_INSTALL: &str = "Update now";
pub const OFFER_DECLINE: &str = "Not now";
pub const SKILL_ABOUT: &str = "Print the reference skill, or write it into a directory";
pub const SKILL_DIRECTORY_HELP: &str = "The directory to write SKILL.md and its references into";
pub const SKILL_CONTENTS: &str = "## Contents";
pub const SKILL_OPTION: &str = "Option";
pub const SKILL_GLOBAL_OPTIONS: &str = "Options of every command";
pub const SKILL_MEANING: &str = "Meaning";
pub const SKILL_ONE_REPLY: &str = "One reply:";
pub const SKILL_COMMANDS_INTRO: &str = "# Commands\n\nEvery `anb` command with its synopsis, its options and one reply. `anb <command> --help` prints the same options.";
pub const SKILL_MESSAGES_INTRO: &str = "# Messages\n\nEvery diagnostic and refusal `anb` prints, drawn with example values. The `help` lines say how to resolve each.";
pub const SKILL_DIAGNOSTICS: &str = "Diagnostics";
pub const SKILL_DIAGNOSTICS_INTRO: &str = "What `anb check` and `anb skill --check` print. The command exits 1 when one of them is an error.";
pub const SKILL_REFUSALS: &str = "Refusals";
pub const SKILL_REFUSALS_INTRO: &str =
    "What a command prints when it stops before it writes anything. It exits 2.";
pub const SKILL_CHECK_HELP: &str =
    "Compare the directory with the skill instead of writing it, and exit 1 when they differ";
/// The one line a hook prints when the notebook cannot be read.
pub const UNREADABLE_NOTEBOOK: &str =
    "agent-notebook: the notebook could not be read. Run `anb check`.";
/// The line on standard error after clap's own error, when `anb hook` is
/// run with arguments it cannot parse.
pub const UNKNOWN_HOOK_COMMAND: &str = "agent-notebook: this anb's setup writes `anb hook --agent <agent>`, not this hook command. Correct or remove an entry written by hand in the file that holds it; an entry that a newer anb's setup wrote needs that anb or a newer one. This failure does not block the session.";
/// The one line on standard error of an earlier release's hook command
/// outside a notebook of format 1.
pub const EARLIER_HOOK_COMMAND: &str = "agent-notebook: this hook command is from an earlier anb. This anb's entries run `anb hook --agent <agent>`. `anb setup` rewrites anb's entries in the repository's .claude/settings.json and .codex/hooks.json. Remove an entry in any other file by hand from the file that holds it. This failure does not block the session.";

pub const CONTEXT_PATHS_HELP: &str = "Print the rules and decisions bound to these files instead; a directory stands for the files under it";
pub const CONTEXT_PROMPT_HELP: &str =
    "Print the records whose names and titles share words with this message instead";

/// Where a report goes when no file is named.
pub const STANDARD_OUTPUT: &str = "standard output";

/// The note that stands where a commit would be named, when the repository
/// has no history to ask: no git, or a shallow clone.
pub const NO_HISTORY: &str = "history is not available here, so the commit is not named";

/// The title of the group of workflow commands that annotate a pull
/// request on GitHub, one per diagnostic.
#[must_use]
pub fn annotations(diagnostics: usize) -> String {
    format!(
        "anb check: {}",
        count(diagnostics, "annotation", "annotations")
    )
}

/// The note that stands where a commit would be named, when a question the
/// check asked of the repository's history failed.
pub const HISTORY_FAILED: &str =
    "a git command on the history failed or timed out; the commit is not named";

/// The detail of the storage error on writing a record's file that is a
/// symlink.
pub const SYMLINK_NOT_A_RECORD: &str = "a symlink is not a record";

/// The detail of the storage error on writing below a directory of the
/// notebook that is a symlink.
pub const SYMLINK_NOT_A_DIRECTORY: &str = "a symlink is not a directory of the notebook";

/// The detail of the storage error on listing a private `.tmp` directory
/// that holds a symlink.
pub const SYMLINK_NOT_PRIVATE: &str = "a symlink is not private metadata";

/// The detail of the storage error on writing into a private `.tmp`
/// directory whose `.gitignore` ignores less than everything.
pub const PRIVATE_IGNORE_FILE: &str = "private metadata needs an internal .gitignore containing only '*'; preserve and inspect the existing file";

/// The words of one diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Text {
    /// What is wrong, in one lowercase clause.
    pub headline: String,
    /// What is true of exactly the underlined part.
    pub label: Option<String>,
    /// What is true of the further places a diagnostic underlines.
    pub also: Option<String>,
    pub notes: Vec<String>,
    pub helps: Vec<String>,
    /// The headline of the concise form, where the label belongs in it.
    pub concise: Option<String>,
}

impl Text {
    fn new(headline: impl Into<String>) -> Self {
        Text {
            headline: headline.into(),
            ..Text::default()
        }
    }

    fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    fn help(mut self, help: impl Into<String>) -> Self {
        self.helps.push(help.into());
        self
    }

    fn concise(mut self, headline: impl Into<String>) -> Self {
        self.concise = Some(headline.into());
        self
    }
}

/// A reply line: a word in the status column, what it applies to, and the
/// facts under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub word: &'static str,
    pub subject: String,
    pub facts: Vec<String>,
}

/// The words of `message`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn text(message: &Message) -> Text {
    match message {
        Message::BadConfig {
            file,
            directory,
            problem,
        } => bad_config(file, directory, problem),
        Message::NewerFormat { format } => Text::new(format!(
            "this notebook is format {format}; this anb writes format {}",
            config::FORMAT
        ))
        .help("install a newer anb"),
        Message::VersionTooOld {
            required,
            version,
            command,
            ..
        }
        | Message::ReadByOlderVersion {
            required,
            version,
            command,
        } => Text::new(requires(required, version)).help(install_help(required, command.as_ref())),
        Message::CheckedByOlderVersion {
            required,
            version,
            command,
            ..
        } => Text::new(requires(required, version))
            .note("check results may differ with a newer anb")
            .help(format!(
                "{}, then repeat the check",
                install_help(required, command.as_ref())
            )),
        Message::OlderFormat => Text::new("this notebook is format 1")
            .help("`anb migrate --dry-run` shows what migration changes"),
        Message::GlobalOlderFormat => Text::new("this notebook is format 1")
            .help("`anb migrate --global --dry-run` shows what migration changes"),
        Message::CurrentFormat { format } => {
            Text::new(format!("this notebook is format {format} already"))
                .help("`anb check` checks the notebook")
        }
        Message::UncommittedChanges { files, .. } => {
            let mut text = Text::new("migration would change files that have uncommitted changes").help(UNCOMMITTED_HELP);
            text.notes = listed(files.iter().cloned(), files.len(), "file", "files");
            text
        }
        Message::NoRepository { directory } => {
            Text::new(format!("{directory} is not in a git repository")).help(NO_REPOSITORY_HELP)
        }
        Message::GitFailedForMigration { directory, detail } => {
            let mut text = Text::new(format!("migration of {directory} did not start because git failed, so anb cannot tell whether the files the migration changes are committed")).help(GIT_FAILED_HELP);
            text.notes = detail.iter().cloned().collect();
            text
        }
        Message::GitFailed { directory, detail } => {
            let mut text = Text::new(format!("git failed in {directory}, so this command did nothing")).help(GIT_FAILED_HELP_AGAIN);
            text.notes = detail.iter().cloned().collect();
            text
        }
        Message::GitFailedReading { directory, detail } => {
            let mut text = Text::new(format!("git failed in {directory}, so this answer was built from every file under it, ignored files included, and names no commit")).help(GIT_FAILED_HELP_AGAIN);
            text.notes = detail.iter().cloned().collect();
            text
        }
        Message::NoRepositoryForHook { directory } => {
            Text::new(format!("{directory} is not in a git repository"))
                .note("`--git-hook` writes the pre-push hook into the repository's git directory, so setup wrote nothing")
                .help(NO_REPOSITORY_FOR_HOOK_HELP)
        }
        Message::UnfinishedMigration { directory, journals } => {
            let mut text = Text::new(format!(
                "{directory} holds a migration of 0.10 that did not finish"
            ))
            .help("finish it with 0.10's `anb migrate`, which reads its journal, then migrate again");
            text.notes = listed(journals.iter().cloned(), journals.len(), "journal", "journals");
            text
        }
        Message::CopyExists { copy } => Text::new(format!("{copy} exists already"))
            .help("the migration copies the global notebook there before it writes; move the earlier copy aside"),
        Message::NoNotebook { directory } => Text::new("no notebook here")
            .note(format!(
                "looked for {NOTEBOOK_DIR} in {directory} and above"
            ))
            .help("`anb setup` creates one"),
        Message::NoNotebookAt { path } => Text::new("no notebook here")
            .note(format!("looked for {path}"))
            .help("`anb setup` creates one"),
        Message::Unreadable { path, detail } => Text::new(format!("{path} cannot be read"))
            .note(detail.clone())
            .help("make the file readable, then run the command again"),
        Message::NotJson { file, entry } => Text::new(format!("{file} is not valid JSON"))
            .help(format!("add this by hand: {entry}")),
        Message::NotManaged { file, entry } if entry.contains('\n') => {
            Text::new(format!("{file} exists and anb did not write it"))
                .help(format!("add this by hand:\n{}", entry.trim_end()))
                .help("or move the file away and run the command again")
        }
        Message::NotManaged { file, entry } => {
            Text::new(format!("{file} exists and anb did not write it")).help(format!(
                "add this by hand: {entry}; or move the file away and run the command again"
            ))
        }
        Message::SkillNotManaged { directory } => {
            Text::new(format!("{directory} holds a skill anb did not write"))
                .note("its SKILL.md has no `managed-by: anb` under `metadata`")
                .help("move the directory away and run the command again, or add that line to hand the skill to anb")
        }
        Message::NoClaudeCode => {
            Text::new("`--rules native` hands the rules to Claude Code, and Claude Code is not set up here")
                .help("`anb setup --agent claude-code --rules native` sets up both")
        }
        Message::NotClaudeConfigDir {
            given,
            path,
            failure,
            source,
        } => not_claude_config_dir(given, path, *failure, *source),
        Message::NoConsent => {
            Text::new("anb update requires `--yes` without a terminal or with `--json`")
                .help("run it at a terminal to be asked, or add `--yes` with a person's consent")
        }
        Message::UnknownInstall { path, version } => unknown_install(path, version),
        Message::UnsupportedUpdate {
            method,
            path,
            lockfile,
            version,
        } => unsupported_update(method, path, lockfile.as_deref(), version),
        Message::UpdateFailed {
            command,
            exit_code,
            detail,
            ..
        } => update_failed(&command.join(" "), *exit_code, detail.as_deref()),
        Message::Shadowed { path, version, .. } => Text::new(format!(
            "`{path} --version` does not print anb {version}"
        ))
        .note(format!("{path} is the first anb on PATH")),
        Message::NoLinks => Text::new("this clone cannot hold a link")
            .note("git's core.symlinks is off")
            .help("the list of titles stays; nothing was changed"),
        Message::SetupDiffers { file } => {
            Text::new(format!("{file} differs from what anb setup writes")).help("run `anb setup`")
        }
        Message::SkillDiffers { file, directory } => {
            Text::new(format!("{file} differs from what anb skill writes"))
                .help(format!("`anb skill {directory}` writes it"))
        }
        Message::BadHooks { file, entry } => Text::new(format!(
            "the hooks in {file} are not in the shape the harness documents"
        ))
        .help(format!("add this by hand: {entry}")),
        Message::UnclosedBlock { file } => Text::new(format!(
            "{file} has the line {BEGIN} and no end line after it"
        ))
        .help(format!(
            "add the line {END} where the block ends, or remove the line {BEGIN}, then run the command again"
        )),
        Message::Unwritable { path, detail } => Text::new(format!("{path} cannot be written"))
            .note(detail.clone())
            .help("name a file in a directory that exists and can be written"),
        Message::NoFrontmatter { file, .. } => no_frontmatter(file),
        Message::BadFrontmatter { form, .. } => bad_frontmatter(*form),
        Message::BadName { file } => bad_name(file),
        Message::DuplicateName { name, files } => duplicate_name(name, files),
        Message::MissingField { field, .. } => Text::new(format!("the record has no {field}"))
            .help("add the field; `anb add` writes it"),
        Message::BadValue {
            field,
            value,
            form,
            values,
            settings,
            ..
        } => bad_value(field, value, *form, values, settings.as_deref()),
        Message::UnknownField {
            field,
            near,
            settings,
            ..
        } => unknown_field(field, near.as_deref(), settings.as_deref()),
        Message::MisplacedField {
            field,
            record_type,
            declared_on,
            ..
        } => misplaced_field(field, *record_type, declared_on.as_deref()),
        Message::MissingRecord { target, .. } => Text::new(format!("no record is named {target}"))
            .help("correct the name, or remove the reference"),
        Message::MissingMention { target, .. } => missing_mention(target),
        Message::MissingLink { .. } => {
            Text::new("the linked path does not exist").help("correct the path, or remove the link")
        }
        Message::LocalReference { target, .. } => local_reference(target),
        Message::Cycle {
            reference, names, ..
        } => cycle(*reference, names),
        Message::Superseded { by, .. } => superseded(by),
        Message::SupersededTwice { target, also, .. } => superseded_twice(target, also.len() + 1),
        Message::BadBinding { problem, .. } => bad_binding(problem),
        Message::RuleWithLines { .. } => Text::new("a rule is bound to lines")
            .label("a rule's paths are patterns")
            .help("bind the rule to the file, or write the statement as a decision"),
        Message::NoChecksum { .. } => Text::new("the binding has no checksum")
            .label("lines without a checksum")
            .help("`anb check --fix` computes it and writes `path` and `checksum`"),
        Message::Moved {
            record,
            record_type,
            from,
            places,
            more,
            renamed,
            ..
        } => moved(record, *record_type, from, places, *more, renamed.as_ref()),
        Message::Modified {
            record,
            record_type,
            path,
            renamed,
            changes,
            ..
        } => modified(
            record,
            *record_type,
            path,
            renamed.as_ref(),
            changes.as_ref(),
        ),
        Message::Deleted {
            record_type,
            pattern,
            removed_in,
            ..
        } => deleted(*record_type, *pattern, removed_in.as_ref()),
        Message::RulesOverLimit {
            settings,
            size,
            limit,
            rules,
            ..
        } => rules_over_limit(settings, *size, *limit, *rules),
        Message::SharedBranch { other, branch, .. } => shared_branch(other, branch),
        Message::NoAuthor => Text::new("no author")
            .note("git user.name is not set and ANB_AUTHOR is empty")
            .help("run `git config user.name \"<your name>\"`"),
        Message::NoRecord { name, nearest } => {
            let mut text = Text::new(format!("no record is named {name}"))
                .help("`anb list <text>` finds records");
            text.notes = nearest.iter().map(ToString::to_string).collect();
            text
        }
        Message::NameTaken { name, file } => Text::new(format!("a record named {name} exists"))
            .note(file.clone())
            .help("choose another title, or pass --name"),
        Message::Archived { name, file } => Text::new(format!("{name} is in the archive"))
            .note(file.clone())
            .help(format!(
                "`anb restore {name}` brings it back to the working set"
            )),
        Message::NotATask { name, record_type } => {
            Text::new(format!("{name} is a {}", record_type.word()))
                .help("this command takes a task")
        }
        Message::NoPaths => Text::new("a task has no paths")
            .help("name the code with --link; the task's branch and commits say what it changed"),
        Message::UndeclaredField {
            field,
            record_type,
            declared,
            settings,
        } => undeclared_field(field, *record_type, declared, settings),
        Message::NoPath { path } => Text::new(format!("{path} does not exist"))
            .help("a path is written from the root of the repository"),
        Message::NoMatch { pattern } => Text::new(format!("the pattern {pattern} matches no file"))
            .help("correct the pattern; it is matched against the files git lists"),
        Message::Outside {
            path,
            notebook: None,
        } => Text::new(format!("{path} is outside the repository"))
            .help("bind a file of the repository, written from its root"),
        Message::Outside {
            path,
            notebook: Some(notebook),
        } => Text::new(format!("{path} is inside {notebook}"))
            .help("a record names another record in links"),
        Message::BadRange {
            path,
            lines_in_file,
            lines,
        } => Text::new(format!(
            "{path} has {} lines; the range is L{}-L{}",
            number(*lines_in_file),
            lines.first(),
            lines.last()
        ))
        .help("bind lines the file has"),
        Message::BlankRange { path, lines } => Text::new(format!(
            "lines {}-{} of {path} are blank",
            lines.first(),
            lines.last()
        ))
        .help("bind lines that hold text"),
        Message::AmbiguousLines { path, lines, count } => Text::new(format!(
            "lines {}-{} of {path} occur {} times in the file",
            lines.first(),
            lines.last(),
            number(*count)
        ))
        .help("bind a wider range"),
        Message::NotText { path } => Text::new(format!("anb cannot bind lines of {path}"))
            .note("it contains a zero byte")
            .help("bind the file without lines"),
        Message::LinesOnRule { .. } => {
            Text::new("a rule is bound to patterns, and this binding has lines")
                .help("bind the rule to the file, or add a decision")
        }
        Message::AmbiguousBinding {
            record,
            path,
            bindings,
            failing,
        } => ambiguous_binding(record, path, bindings, *failing),
        Message::NoBinding {
            record,
            binding,
            bindings,
        } => {
            let mut text = Text::new(format!("{record} is not bound to {binding}"))
                .help(format!("`anb show {record}` prints its bindings"));
            text.notes = listed(bindings.iter().cloned(), bindings.len(), "binding", "bindings");
            text
        }
        Message::NotABinding {
            problem: BadBinding::Url,
            ..
        } => Text::new("a URL is not a binding").help("pass it with --link"),
        Message::NotABinding { binding, .. } => Text::new(format!("{binding} is not a binding"))
            .help("pass a path or a pattern, and #L<first>-L<last> after a path for lines"),
        Message::BadTag { tag } => Text::new(format!("tags cannot be \"{tag}\""))
            .note("expected one word of lowercase letters, digits and hyphens")
            .help("pass each tag with its own --tag"),
        Message::NotArchived { name, file } => Text::new(format!("{name} is not in the archive"))
            .note(file.clone())
            .help(format!("`anb show {name}` prints it")),
        Message::NoOutcome => {
            Text::new("a task is closed with an outcome").help("pass --outcome \"<how it ended>\"")
        }
        Message::NoTask => {
            Text::new("no current task").help("`anb start <task>` sets it, or pass --task")
        }
        Message::TasksOnBranch { branch, tasks } => {
            let mut text = Text::new(format!(
                "{} open tasks name the branch {branch}",
                number(tasks.len())
            ))
            .help("run `anb start` with one of these names");
            text.notes = listed(tasks.iter().map(ToString::to_string), tasks.len(), "task", "tasks");
            text
        }
        Message::AmbiguousTask { text, tasks } => {
            let mut text = Text::new(format!(
                "{} open tasks match \"{text}\"",
                number(tasks.len())
            ))
            .help("run `anb start` with one of these names");
            text.notes = listed(
                tasks
                    .iter()
                    .map(|task| format!("{}: {}", task.name, task.title)),
                tasks.len(),
                "task",
                "tasks",
            );
            text
        }
        Message::ClosedTask { name, file } => Text::new(format!("{name} is closed"))
            .note(file.clone())
            .help(format!(
                "`anb show {name}` prints it; `anb restore {name}` reopens it"
            )),
        Message::NoSlug { text } => Text::new(format!("\"{text}\" gives no name"))
            .help("pass --name with lowercase letters, digits and hyphens"),
        Message::CommittedReferrers { name, referrers } => {
            let refer = if referrers.len() == 1 {
                "committed record refers"
            } else {
                "committed records refer"
            };
            let mut text = Text::new(format!("{} {refer} to {name}", number(referrers.len())))
                .help(MOVE_REFERENCES);
            text.notes = referred(referrers);
            text
        }
        Message::LocalTargets { name, targets } => local_targets(name, targets),
        Message::LocalPath { name, path } => {
            Text::new(format!("{name} refers to a file under local/"))
                .note(path.clone())
                .help(
                    "remove the reference; a committed record cannot refer to a file under local/",
                )
        }
        Message::BoundToPaths { name, paths } => {
            let mut text = Text::new(format!("{name} is bound to paths of this repository"))
                .help("the global notebook stands in no repository; keep the record here, or remove its paths first");
            text.notes = listed(paths.iter().cloned(), paths.len(), "path", "paths");
            text
        }
        Message::TargetsLeftBehind {
            name,
            targets,
            global,
        } => targets_left_behind(name, targets, *global),
        Message::ReferrersLeftBehind {
            name,
            referrers,
            global,
        } => {
            let of = notebook_of(*global);
            let refer = if referrers.len() == 1 {
                format!("record of {of} refers")
            } else {
                format!("records of {of} refer")
            };
            let mut text = Text::new(format!("{} {refer} to {name}", number(referrers.len())))
                .help(MOVE_REFERENCES);
            text.notes = referred(referrers);
            text
        }
        Message::NameInDestination { name, file } => {
            Text::new(format!("a record named {name} exists"))
                .note(file.clone())
                .help("keep the record where it is")
        }
    }
}

/// The status line `anb` prints while it waits for another writer.
#[must_use]
pub fn blocking() -> Status {
    Status {
        word: "Blocking",
        subject: "waiting for the notebook lock".to_owned(),
        facts: Vec::new(),
    }
}

/// The status lines of what a command wrote.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn reply(reply: &Reply) -> Vec<Status> {
    match reply {
        Reply::Added {
            record,
            file,
            author,
            author_from,
            task,
            bindings,
            archived,
            empty_body,
            record_type,
            ..
        } => {
            let source = match author_from {
                AuthorSource::GitUserName => "git user.name",
                AuthorSource::AnbAuthor => "ANB_AUTHOR",
            };
            let mut facts = vec![file.clone(), format!("author: {author} ({source})")];
            facts.extend(task.iter().map(|task| format!("task: {task}")));
            if *empty_body && matches!(record_type, Type::Rule | Type::Decision) {
                facts.push(format!(
                    "body: empty; a {} gives its reason there",
                    record_type.word()
                ));
            }
            let mut lines = vec![Status {
                word: "Added",
                subject: record.to_string(),
                facts,
            }];
            lines.extend(bindings.iter().map(written));
            lines.extend(archived.iter().map(|archived| Status {
                word: "Archived",
                subject: archived.to_string(),
                facts: Vec::new(),
            }));
            lines
        }
        Reply::Bound {
            record,
            binding,
            replaced,
        } => vec![bound(record, binding, replaced.as_ref())],
        Reply::Removed { record, binding } => vec![Status {
            word: "Removed",
            subject: binding.clone(),
            facts: vec![format!("from {record}")],
        }],
        Reply::Moved {
            record,
            from,
            to,
            git,
        } => vec![record_moved(record, from, to, *git)],
        Reply::Archived {
            record,
            file,
            referrers,
        } => vec![archived(record, file, referrers)],
        Reply::Restored { record, file } => vec![Status {
            word: "Restored",
            subject: record.to_string(),
            facts: vec![file.clone()],
        }],
        Reply::Closed {
            record,
            file,
            kept,
            archived,
            files,
            ..
        } => closed(record, file, kept, archived, files.as_ref()),
        Reply::Logged { record, entry } => vec![Status {
            word: "Logged",
            subject: record.to_string(),
            facts: entry_lines(entry),
        }],
        Reply::Started {
            record,
            file,
            assignee,
            branch,
            branch_written,
            next_step,
        } => vec![Status {
            word: "Started",
            subject: record.to_string(),
            facts: started(
                file,
                assignee.as_deref(),
                branch.as_deref(),
                *branch_written,
                next_step.as_ref(),
            ),
        }],
        Reply::Wrote { directory } => vec![Status {
            word: "Wrote",
            subject: directory.clone(),
            facts: Vec::new(),
        }],
        Reply::Installed {
            version,
            path,
            next,
        } => {
            let mut lines = vec![Status {
                word: "Installed",
                subject: format!("anb {version}"),
                facts: vec![format!("path: {path}")],
            }];
            lines.extend(next.iter().map(|command| Status {
                word: "Next",
                subject: shell_words(command),
                facts: Vec::new(),
            }));
            lines
        }
        Reply::Unchanged { version, required } => vec![Status {
            word: "Unchanged",
            subject: format!("anb {version}"),
            facts: required
                .iter()
                .map(|required| format!("this notebook requires anb {required} or newer"))
                .collect(),
        }],
        Reply::SetUp {
            found,
            found_nothing,
            files,
            check,
        } => set_up(found, *found_nothing, files, *check),
        Reply::Migrated {
            notebook,
            copy,
            records,
            settings,
            min_version,
            fields,
            removed,
            directories,
            files,
            parts,
            dry_run,
        } => {
            let mut lines: Vec<Status> = copy
                .iter()
                .map(|copy| Status {
                    word: if *dry_run { "Copying" } else { "Copied" },
                    subject: format!("{notebook} to {copy}"),
                    facts: vec![format!("undo: replace {notebook} with the copy")],
                })
                .collect();
            let migration = Migration {
                records,
                settings,
                min_version: min_version.as_ref(),
                fields,
                removed,
                directories,
                files,
                parts,
            };
            if *dry_run {
                lines.extend(migration_plan(&migration));
            } else {
                let next = if copy.is_some() {
                    format!("anb check --notebook {notebook}")
                } else {
                    "anb check".to_owned()
                };
                lines.extend(migrated(&migration, next));
            }
            lines
        }
    }
}

/// The reply of `anb setup`: what it found, then a line for each file.
fn set_up(found: &[String], found_nothing: bool, files: &[SetupFile], check: bool) -> Vec<Status> {
    let mut lines = Vec::new();
    if found_nothing {
        lines.push(Status {
            word: "Found",
            subject: "no agent and no CI; `--agent` and `--ci` name them".to_owned(),
            facts: Vec::new(),
        });
    } else if !found.is_empty() {
        lines.push(Status {
            word: "Found",
            subject: found.join(", "),
            facts: Vec::new(),
        });
    }
    lines.extend(files.iter().map(|file| {
        let word = match (file.action, check) {
            (SetupAction::Wrote, false) => "Wrote",
            (SetupAction::Wrote, true) => "Writing",
            (SetupAction::Removed, false) => "Removed",
            (SetupAction::Removed, true) => "Removing",
            (SetupAction::Linked, false) => "Linked",
            (SetupAction::Linked, true) => "Linking",
            (SetupAction::Unchanged, _) => "Unchanged",
            (SetupAction::Kept, _) => "Kept",
            (SetupAction::Skipped, _) => "Skipped",
        };
        Status {
            word,
            subject: match (&file.target, file.action, removed_part(file)) {
                // The one link a removal keeps is the one in the home directory.
                (Some(_), SetupAction::Kept, _) => format!(
                    "{}, which every project on this machine loads; `anb setup --global --remove` removes it",
                    file.file
                ),
                (_, SetupAction::Removed, Some(part)) => format!("{part} from {}", file.file),
                (Some(target), _, _) => format!("{} -> {target}", file.file),
                (None, _, _) => file.file.clone(),
            },
            facts: if removed_part(file).is_some() {
                file.facts.iter().filter_map(removed_line).collect()
            } else {
                file.facts.iter().map(setup_fact).collect()
            },
        }
    }));
    lines
}

/// The part a removal took out of a file that stays. A removed row
/// carries a block or hook-entries fact only when its file stays (the
/// setup module adds it), so a removed row without one is a file deleted
/// whole.
fn removed_part(file: &SetupFile) -> Option<String> {
    if file.action != SetupAction::Removed {
        return None;
    }
    file.facts.iter().find_map(|fact| match fact {
        SetupFact::HookEntries { events } => {
            Some(count(events.len(), "hook entry", "hook entries"))
        }
        SetupFact::Block => Some("the agent-notebook block".to_owned()),
        SetupFact::Line { .. } => Some("1 line".to_owned()),
        _ => None,
    })
}

/// The line a removal took from a file that stays, shown under the row
/// whose subject already counts it.
fn removed_line(fact: &SetupFact) -> Option<String> {
    match fact {
        SetupFact::Line { line } => Some(line.clone()),
        _ => None,
    }
}

fn setup_fact(fact: &SetupFact) -> String {
    match fact {
        SetupFact::HookEntries { events } => format!(
            "{}: {}",
            count(events.len(), "hook entry", "hook entries"),
            events.join(", ")
        ),
        SetupFact::OnlyHookEntries { events } => format!(
            "it held only anb's {}: {}",
            count(events.len(), "hook entry", "hook entries"),
            events.join(", ")
        ),
        SetupFact::EarlierEntryReplaced { command, events } => {
            format!("in place of `{command}` on {}", events.join(", "))
        }
        SetupFact::EarlierLineRemoved => "the line of 0.10 removed".to_owned(),
        SetupFact::Block => "the agent-notebook block".to_owned(),
        SetupFact::Imports { file } => format!("it imports {file}"),
        SetupFact::Setting { key, value } => format!("{key} = {value}"),
        SetupFact::SettingRemoved { key } => format!("{key} removed; its default applies"),
        SetupFact::MinVersion { version, was: None } => format!("min-version = \"{version}\""),
        SetupFact::MinVersion {
            version,
            was: Some(was),
        } => format!(
            "min-version = \"{version}\", was \"{was}\": an older anb reads this notebook and does not write it"
        ),
        SetupFact::RulesWithoutPaths {
            count: rules,
            characters,
            home,
        } => format!(
            "{} without paths, {} in {}: Claude Code loads {} in {}",
            count(*rules, "rule", "rules"),
            count(*characters, "character", "characters"),
            if *rules == 1 {
                "its file"
            } else {
                "their files"
            },
            if *rules == 1 { "it" } else { "them" },
            if *home {
                "every project on this machine"
            } else {
                "every session"
            }
        ),
        SetupFact::RulesWithPaths { count: rules } => format!(
            "{} with paths: Claude Code loads each with the files it names",
            count(*rules, "rule", "rules")
        ),
        SetupFact::NoRules { personal: true } => "no personal rules yet".to_owned(),
        SetupFact::NoRules { personal: false } => "no rules yet".to_owned(),
        SetupFact::Line { line } => format!("1 line: {line}"),
        SetupFact::Include { line } => format!("add to .gitlab-ci.yml: {line}"),
        SetupFact::FieldsDeclared { fields } => format!(
            "{} declared by it: {}",
            count(fields.len(), "field", "fields"),
            fields.join(", ")
        ),
        SetupFact::NotClaudeConfigDir { directory, failure } => format!(
            "{directory} is not Claude Code's configuration directory: {}",
            config_dir_failure(*failure)
        ),
        SetupFact::ConfigDirVariable { value } => format!(
            "CLAUDE_CONFIG_DIR names {value}; `anb setup --global --claude-config-dir` sets the directory anb links into"
        ),
    }
}

fn not_claude_config_dir(
    given: &str,
    path: &str,
    failure: ConfigDirFailure,
    source: ConfigDirSource,
) -> Text {
    let named = match source {
        ConfigDirSource::Flag => "named by --claude-config-dir".to_owned(),
        ConfigDirSource::Setting => {
            format!("named by claude-config-dir in ~/{NOTEBOOK_DIR}/config.toml")
        }
        ConfigDirSource::Default => "the default configuration directory".to_owned(),
    };
    let from_home = given == "~" || given.starts_with("~/");
    let relative = !from_home && std::path::Path::new(given).is_relative();
    let text = Text::new(format!(
        "{given} is not Claude Code's configuration directory: {}",
        config_dir_failure(failure)
    ))
    .note(if relative {
        format!("{named}; the full path is {path}")
    } else {
        named
    });
    let record = "run `anb setup --global --rules native --claude-config-dir <DIR>` with the directory `claude auth status` prints as `configDirectory`";
    match source {
        ConfigDirSource::Flag => text
            .note("Claude Code creates .claude.json in its configuration directory when it starts")
            .help("correct the directory; `claude auth status` prints the one Claude Code uses as `configDirectory`"),
        ConfigDirSource::Setting => text
            .note("Claude Code creates .claude.json in its configuration directory when it starts")
            .help(record),
        ConfigDirSource::Default => text
            .note("Claude Code creates ~/.claude.json when it starts")
            .help(format!("start Claude Code once, or {record}")),
    }
}

fn config_dir_failure(failure: ConfigDirFailure) -> &'static str {
    match failure {
        ConfigDirFailure::Missing => "it does not exist",
        ConfigDirFailure::NotADirectory => "it is not a directory",
        ConfigDirFailure::NoClaudeJson => "it holds no .claude.json",
    }
}

/// An agent as the wizard offers it: its name, and what it receives.
#[must_use]
pub fn agent_option(agent: Agent) -> (&'static str, &'static str) {
    match agent {
        Agent::ClaudeCode => ("Claude Code", "hooks, the skill, a block in CLAUDE.md"),
        Agent::Codex => ("Codex", "hooks, the skill, a block in AGENTS.md"),
        Agent::Pi => ("Pi", "an extension, the skill, a block in AGENTS.md"),
        Agent::AgentsMd => ("Another agent that reads AGENTS.md", "a block in AGENTS.md"),
    }
}

#[must_use]
pub fn forge_name(forge: Forge) -> &'static str {
    match forge {
        Forge::Github => "GitHub Actions",
        Forge::Gitlab => "GitLab CI",
    }
}

/// What the wizard found, one line for each file or directory it found
/// something by.
#[must_use]
pub fn found_note(found: &Found) -> String {
    let agents = found
        .agents_by_mark()
        .map(|(mark, agent)| (mark.to_owned(), agent_option(agent).0.to_owned()));
    let forges = found
        .forges_by_mark()
        .map(|(mark, forge)| (mark.to_owned(), forge_name(forge).to_owned()));
    let rows: Vec<(String, String)> = agents.chain(forges).collect();
    if rows.is_empty() {
        return "no agent and no CI".to_owned();
    }
    columns(&rows)
}

/// What a setup writes, one line for each file it changes, with what it
/// changes in a file other tools share.
#[must_use]
pub fn writes_note(files: &[SetupFile]) -> String {
    let rows: Vec<(String, String)> = files
        .iter()
        .filter(|file| !matches!(file.action, SetupAction::Unchanged | SetupAction::Kept))
        .map(|file| {
            let subject = match &file.target {
                Some(target) => format!("{} -> {target}", file.file),
                None => file.file.clone(),
            };
            let change = if file.action == SetupAction::Removed {
                "removed".to_owned()
            } else {
                file.facts
                    .iter()
                    .map(|fact| match fact {
                        SetupFact::HookEntries { events } => format!(
                            "{}; the rest of the file stays",
                            count(events.len(), "hook entry", "hook entries")
                        ),
                        SetupFact::Block => "one block between two markers".to_owned(),
                        fact => setup_fact(fact),
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            (subject, change)
        })
        .collect();
    columns(&rows)
}

/// `rows` as two columns, the second three spaces after the longest
/// entry of the first.
fn columns(rows: &[(String, String)]) -> String {
    let width = rows
        .iter()
        .map(|(first, _)| first.chars().count())
        .max()
        .unwrap_or_default()
        + 3;
    rows.iter()
        .map(|(first, second)| {
            if second.is_empty() {
                first.clone()
            } else {
                format!("{first:<width$}{second}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `anb setup` command line that installs `plan` without questions.
#[must_use]
pub fn setup_command(plan: &Plan) -> String {
    let mut words = vec!["anb setup".to_owned()];
    if plan.agents.is_empty() {
        words.push("--agent none".to_owned());
    }
    for agent in &plan.agents {
        let name = match agent {
            Agent::ClaudeCode => "claude-code",
            Agent::Codex => "codex",
            Agent::Pi => "pi",
            Agent::AgentsMd => "agents-md",
        };
        words.push(format!("--agent {name}"));
    }
    match plan.level {
        Some(Level::Full) => words.push("--level full".to_owned()),
        Some(Level::Session) => words.push("--level session".to_owned()),
        None => {}
    }
    match plan.rules {
        Some(RulesDelivery::List) => words.push("--rules list".to_owned()),
        Some(RulesDelivery::Native) => words.push("--rules native".to_owned()),
        Some(RulesDelivery::Off) => words.push("--rules off".to_owned()),
        None => {}
    }
    if plan.forges.is_empty() {
        words.push("--ci none".to_owned());
    }
    for forge in &plan.forges {
        let name = match forge {
            Forge::Github => "github",
            Forge::Gitlab => "gitlab",
        };
        words.push(format!("--ci {name}"));
    }
    if plan.git_hook {
        words.push("--git-hook".to_owned());
    }
    for file in &plan.extends {
        let quoted =
            shlex::try_quote(file).map_or_else(|_| file.clone(), std::borrow::Cow::into_owned);
        words.push(format!("--extends {quoted}"));
    }
    words.join(" ")
}

/// The reply of a migration: the records by place and type, the files of
/// 0.10 it removed, the settings it wrote, the installed parts it
/// rewrote, and `next`, the check to run.
fn migrated(migration: &Migration, next: String) -> Vec<Status> {
    let mut lines = vec![Status {
        word: "Migrated",
        subject: format!(
            "{} to format {}",
            count(migration.records.len(), "record", "records"),
            config::FORMAT
        ),
        facts: places(migration.records),
    }];
    lines.extend(removed_files(migration, "Removed"));
    lines.push(Status {
        word: "Wrote",
        subject: migration.settings.to_owned(),
        facts: settings_written(migration.min_version, migration.fields),
    });
    lines.extend(set_up(&[], false, migration.parts, false));
    lines.push(Status {
        word: "Next",
        subject: next,
        facts: Vec::new(),
    });
    lines
}

/// The files of 0.10 a migration removes, under `word`.
fn removed_files(migration: &Migration, word: &'static str) -> Option<Status> {
    (!migration.removed.is_empty()).then(|| Status {
        word,
        subject: count(migration.removed.len(), "file of 0.10", "files of 0.10"),
        facts: migration.removed.to_vec(),
    })
}

/// The count of `records` of each type in each place that holds one.
fn places(records: &[Rewrite]) -> Vec<String> {
    let places = [
        (Place::Shared, "working set"),
        (Place::Archive, "archive"),
        (Place::Local, "local"),
        (Place::LocalArchive, "local archive"),
    ];
    let mut facts = Vec::new();
    for (place, label) in places {
        let filed: Vec<&Rewrite> = records
            .iter()
            .filter(|found| found.place == place)
            .collect();
        if filed.is_empty() {
            continue;
        }
        let of = |record_type: Type, one, many| {
            count(
                filed
                    .iter()
                    .filter(|found| found.record_type == record_type)
                    .count(),
                one,
                many,
            )
        };
        facts.push(format!(
            "{label}: {}, {}, {}, {}",
            of(Type::Task, "task", "tasks"),
            of(Type::Rule, "rule", "rules"),
            of(Type::Decision, "decision", "decisions"),
            of(Type::Note, "note", "notes"),
        ));
    }
    facts
}

/// What the reply of `anb migrate` reads from a migration.
struct Migration<'a> {
    records: &'a [Rewrite],
    settings: &'a str,
    min_version: Option<&'a Version>,
    fields: &'a [String],
    removed: &'a [String],
    directories: &'a [String],
    files: &'a [FileText],
    parts: &'a [SetupFile],
}

/// What `anb migrate --dry-run` prints: the changes made to every record
/// once, then each record with its move and the changes of its own, the
/// files and directories removed, the files written, the installed parts
/// rewritten, and the totals the migration would reply with.
fn migration_plan(migration: &Migration) -> Vec<Status> {
    let mut lines: Vec<Status> = every_record(migration.records).into_iter().collect();
    lines.extend(migration.records.iter().map(|found| {
        let mut facts = if found.from == found.to {
            vec![found.to.clone()]
        } else {
            vec![format!("from: {}", found.from), format!("to: {}", found.to)]
        };
        facts.extend(
            found
                .changes
                .iter()
                .filter(|change| !change.is_uniform())
                .map(field_change),
        );
        Status {
            word: "Migrating",
            subject: found.record.to_string(),
            facts,
        }
    }));
    lines.extend(removed_files(migration, "Removing"));
    if !migration.directories.is_empty() {
        lines.push(Status {
            word: "Removing",
            subject: count(migration.directories.len(), "directory", "directories"),
            facts: migration.directories.to_vec(),
        });
    }
    lines.extend(migration.files.iter().map(|file| Status {
        word: "Writing",
        subject: file.path.clone(),
        facts: file.text.lines().map(str::to_owned).collect(),
    }));
    lines.push(Status {
        word: "Writing",
        subject: migration.settings.to_owned(),
        facts: settings_written(migration.min_version, migration.fields),
    });
    lines.extend(set_up(&[], false, migration.parts, true));
    lines.push(Status {
        word: "Summary",
        subject: format!(
            "{} to migrate to format {}",
            count(migration.records.len(), "record", "records"),
            config::FORMAT
        ),
        facts: places(migration.records),
    });
    lines
}

/// The changes the mapping makes to every record that has the field, said
/// once for the whole migration; none when no record has such a field.
fn every_record(records: &[Rewrite]) -> Option<Status> {
    let mut dropped: Vec<&str> = Vec::new();
    let mut state = false;
    let mut renamed: Vec<(&str, &str)> = Vec::new();
    let mut linked: Vec<&str> = Vec::new();
    let changes = records
        .iter()
        .flat_map(|found| &found.changes)
        .filter(|change| change.is_uniform());
    for change in changes {
        match change {
            FieldChange::Dropped { field, .. } if field == "state" => state = true,
            FieldChange::Dropped { field, .. } => push_once(&mut dropped, field.as_str()),
            FieldChange::Renamed { field, to } => {
                push_once(&mut renamed, (field.as_str(), to.as_str()));
            }
            FieldChange::Linked { field, .. } => push_once(&mut linked, field.as_str()),
            FieldChange::Tagged { .. } | FieldChange::Bound { .. } => {}
        }
    }
    let mut facts = Vec::new();
    if !dropped.is_empty() {
        facts.push(format!("{}: dropped", dropped.join(", ")));
    }
    if state {
        facts.push("state: dropped where the directory or the assignee says it".to_owned());
    }
    if !renamed.is_empty() {
        let (fields, names): (Vec<&str>, Vec<&str>) = renamed.into_iter().unzip();
        facts.push(format!("{}: now {}", fields.join(", "), names.join(", ")));
    }
    if !linked.is_empty() {
        facts.push(format!("{}: now items of links", linked.join(", ")));
    }
    (!facts.is_empty()).then(|| Status {
        word: "Migrating",
        subject: "every record".to_owned(),
        facts,
    })
}

fn push_once<T: PartialEq>(items: &mut Vec<T>, item: T) {
    if !items.contains(&item) {
        items.push(item);
    }
}

fn field_change(change: &FieldChange) -> String {
    match change {
        FieldChange::Dropped { field, .. } => format!("{field}: dropped"),
        FieldChange::Renamed { field, to } => format!("{field}: now {to}"),
        FieldChange::Tagged { field, tag } => format!("{field}: now the tag {tag}"),
        FieldChange::Linked { field, target } => format!("{field}: now a link to {target}"),
        FieldChange::Bound { field, binding } => format!("{field}: now the binding {binding}"),
    }
}

/// What a migration writes into `config.toml`: the version it requires,
/// then the fields it declares.
fn settings_written(min_version: Option<&Version>, fields: &[String]) -> Vec<String> {
    min_version
        .map(|version| format!("min-version = \"{version}\""))
        .into_iter()
        .chain(declared(fields))
        .collect()
}

/// The fact of the fields a settings file declares, if it declares any.
fn declared(fields: &[String]) -> Vec<String> {
    if fields.is_empty() {
        return Vec::new();
    }
    let declared = if fields.len() == 1 {
        "field declared"
    } else {
        "fields declared"
    };
    vec![format!(
        "{} {declared}: {}",
        number(fields.len()),
        fields.join(", ")
    )]
}

fn bound(record: &Name, binding: &Written, replaced: Option<&Replaced>) -> Status {
    let mut facts = vec![format!("path: {}", binding.path)];
    facts.extend(
        binding
            .checksum
            .iter()
            .map(|checksum| format!("checksum: {checksum}")),
    );
    facts.extend(replaced.map(|replaced| match replaced {
        Replaced::Checksum(checksum) => format!("replaces checksum: {checksum}"),
        Replaced::Path(path) => format!("replaces path: {path}"),
    }));
    Status {
        word: "Bound",
        subject: record.to_string(),
        facts,
    }
}

fn record_moved(record: &Name, from: &str, to: &str, git: GitChange) -> Status {
    Status {
        word: "Moved",
        subject: record.to_string(),
        facts: vec![
            format!("from: {from}"),
            format!("to: {to}"),
            format!(
                "git: {}",
                match git {
                    GitChange::NewFile => "a new file; it reaches the team when it is committed",
                    GitChange::DeletedFile =>
                        "a deleted file; earlier commits still contain the record",
                    GitChange::Nothing => "nothing; neither place is committed",
                }
            ),
        ],
    }
}

/// The facts of a started task: its file, whose it is, its branch and
/// its next step.
fn started(
    file: &str,
    assignee: Option<&str>,
    branch: Option<&str>,
    branch_written: bool,
    next_step: Option<&NextStep>,
) -> Vec<String> {
    let mut facts = vec![file.to_owned()];
    facts.extend(assignee.map(|assignee| format!("assignee: {assignee}")));
    facts.extend(branch.map(|branch| {
        if branch_written {
            format!("branch: {branch}, written to the task")
        } else {
            format!("branch: {branch}")
        }
    }));
    facts.extend(next_step.map(|step| {
        format!(
            "next step ({} of {}): {}",
            step.position, step.count, step.text
        )
    }));
    facts
}

/// A binding `anb add` wrote, with the checksum of its lines.
fn written(binding: &Written) -> Status {
    Status {
        word: "Bound",
        subject: binding.path.clone(),
        facts: binding
            .checksum
            .iter()
            .map(|checksum| format!("checksum: {checksum}"))
            .collect(),
    }
}

fn archived(record: &Name, file: &str, referrers: &[Name]) -> Status {
    let mut facts = vec![file.to_owned()];
    if !referrers.is_empty() {
        let names: Vec<String> = referrers.iter().map(ToString::to_string).collect();
        let refer = if referrers.len() == 1 {
            "refers"
        } else {
            "refer"
        };
        facts.push(format!(
            "{} in the working set {refer} to it: {}",
            count(referrers.len(), "record", "records"),
            joined(&names)
        ));
    }
    Status {
        word: "Archived",
        subject: record.to_string(),
        facts,
    }
}

fn closed(
    record: &Name,
    file: &str,
    kept: &[Name],
    archived: &[Name],
    files: Option<&WorkingFiles>,
) -> Vec<Status> {
    let mut lines = vec![Status {
        word: "Closed",
        subject: record.to_string(),
        facts: vec![file.to_owned()],
    }];
    lines.extend(kept.iter().map(|kept| Status {
        word: "Kept",
        subject: kept.to_string(),
        facts: vec!["it names this task and stays in the working set".to_owned()],
    }));
    lines.extend(archived.iter().map(|archived| Status {
        word: "Archived",
        subject: archived.to_string(),
        facts: Vec::new(),
    }));
    lines.extend(files.map(|files| Status {
        word: "Kept",
        subject: format!("{}/", files.directory),
        facts: vec![format!(
            "{}, {}",
            count(files.count, "file", "files"),
            size(files.bytes)
        )],
    }));
    lines
}

/// A size the way cargo prints one, as in `Packaged 9 files, 67.9KiB`:
/// the largest power of 1024 the size reaches, at most EiB, with one
/// decimal; below 1KiB the bytes with no decimal.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]
fn size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let bytes = bytes as f32;
    let unit = ((bytes.log2() / 10.0) as usize).min(UNITS.len() - 1);
    let size = bytes / 1024_f32.powi(unit as i32);
    if unit == 0 {
        format!("{size}{}", UNITS[unit])
    } else {
        format!("{size:.1}{}", UNITS[unit])
    }
}

/// A log entry as a reply shows it: the date, the author and the agent,
/// the text, and each further line of the text indented as the log
/// indents it.
fn entry_lines(entry: &Entry) -> Vec<String> {
    let who = match &entry.agent {
        Some(agent) => format!("{}/{agent}", entry.author),
        None => entry.author.clone(),
    };
    let mut lines = entry.text.lines().filter(|line| !line.trim().is_empty());
    let mut facts = vec![format!(
        "{} {who}: {}",
        entry.date,
        lines.next().unwrap_or_default()
    )];
    facts.extend(lines.map(|line| format!("  {line}")));
    facts
}

/// The warning a reply ends with, if any.
#[must_use]
pub fn reply_warning(reply: &Reply) -> Option<String> {
    match reply {
        Reply::Closed { unchecked, .. } if *unchecked > 0 => Some(if *unchecked == 1 {
            "1 step is unchecked".to_owned()
        } else {
            format!("{} steps are unchecked", number(*unchecked))
        }),
        Reply::Migrated { dry_run: true, .. } => Some("--dry-run: nothing was written".to_owned()),
        Reply::SetUp { check: true, .. } => Some("--check: nothing was written".to_owned()),
        _ => None,
    }
}

/// The lines `anb show` prints above a record's file, each a label and a
/// value.
#[must_use]
pub fn shown(view: &View) -> Vec<String> {
    let mut lines = vec![
        format!("type: {}", view.record_type.word()),
        format!("file: {}", view.file),
    ];
    for binding in &view.bindings {
        lines.push(format!(
            "bound to: {}{}",
            binding.path,
            binding_status(binding)
        ));
    }
    for target in &view.links_to {
        lines.push(format!("links to: {}{}", target.record, mark(target.place)));
    }
    for referrer in &view.superseded_by {
        lines.push(format!(
            "superseded by: {}{}",
            referrer.record,
            mark(Some(referrer.place))
        ));
    }
    for referrer in &view.named_by {
        lines.push(format!(
            "named by: {}{}",
            referrer.record,
            mark(Some(referrer.place))
        ));
    }
    for referrer in &view.records {
        lines.push(format!(
            "records: {}{}",
            referrer.record,
            mark(Some(referrer.place))
        ));
    }
    for file in &view.files {
        lines.push(format!(
            "files: {} ({})",
            file.path,
            count(file.size, "byte", "bytes")
        ));
    }
    lines
}

/// What follows a binding's path in `anb show`: nothing when it passes.
fn binding_status(binding: &BindingStatus) -> String {
    match binding.status.as_str() {
        "unchanged" => String::new(),
        "moved" => format!(" (moved to {})", joined(&binding.to)),
        "modified" if !binding.to.is_empty() => {
            format!(" (modified, now in {})", joined(&binding.to))
        }
        status => format!(" ({status})"),
    }
}

/// The mark of a record outside the working set; `None` is a name no
/// record has.
fn mark(place: Option<Place>) -> &'static str {
    match place {
        Some(Place::Shared) => "",
        Some(Place::Archive | Place::LocalArchive) => " (archived)",
        Some(Place::Local) => " (local)",
        None => " (no record)",
    }
}

/// One line of `anb list`: the name, two spaces and the title, and the
/// mark of an archived record.
#[must_use]
pub fn listed_record(name: &Name, title: &str, place: Place) -> String {
    format!("{name}  {title}{}", mark(Some(place)))
}

/// The last line of `anb list`: how many records it printed, and how many
/// the limit left out.
#[must_use]
pub fn listed_count(printed: usize, left_out: usize, record_type: Option<Type>) -> String {
    let (one, many) = match record_type {
        None => ("record", "records"),
        Some(Type::Task) => ("task", "tasks"),
        Some(Type::Rule) => ("rule", "rules"),
        Some(Type::Decision) => ("decision", "decisions"),
        Some(Type::Note) => ("note", "notes"),
    };
    let printed = count(printed, one, many);
    if left_out == 0 {
        return printed;
    }
    format!("{printed}, {} more: pass --limit", number(left_out))
}

/// The help of a migration refused for uncommitted changes.
const UNCOMMITTED_HELP: &str =
    "commit these files first, so that git can undo what the migration changes in them";

/// The help of a migration refused because git failed.
const GIT_FAILED_HELP: &str = "run `git status` in the project to see what git reports; once it succeeds, run `anb migrate` again";

/// The help of a command refused, or of an answer built from every file,
/// because git failed.
const GIT_FAILED_HELP_AGAIN: &str = "run `git status` in the project to see what git reports; once it succeeds, run the command again";

/// The `detail` of `git-failed` when git did not start, with the system's
/// `reason` as it gave it.
#[must_use]
pub fn git_did_not_start(reason: &str) -> String {
    format!("git did not start: {reason}")
}

/// The help of `anb setup --git-hook` refused outside a git repository.
const NO_REPOSITORY_FOR_HOOK_HELP: &str = "put the project in a git repository with `git init`, then run the same setup again; or run setup without `--git-hook`";

/// The help of a migration refused outside a git repository.
const NO_REPOSITORY_HELP: &str = "put the project in a git repository and commit it first, so that git can undo what the migration changes in the committed files";

/// The help of a move refused for references that would break.
const MOVE_REFERENCES: &str = "move those records in the same command, or remove the references";

/// One note for each record that refers to another: how it does.
fn referred(referrers: &[Referrer]) -> Vec<String> {
    let lines = referrers.iter().map(|referral| match referral.reference {
        Reference::Mention => format!("{} mentions it in its body", referral.record),
        reference => format!("{} names it in {}", referral.record, field_of(reference)),
    });
    listed(lines, referrers.len(), "record", "records")
}

fn local_targets(name: &Name, targets: &[Name]) -> Text {
    let names: Vec<String> = targets.iter().map(ToString::to_string).collect();
    let command = format!("`anb move {name} {} --shared`", names.join(" "));
    if let [target] = targets {
        return Text::new(format!(
            "{name} refers to {target}, which exists only under local/"
        ))
        .help(format!("move both: {command}"));
    }
    let mut text = Text::new(format!(
        "{name} refers to {} records that exist only under local/",
        number(targets.len())
    ))
    .help(format!("move them together: {command}"));
    text.notes = listed(names.into_iter(), targets.len(), "record", "records");
    text
}

fn targets_left_behind(name: &Name, targets: &[Name], global: bool) -> Text {
    let of = notebook_of(global);
    let mut text = match targets {
        [target] => Text::new(format!("{name} refers to {target}, a record of {of}")),
        _ => Text::new(format!(
            "{name} refers to {} records of {of}",
            number(targets.len())
        )),
    };
    if targets.len() > 1 {
        text.notes = listed(
            targets.iter().map(ToString::to_string),
            targets.len(),
            "record",
            "records",
        );
    }
    text.help(MOVE_REFERENCES)
}

/// The notebook a move into or out of the global notebook leaves records in.
fn notebook_of(global: bool) -> &'static str {
    if global {
        "the global notebook"
    } else {
        "this project"
    }
}

fn undeclared_field(field: &str, record_type: Type, declared: &[String], settings: &str) -> Text {
    let kind = record_type.word();
    let note = if declared.is_empty() {
        format!("no field is declared for a {kind}")
    } else {
        format!("the declared fields for a {kind}: {}", joined(declared))
    };
    Text::new(format!("`{field}` is not a declared field"))
        .note(note)
        .help(format!("declare it under [fields.{field}] in {settings}"))
}

fn ambiguous_binding(record: &Name, path: &str, bindings: &[String], failing: bool) -> Text {
    let kind = if failing {
        "failing bindings"
    } else {
        "bindings"
    };
    let mut text = Text::new(format!(
        "{record} has {} {kind} to {path}",
        number(bindings.len())
    ))
    .help(if failing {
        "pass --replace with the lines of the one to replace"
    } else {
        "name the binding with its lines"
    });
    text.notes = listed(
        bindings.iter().cloned(),
        bindings.len(),
        "binding",
        "bindings",
    );
    text
}

/// The summary of a check: its counts, and how many errors `--fix` repairs.
#[must_use]
pub fn summary(
    records: usize,
    bindings: usize,
    errors: usize,
    warnings: usize,
    fixable: usize,
) -> Status {
    let found = if errors == 0 && warnings == 0 {
        "no errors".to_owned()
    } else {
        format!(
            "{}, {}",
            count(errors, "error", "errors"),
            count(warnings, "warning", "warnings")
        )
    };
    let mut facts = Vec::new();
    if fixable > 0 {
        facts.push(format!(
            "{} can be fixed with `anb check --fix`",
            count(fixable, "error", "errors")
        ));
    }
    Status {
        word: "Summary",
        subject: format!(
            "{}, {}: {found}",
            count(records, "record", "records"),
            count(bindings, "binding", "bindings")
        ),
        facts,
    }
}

/// The reply line of one repair `--fix` made.
#[must_use]
pub fn fixed(change: &Change) -> Status {
    let fact = match &change.repair {
        Repair::Rewritten { old, new } => format!("{old} -> {new}"),
        Repair::Checksum { checksum, .. } => format!("checksum: {checksum}"),
        Repair::Archived { by } => format!("archived: superseded by {by}"),
    };
    Status {
        word: "Fixed",
        subject: change.record.to_string(),
        facts: vec![fact],
    }
}

fn update_failed(command: &str, code: Option<i32>, detail: Option<&str>) -> Text {
    match (code, detail) {
        (Some(code), _) => Text::new(format!("`{command}` exited with code {code}")),
        (None, Some(detail)) => Text::new(format!("`{command}` did not start")).note(detail),
        (None, None) => Text::new(format!("`{command}` was stopped before it exited")),
    }
}

/// The line before the package manager's own output: the command
/// `anb update` starts.
#[must_use]
pub fn running(command: &[String]) -> Status {
    Status {
        word: "Running",
        subject: command.join(" "),
        facts: Vec::new(),
    }
}

/// The question that offers to install the version a notebook requires.
#[must_use]
pub fn offer_question(requirement: &Requirement) -> String {
    let Requirement {
        required, version, ..
    } = requirement;
    format!("Update anb from {version} to {required}?")
}

/// What the option that installs shows beside itself.
#[must_use]
pub fn offer_hint(command: &[String]) -> String {
    format!("runs {}", command.join(" "))
}

/// `words` as a POSIX shell reads them back, each quoted where it needs it.
fn shell_words(words: &[String]) -> String {
    shlex::try_join(words.iter().map(String::as_str)).unwrap_or_else(|_| words.join(" "))
}

fn unknown_install(path: &str, version: &Version) -> Text {
    let text = Text::new("anb update does not recognize this install");
    let text = if path.is_empty() {
        text
    } else {
        text.note(format!("this anb is {path}"))
    };
    text.help(install_by_hand(version))
}

/// The words of `unsupported-update`. `method` is a name of
/// [`install::RunOnce::name`] or [`install::Configured::name`]; a name
/// neither gives reads as an install anb does not recognize.
fn unsupported_update(method: &str, path: &str, lockfile: Option<&str>, version: &Version) -> Text {
    const CACHED: &str = "anb update does not update cached installs";
    let package = install::package(version);
    let (headline, help) = match (lockfile, method) {
        (Some(lockfile), _) => (
            "anb update does not update installs pinned by a lockfile",
            format!(
                "install `{package}` with your package manager in {}",
                std::path::Path::new(lockfile)
                    .parent()
                    .unwrap_or(std::path::Path::new(""))
                    .display()
            ),
        ),
        (None, "npx") => (CACHED, format!("run `npx --yes {package}`")),
        (None, "pnpm dlx") => (CACHED, format!("run `pnpm dlx {package}`")),
        (None, "bunx") => (CACHED, format!("run `bunx --package {package} anb`")),
        (None, "yarn dlx") => (CACHED, format!("run `yarn dlx --package {package} anb`")),
        (None, "mise") => (
            "anb update does not change mise configuration",
            format!(
                "set the version of `{}` to `{version}` in your mise configuration",
                install::PACKAGE
            ),
        ),
        (None, _) => return unknown_install(path, version),
    };
    Text::new(headline)
        .note(format!("this anb is {path}"))
        .help(help)
}

/// The headline of every message of a `min-version` the running anb does
/// not meet.
fn requires(required: &Version, version: &Version) -> String {
    format!("this notebook requires anb {required} or newer; running anb {version}")
}

/// The help that installs `required`: `anb update` where anb can tell how
/// it was installed, which a `command` shows, else the package to install.
fn install_help(required: &Version, command: Option<&Vec<String>>) -> String {
    match command {
        Some(_) => format!("run `anb update {required}`"),
        None => install_by_hand(required),
    }
}

/// The help that names the package to install where anb cannot tell how
/// it was installed.
fn install_by_hand(version: &Version) -> String {
    format!(
        "install `{}` with your package manager",
        install::package(version)
    )
}

fn bad_config(file: &SettingsFile, directory: &str, problem: &ConfigProblem) -> Text {
    let path = settings::path(file, directory);
    let team = settings::path(&SettingsFile::Team, directory);
    match problem {
        ConfigProblem::BadValue {
            key,
            value,
            form,
            applies,
        } => {
            let refused = match (form, value) {
                (config::Form::Count { min }, Value::Integer(number))
                    if *number >= i64::from(*min) =>
                {
                    "the number is too large".to_owned()
                }
                _ => format!("expected {}", setting_form(*form)),
            };
            Text::new(format!("{key} cannot be \"{}\"", value_words(value)))
                .note(match applies {
                    Some(applies) => format!("{refused}; {} applies", value_words(applies)),
                    None if *form == config::Form::Version => {
                        format!("{refused}; no version is required")
                    }
                    None => refused,
                })
                .help("correct the setting")
        }
        ConfigProblem::NotASetting { key } => {
            Text::new(format!("{key} is not a setting")).help("correct the setting")
        }
        ConfigProblem::Ignored { key } if *file == SettingsFile::Local => Text::new(format!(
            "{key} is set by the team and is ignored in local/config.toml"
        ))
        .help(format!("set it in {team}")),
        ConfigProblem::Ignored { key } => {
            Text::new(format!("{key} is ignored in an extended file"))
                .help(format!("set it in {team}"))
        }
        ConfigProblem::GlobalOnly { key } => Text::new(format!(
            "{key} is ignored outside ~/{NOTEBOOK_DIR}/config.toml"
        ))
        .help("remove it from this file; `anb setup --global --claude-config-dir <DIR>` sets the directory anb links into"),
        ConfigProblem::Redeclared { field, first } => {
            Text::new(format!("{path} declares {field} differently from {first}"))
                .note(format!("the declaration in {path} applies"))
                .help(format!(
                    "declare the field the same way in both files, or once in {team}"
                ))
        }
        ConfigProblem::Missing => Text::new(format!("{path} is not found"))
            .note(format!("extends in {team} names it"))
            .help("correct the path in extends, or add the file"),
        ConfigProblem::Malformed { line } => Text::new(format!("{path} is not valid TOML"))
            .note(format!(
                "reading stopped at line {line}; no setting of this file applies"
            ))
            .help("correct the file"),
        ConfigProblem::Unreadable => Text::new(format!("{path} cannot be read"))
            .help("make the file readable, then run the command again"),
    }
}

fn no_frontmatter(file: &str) -> Text {
    Text::new(format!("{file} does not begin with a frontmatter block")).help(
        "a record begins with a line of three hyphens, its fields, and a second line of three hyphens",
    )
}

fn bad_frontmatter(form: Form) -> Text {
    Text::new("the frontmatter is not a list of fields")
        .label(format!("expected {}", form_words(form)))
        .help(frontmatter_help(form))
}

fn bad_name(file: &str) -> Text {
    Text::new(format!("{file} is not named <word>.<slug>.md"))
        .help("rename the file; a name is lowercase letters, digits and hyphens after one dot")
}

fn duplicate_name(name: &Name, files: &[String]) -> Text {
    let mut text = Text::new(format!("{} are named {name}", records(files.len())))
        .help("rename one; a name is unique across the working set, the archive and local");
    text.notes = listed(files.iter().cloned(), files.len(), "file", "files");
    text
}

/// `settings` is the notebook's settings file; `None` for a key that cannot
/// name a field, where it is called config.toml.
fn unknown_field(field: &str, near: Option<&str>, settings: Option<&str>) -> Text {
    let text = Text::new(format!("`{field}` is not a field"))
        .label("neither built in nor declared in config.toml");
    match near {
        Some(near) if BUILT_IN_FIELDS.contains(&near) => {
            text.help(format!("a built-in field has a similar name: `{near}`"))
        }
        Some(near) => text.help(format!("a declared field has a similar name: `{near}`")),
        None => text.help(format!(
            "declare it under [fields.{field}] in {}",
            settings.unwrap_or("config.toml")
        )),
    }
}

fn misplaced_field(field: &str, record_type: Type, declared_on: Option<&[String]>) -> Text {
    let text = Text::new(format!("a {} has no {field} field", record_type.word()));
    match declared_on {
        Some(types) => text
            .note(format!("{field} is declared for {}", joined(types)))
            .help("remove it, or declare it for this type in config.toml"),
        None => text.help("remove it"),
    }
}

fn missing_mention(target: &Name) -> Text {
    Text::new(format!(
        "the body mentions {target}, and no record has that name"
    ))
    .help("correct the name, or put it in backticks if it is a quotation")
}

fn local_reference(target: &str) -> Text {
    Text::new(format!(
        "a committed record refers to {target}, which exists only under local/"
    ))
    .help("add the target to the shared notebook, or remove the reference")
}

fn cycle(reference: Reference, names: &[Name]) -> Text {
    let names: Vec<String> = names.iter().map(ToString::to_string).collect();
    Text::new(format!("{} forms a cycle", field_of(reference)))
        .note(names.join(" -> "))
        .help("remove one of these references")
}

fn superseded(by: &Name) -> Text {
    Text::new(format!(
        "the record is superseded by {by} and is still in the working set"
    ))
    .help("`anb check --fix` archives it")
}

fn superseded_twice(target: &Name, superseders: usize) -> Text {
    let mut text = Text::new(format!(
        "{target} is superseded by {}",
        records(superseders)
    ))
    .help("decide between them, then write one decision that supersedes both, or archive one");
    text.also = Some("superseded here as well".to_owned());
    text
}

fn rules_over_limit(settings: &str, size: usize, limit: usize, rules: usize) -> Text {
    let note = if rules == 1 {
        "1 rule has no paths, so every session lists it".to_owned()
    } else {
        format!(
            "{} rules have no paths, so every session lists all of them",
            number(rules)
        )
    };
    Text::new(format!(
        "the titles of the rules without paths total {} characters; the limit is {}",
        number(size),
        number(limit)
    ))
    .note(note)
    .help(format!(
        "bind a rule to the paths it concerns, archive a rule that no longer applies, or raise {} in {settings}",
        config::RULES_LIMIT_KEY
    ))
}

fn shared_branch(other: &Name, branch: &str) -> Text {
    Text::new(format!("{other} names the branch {branch} as well")).help(
        "a session on this branch cannot tell which task is current; remove the branch from one",
    )
}

/// `settings` is the file that declares the field, for a declared field.
fn bad_value(
    field: &str,
    value: &str,
    form: Form,
    values: &[String],
    settings: Option<&str>,
) -> Text {
    let text = Text::new(format!("{field} cannot be \"{value}\""));
    if form == Form::OneOf {
        return text
            .label(format!("expected one of {}", joined(values)))
            .help(format!(
                "use one of these values, or add this one to the values of [fields.{field}] in {}",
                settings.unwrap_or("config.toml")
            ));
    }
    text.label(format!("expected {}", form_words(form)))
        .help("correct the value")
}

fn bad_binding(problem: &BadBinding) -> Text {
    match problem {
        BadBinding::NotABinding => Text::new("this is not a binding")
            .label("expected a path or a pattern, or a mapping with `path` and `checksum`")
            .help("`anb bind` writes a binding"),
        BadBinding::TrailingSlash { pattern } => Text::new("the pattern ends in a slash")
            .label(format!("a directory is written {pattern}"))
            .help("`anb check --fix` rewrites it"),
        BadBinding::Url => Text::new("a URL is not a binding")
            .label("a URL belongs in links")
            .help("move it to links"),
    }
}

fn moved(
    record: &Name,
    record_type: Type,
    from: &str,
    places: &[Location],
    more: usize,
    renamed: Option<&Renamed>,
) -> Text {
    let kind = record_type.word();
    if let Some(renamed) = renamed {
        let what = if renamed.to.ends_with("/**") {
            "directory"
        } else {
            "file"
        };
        return Text::new(format!("the bound {what} was renamed"))
            .label(format!("now {}", renamed.to))
            .note(format!(
                "renamed in {}, {}% similar",
                commit(&renamed.commit),
                renamed.similarity
            ))
            .help(format!(
                "`anb check --fix` rewrites the path; read the {kind} first if the rename changed what it covers"
            ))
            .concise(format!("the bound {what} was renamed to {}", renamed.to));
    }
    if let ([place], 0) = (places, more) {
        let now = place.path_with_lines();
        return Text::new("the bound lines are in another file")
            .label(format!("now {now}"))
            .help("`anb check --fix` rewrites the binding")
            .concise(format!("the bound lines are in {now}"));
    }
    let mut text = Text::new(format!(
        "the bound lines are in {} files",
        number(places.len() + more)
    ));
    text.notes = listed(
        places.iter().map(Location::path_with_lines),
        places.len() + more,
        "place",
        "places",
    );
    text.help(format!(
        "`anb bind {record} '<file>#L<first>-L<last>' --replace {from}` names the right one"
    ))
}

fn modified(
    record: &Name,
    record_type: Type,
    path: &str,
    renamed: Option<&Renamed>,
    changes: Option<&Changes>,
) -> Text {
    let kind = record_type.word();
    let mut text = match renamed {
        None => Text::new("the bound lines have changed")
            .label("no lines in the repository have this checksum"),
        Some(renamed) => Text::new("the bound lines have changed, and their file was renamed")
            .label(format!(
                "now in {}; no lines have this checksum",
                renamed.to
            ))
            .note(format!("renamed in {}", renamed.commit.id)),
    };
    if let Some(changes) = changes {
        if changes.count > 0 {
            let commits = changes
                .commits
                .iter()
                .map(|commit| format!("{} {}", self::commit(commit), commit.subject));
            let listed = listed(commits, changes.count, "commit", "commits").join("; ");
            text = text.note(format!(
                "{path} changed in {} since the {kind} was written: {listed}",
                count(changes.count, "commit", "commits")
            ));
        }
        text = text.help(format!(
            "`git diff {} HEAD -- {path}` shows the change",
            changes.since
        ));
    }
    text.help(format!(
        "if the {kind} still holds, run `anb bind {record} '{path}#L<first>-L<last>'`; otherwise edit it, supersede it or archive it"
    ))
}

fn deleted(record_type: Type, pattern: bool, removed_in: Option<&Commit>) -> Text {
    let kind = record_type.word();
    if pattern {
        return Text::new("the pattern matches no file")
            .help(format!("correct the pattern, or archive the {kind}"));
    }
    let text = Text::new("the bound file no longer exists").help(format!(
        "bind the {kind} to the code that replaced the file, or archive the {kind}"
    ));
    match removed_in {
        Some(removed_in) => text.label(format!("deleted in {}", commit(removed_in))),
        None => text,
    }
}

/// A commit as a diagnostic names it: `5b1f3c8a2 (Alice Baker, 2026-10-26)`.
fn commit(commit: &Commit) -> String {
    format!("{} ({}, {})", commit.id, commit.author, commit.date)
}

fn field_of(reference: Reference) -> &'static str {
    match reference {
        Reference::Task => "task",
        Reference::Supersedes => "supersedes",
        Reference::Link => "links",
        Reference::Mention => "the body",
    }
}

fn form_words(form: Form) -> &'static str {
    match form {
        Form::Field => {
            "a field as `name: value`, or a line of three hyphens that ends the frontmatter"
        }
        Form::OneLine => "a value on one line",
        Form::Text => "a value",
        Form::Quoted => "a value in double quotes",
        Form::List => "a list with one item on each line",
        Form::BareString => "a path, a name or a URL",
        Form::UniqueField => "each field once",
        Form::Date => "a date as YYYY-MM-DD",
        Form::Tags => "tags of lowercase letters, digits and hyphens, separated by commas",
        Form::Name => "a name as <word>.<slug>",
        Form::OneOf => "one of the declared values",
    }
}

fn frontmatter_help(form: Form) -> &'static str {
    match form {
        Form::Quoted => "write the value in double quotes",
        Form::OneLine => "write the value on one line",
        Form::List => "write each item on its own line, after two spaces and a hyphen",
        Form::BareString => "write the link as a path, a name or a URL",
        Form::UniqueField => "remove one of the two fields",
        _ => {
            "write each field as `name: value`, and end the frontmatter with a line of three hyphens"
        }
    }
}

fn setting_form(form: config::Form) -> String {
    match form {
        config::Form::Boolean => "true or false".to_owned(),
        config::Form::Count { min } => format!("a whole number, {min} or more"),
        config::Form::OneOf(words) => format!("one of {}", joined(words)),
        config::Form::Paths => "a list of paths inside the repository".to_owned(),
        config::Form::Warnings(codes) => format!("a list of warning codes: {}", joined(codes)),
        config::Form::FieldName => {
            "a name of lowercase letters, digits and hyphens that no built-in field has".to_owned()
        }
        config::Form::Declaration => "a table with `on` and, optionally, `values`".to_owned(),
        config::Form::Types(words) => format!("a list of record types: {}", joined(words)),
        config::Form::Version => "a version such as 0.12.0".to_owned(),
        config::Form::Directory => "an absolute path or a path that starts with ~/".to_owned(),
        config::Form::Values => "a list of one-line strings".to_owned(),
    }
}

/// A settings value as the file writes it.
fn value_words(value: &Value) -> String {
    match value {
        Value::Boolean(flag) => flag.to_string(),
        Value::Integer(number) => number.to_string(),
        Value::Float(number) => number.to_string(),
        Value::String(text) | Value::Datetime(text) => text.clone(),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(value_words).collect::<Vec<_>>().join(", ")
        ),
        Value::Table(table) => format!(
            "{{ {} }}",
            table
                .iter()
                .map(|(key, value)| format!("{key} = {}", value_words(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The session-start text: the current task, the rules that name no path,
/// this machine's rules, a global notebook still of format 1 and the
/// errors of the check, a blank line between parts. `directory` is the
/// notebook's, from the repository root. A `requirement` the running anb
/// does not meet opens the text.
#[must_use]
pub fn session_start(
    session: &Session,
    directory: &str,
    requirement: Option<&Requirement>,
) -> Vec<String> {
    SessionText::new(
        session,
        directory,
        &MissingLinks::default(),
        requirement,
        &[],
    )
    .lines()
}

/// The links that should hand rules to the harness and are not there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MissingLinks {
    pub count: usize,
    /// Where the link to the global notebook's rules goes, when it is
    /// among them.
    pub global: Option<MissingGlobalLink>,
}

/// The configuration directory, from `~` inside the home directory, of
/// the session that misses the link to the global notebook's rules; and
/// the one `anb setup` links into, when it is another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingGlobalLink {
    pub config_dir: String,
    pub setup_config_dir: Option<String>,
}

/// The session-start text a hook prints in at most `cap` characters, with
/// the lines that name the `missing` links that hand rules to the
/// harness, and the lines of [`git_failed_lines`] after the rules when git
/// failed. Over the cap, the task's log gives way first, from
/// its oldest entry to the end of its last, and then the rules from the
/// last, counted in one line. The part of the `requirement` and the git
/// lines are never cut.
#[must_use]
pub fn hook_session_start(
    session: &Session,
    directory: &str,
    missing: &MissingLinks,
    requirement: Option<&Requirement>,
    git_failed: &[String],
    cap: usize,
) -> Vec<String> {
    let mut text = SessionText::new(session, directory, missing, requirement, git_failed);
    loop {
        let lines = text.lines();
        let over = printed_length(&lines).saturating_sub(cap);
        if over == 0 || !(shorten_log(&mut text.session.task, over) || text.leave_out_rule()) {
            return lines;
        }
    }
}

/// The session-start text with the first `shown_rules` rules listed: the
/// shared ones, then those under `local/rules/`, then the global
/// notebook's.
struct SessionText<'a> {
    session: Session,
    directory: &'a str,
    missing: &'a MissingLinks,
    requirement: Option<&'a Requirement>,
    git_failed: &'a [String],
    shown_rules: usize,
}

impl<'a> SessionText<'a> {
    fn new(
        session: &Session,
        directory: &'a str,
        missing: &'a MissingLinks,
        requirement: Option<&'a Requirement>,
        git_failed: &'a [String],
    ) -> Self {
        Self {
            shown_rules: session.rules.len() + session.local.len() + session.global.len(),
            session: session.clone(),
            directory,
            missing,
            requirement,
            git_failed,
        }
    }

    fn leave_out_rule(&mut self) -> bool {
        let Some(fewer) = self.shown_rules.checked_sub(1) else {
            return false;
        };
        self.shown_rules = fewer;
        true
    }

    fn lines(&self) -> Vec<String> {
        let Self {
            session,
            directory,
            missing,
            requirement,
            git_failed,
            shown_rules,
        } = self;
        let mut lines = requirement
            .map(|requirement| requirement_lines(requirement, directory))
            .unwrap_or_default();
        lines.extend(current_task(&session.task));
        let shared = &session.rules[..session.rules.len().min(*shown_rules)];
        if !shared.is_empty() {
            lines.push(String::new());
            lines.push(format!(
                "Rules of this repository ({}). Each is a file in {directory}/rules/ that gives its reason.",
                number(session.rules.len())
            ));
            lines.extend(shared.iter().map(|title| rule_line(title)));
        }
        let personal: Vec<&String> = session
            .local
            .iter()
            .chain(&session.global)
            .take(shown_rules - shared.len())
            .collect();
        if !personal.is_empty() {
            lines.push(String::new());
            lines.push(format!(
                "Your rules ({}), from {directory}/local/rules/ and ~/{NOTEBOOK_DIR}/rules/.",
                number(session.local.len() + session.global.len())
            ));
            lines.extend(personal.iter().map(|title| rule_line(title)));
        }
        let rules = session.rules.len() + session.local.len() + session.global.len();
        if *shown_rules < rules {
            lines.push(format!(
                "{} more {}: `anb list rules`",
                number(rules - shown_rules),
                if rules - shown_rules == 1 {
                    "rule"
                } else {
                    "rules"
                }
            ));
        }
        if !git_failed.is_empty() {
            lines.push(String::new());
            lines.extend(git_failed.iter().cloned());
        }
        for place in &session.older_format {
            lines.push(String::new());
            lines.push(format!("The global notebook, {place}/, is format 1, so its rules are not listed. `anb migrate --global --dry-run` shows what migration changes."));
        }
        if missing.count > 0 {
            lines.push(String::new());
            lines.extend(missing_links(missing));
        }
        if let Some(errors) = session.errors.filter(|errors| *errors > 0) {
            lines.push(String::new());
            lines.push(format!(
                "Check: {}. Run `anb check`.",
                count(errors, "error", "errors")
            ));
        }
        lines
    }
}

/// The lines that name the `missing` links; `missing.count` is at least
/// one. `anb setup` links the global notebook's rules into the directory it
/// has recorded, so where the session runs Claude Code from another
/// directory, the lines name `anb setup` for the links in the repository
/// alone.
fn missing_links(missing: &MissingLinks) -> Vec<String> {
    let counted = if missing.count == 1 {
        "1 link for rules is missing.".to_owned()
    } else {
        format!("{} links for rules are missing.", number(missing.count))
    };
    match &missing.global {
        Some(MissingGlobalLink {
            config_dir,
            setup_config_dir: Some(setup_config_dir),
        }) => {
            let in_repository = match missing.count - 1 {
                0 => String::new(),
                1 => " Run `anb setup` for the link in this repository.".to_owned(),
                _ => " Run `anb setup` for the links in this repository.".to_owned(),
            };
            vec![
                format!("{counted}{in_repository}"),
                format!(
                    "anb setup links the global notebook's rules into {setup_config_dir}, not into {config_dir}, where this session runs."
                ),
                format!(
                    "To link them there, run `anb setup --global --rules native --claude-config-dir {config_dir}`."
                ),
            ]
        }
        Some(MissingGlobalLink {
            config_dir,
            setup_config_dir: None,
        }) => vec![
            format!("Run `anb setup`: {counted}"),
            format!("The link to the global notebook's rules is missing from {config_dir}/rules/."),
        ],
        None => vec![format!("Run `anb setup`: {counted}")],
    }
}

/// The part of the session-start text that tells the agent the notebook
/// requires a newer anb, and a blank line after it.
fn requirement_lines(requirement: &Requirement, directory: &str) -> Vec<String> {
    let Requirement {
        required,
        version,
        command,
    } = requirement;
    let ask = match command {
        Some(_) => format!(
            "  Ask the user to consent to the update; if they do, run `anb update {required} --yes`."
        ),
        None => format!(
            "  Ask the user to install `{}` with their package manager.",
            install::package(required)
        ),
    };
    vec![
        format!("agent-notebook: {}", requires(required, version)),
        format!(
            "  Leave the files under {directory}/ unchanged until anb is {required} or newer: {required} is the oldest anb that may write this notebook. Commands that read it still work."
        ),
        ask,
        String::new(),
    ]
}

/// The session-start text of a hook in a notebook of format 1, which this
/// anb does not read. `directory` is the notebook's, from the repository
/// root; `version` is the running anb's, which every teammate needs once
/// the notebook is migrated.
#[must_use]
pub fn older_format_session(directory: &str, version: &Version) -> Vec<String> {
    vec![
        format!(
            "agent-notebook: this notebook is format 1; this anb reads format {}, so no record reaches this session",
            config::FORMAT
        ),
        format!(
            "  Leave the files under {directory}/ unchanged and tell the user that the notebook is format 1: migrating it is one commit for the whole team, and every teammate needs anb {version} or newer after it."
        ),
        "  `anb migrate --dry-run` shows what migration changes.".to_owned(),
    ]
}

/// The part of a hook's session-start text that tells the agent git failed
/// in the repository; `detail` is git's first error line, or why git did
/// not start.
#[must_use]
pub fn git_failed_lines(detail: Option<&str>) -> Vec<String> {
    let mut lines = vec!["agent-notebook: git failed in this repository".to_owned()];
    lines.extend(detail.map(|detail| format!("  Detail: {detail}")));
    lines.push("  Until `git status` succeeds, `anb check` and every anb command that changes this repository's notebook refuse, and commands that only read build their answers from every file, ignored files included. Tell the user.".to_owned());
    lines
}

/// The line a harness shows the person at a session start in a repository
/// where git failed.
#[must_use]
pub fn git_failed_notice(detail: Option<&str>) -> String {
    let notice = "agent-notebook: git failed in this repository. Until `git status` succeeds, `anb check` and every anb command that changes this repository's notebook refuse.";
    match detail {
        Some(detail) => format!("{notice} Detail: {detail}"),
        None => notice.to_owned(),
    }
}

/// The line a harness shows the person beside
/// [`older_format_session`].
pub const OLDER_FORMAT_NOTICE: &str = "agent-notebook: this notebook is format 1, so no record reaches this session. `anb migrate` rewrites it in format 2.";

/// The line a harness shows the person, beside the session-start text,
/// while the running anb does not meet the notebook's `min-version`.
#[must_use]
pub fn notice(requirement: &Requirement) -> String {
    let Requirement {
        required,
        version,
        command,
    } = requirement;
    let next = match command {
        Some(_) => format!("Run `anb update {required}`."),
        None => format!(
            "Install `{}` with your package manager.",
            install::package(required)
        ),
    };
    format!("agent-notebook: {}. {next}", requires(required, version))
}

/// What closes a log entry cut short at a hook's cap.
const CUT: &str = "…";

/// Shortens the log of `task` by at least `over` characters, where it
/// can: drops its oldest entry while it has more than one, else cuts the
/// end of the last and marks the cut.
fn shorten_log(task: &mut SessionTask, over: usize) -> bool {
    let SessionTask::One(task) = task else {
        return false;
    };
    if task.log.len() > 1 {
        task.log.remove(0);
        return true;
    }
    let Some(entry) = task.log.last_mut() else {
        return false;
    };
    let kept = length(&entry.text).saturating_sub(over + length(CUT));
    let mut cut = String::new();
    for character in entry.text.chars() {
        if length(&cut) + character.len_utf16() > kept {
            break;
        }
        cut.push(character);
    }
    cut.push_str(CUT);
    if cut == entry.text {
        return false;
    }
    entry.text = cut;
    true
}

/// The characters of `text` as a harness counts them against its cap: in
/// UTF-16 code units, which are never fewer than the characters by any
/// other count.
fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The characters of `lines` printed one under another.
#[must_use]
pub fn printed_length(lines: &[String]) -> usize {
    lines.iter().map(|line| length(line)).sum::<usize>() + lines.len().saturating_sub(1)
}

/// The line of one rule. Its size, a line end included, is what
/// [`context::rule_lines_size`] counts against `session-start.rules-max-characters`.
fn rule_line(title: &str) -> String {
    format!("  {title}")
}

fn current_task(task: &SessionTask) -> Vec<String> {
    match task {
        SessionTask::None => vec!["agent-notebook: no current task".to_owned()],
        SessionTask::Several { tasks, .. } => {
            let names: Vec<&str> = tasks.iter().map(Name::as_str).collect();
            vec![format!(
                "agent-notebook: {} name this branch, {}; `anb start <name>` chooses",
                tasks_count(tasks.len()),
                joined(&names)
            )]
        }
        SessionTask::One(task) => {
            let mut lines = vec![
                format!("agent-notebook: the current task is {}", task.name),
                format!("  Title: {}", task.title),
            ];
            lines.extend(
                task.assignee
                    .iter()
                    .map(|assignee| format!("  Assignee: {assignee}")),
            );
            lines.extend(task.next_step.iter().map(|step| {
                format!(
                    "  Next step ({} of {}): {}",
                    step.position, step.count, step.text
                )
            }));
            let last = task.log.len().saturating_sub(1);
            for (index, entry) in task.log.iter().enumerate() {
                let label = if index == last {
                    "Last log entry"
                } else {
                    "Log entry"
                };
                lines.extend(logged(label, entry));
            }
            lines.push(format!("  File: {}", task.file));
            lines
        }
    }
}

/// A log entry under its label, a continuation line indented below it.
fn logged(label: &str, entry: &Entry) -> Vec<String> {
    let who = match &entry.agent {
        Some(agent) => format!("{}/{agent}", entry.author),
        None => entry.author.clone(),
    };
    let mut text = entry.text.lines();
    let mut lines = vec![format!(
        "  {label} ({}, {who}): {}",
        entry.date,
        text.next().unwrap_or_default()
    )];
    lines.extend(text.map(|line| format!("    {line}")));
    lines
}

fn tasks_count(count: usize) -> String {
    match count {
        2 => "two tasks".to_owned(),
        _ => format!("{} tasks", number(count)),
    }
}

/// The type column of a first touch fits its longest word, decision, and
/// two spaces.
const TYPE_COLUMN: usize = 10;

/// The lines of the instruction block, which an agent reads among its
/// instructions in every session. The line on `anb context` stands when
/// `session_start` is on, since it serves an agent whose session start
/// runs no hook.
#[must_use]
pub fn instruction_block(session_start: bool) -> Vec<String> {
    let mut lines = vec![
        "This repository keeps what the team knows in `.agent-notebook/`, one Markdown file per record: `rules/`, `decisions/`, `notes/` and `tasks/`. `archive/` holds records that have ended.".to_owned(),
        "Before you decide how something should work, look for a record: `anb list <text>` searches names and titles, and the files are plain Markdown.".to_owned(),
    ];
    if session_start {
        lines.push("If no line beginning `agent-notebook:` was printed when this session started, run `anb context` now, and run `anb context <path>` before you change a file.".to_owned());
    }
    lines.push("`anb --help` lists the commands.".to_owned());
    lines
}

/// The first-touch text of a file: the rules and decisions bound to it,
/// each with what has become of its binding, and the count of its notes.
/// Nothing when nothing is bound.
#[must_use]
pub fn first_touch(touch: &Touch) -> Vec<String> {
    touch_lines(touch, true, touch.records.len())
}

/// What a hook prints: its lines, and how many of the records it could
/// name they name, the first of them.
pub struct Fitted {
    pub lines: Vec<String>,
    pub shown: usize,
}

/// The first-touch text a hook prints in at most `cap` characters: the
/// records that fit, and one line that counts the rest. Each record stands
/// with its type when `typed`; a hook that hands rules to the harness some
/// other way prints decisions alone and leaves the type off.
#[must_use]
pub fn hook_first_touch(touch: &Touch, typed: bool, cap: usize) -> Fitted {
    let mut shown = touch.records.len();
    loop {
        let lines = touch_lines(touch, typed, shown);
        if shown == 0 || printed_length(&lines) <= cap {
            return Fitted { lines, shown };
        }
        shown -= 1;
    }
}

fn touch_lines(touch: &Touch, typed: bool, shown: usize) -> Vec<String> {
    let path = &touch.path;
    let notes = (touch.notes > 0).then(|| {
        let bound = if touch.notes == 1 {
            "1 note is bound here".to_owned()
        } else {
            format!("{} notes are bound here", number(touch.notes))
        };
        format!("{bound}: `anb list notes --path {path}`")
    });
    let mut lines = match &touch.records[..] {
        [] => {
            return notes
                .map(|notes| vec![format!("agent-notebook: {notes}")])
                .unwrap_or_default();
        }
        [record] => vec![format!(
            "agent-notebook: 1 {} is bound to {path}",
            record.record_type.word()
        )],
        records => vec![format!(
            "agent-notebook: {} records are bound to {path}",
            number(records.len())
        )],
    };
    let records = &touch.records[..shown];
    for record in records {
        lines.push(if typed {
            format!(
                "  {:<TYPE_COLUMN$}{}: {}",
                record.record_type.word(),
                record.name,
                record.title
            )
        } else {
            format!("  {}: {}", record.name, record.title)
        });
        match record.status {
            context::BindingStatus::Unchanged => {}
            context::BindingStatus::Modified => lines.push(format!(
                "    Its lines in {path} have changed since it was written. Read it as history until it is bound again."
            )),
            context::BindingStatus::Moved => lines.push(
                "    The code it is bound to has moved. `anb check --fix` rewrites the binding."
                    .to_owned(),
            ),
            context::BindingStatus::Deleted => lines.push(
                "    The code it is bound to no longer exists. Read it as history until it is bound again."
                    .to_owned(),
            ),
        }
    }
    let files: Vec<&str> = records.iter().map(|record| record.file.as_str()).collect();
    match &files[..] {
        [] => {}
        [file] => lines.push(format!(
            "Read it before you change or explain what it describes: {file}"
        )),
        files => lines.push(format!(
            "Read them before you change or explain what they describe: {}",
            files.join(", ")
        )),
    }
    lines.extend(notes);
    let left_out = touch.records.len() - shown;
    if left_out > 0 {
        lines.push(format!(
            "{} more {} bound here: `anb list --path {path}`",
            number(left_out),
            if left_out == 1 {
                "record is"
            } else {
                "records are"
            }
        ));
    }
    lines
}

/// What the prompt rule adds to a message: the records it matched, or
/// nothing.
#[must_use]
pub fn prompt(records: &[Titled]) -> Vec<String> {
    let first = match records.len() {
        0 => return Vec::new(),
        1 => "agent-notebook: 1 record matches this message".to_owned(),
        count => format!(
            "agent-notebook: {} records match this message",
            number(count)
        ),
    };
    let mut lines = vec![first];
    lines.extend(
        records
            .iter()
            .map(|record| format!("  {}: {}", record.name, record.title)),
    );
    lines.push("`anb show <name>` prints a record.".to_owned());
    lines
}

/// The prompt text a hook prints in at most `cap` characters: the first
/// records that fit.
#[must_use]
pub fn hook_prompt(records: &[Titled], cap: usize) -> Fitted {
    let mut shown = records.len();
    loop {
        let lines = prompt(&records[..shown]);
        if shown == 0 || printed_length(&lines) <= cap {
            return Fitted { lines, shown };
        }
        shown -= 1;
    }
}

/// Up to three items, then a count of the rest; `total` counts them all.
fn listed(items: impl Iterator<Item = String>, total: usize, one: &str, many: &str) -> Vec<String> {
    let mut lines: Vec<String> = items.take(SHOWN).collect();
    if total > lines.len() {
        let rest = total - lines.len();
        let noun = if rest == 1 { one } else { many };
        lines.push(format!("and {} more {noun}", number(rest)));
    }
    lines
}

/// A list inside a message shows three items and counts the rest, as cargo
/// lists three candidate versions.
const SHOWN: usize = 3;

/// Items joined as a sentence lists them: three at most, then a count.
fn joined<T: AsRef<str>>(items: &[T]) -> String {
    let mut words: Vec<&str> = items.iter().take(SHOWN).map(AsRef::as_ref).collect();
    let rest = items.len().saturating_sub(SHOWN);
    let more = format!("{} more", number(rest));
    if rest > 0 {
        words.push(&more);
    }
    match words.split_last() {
        Some((last, [])) => (*last).to_owned(),
        Some((last, others)) => format!("{} and {last}", others.join(", ")),
        None => String::new(),
    }
}

fn records(count: usize) -> String {
    match count {
        2 => "two records".to_owned(),
        _ => format!("{} records", number(count)),
    }
}

/// A count with its noun in the right number.
fn count(count: usize, one: &str, many: &str) -> String {
    format!("{} {}", number(count), if count == 1 { one } else { many })
}

/// A number with a comma between each group of three digits: 19,526.
fn number(number: usize) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// The reference skill's `SKILL.md`, frontmatter included. It is written by
/// hand; `anb skill` renders the two references beside it.
pub const SKILL: &str = r#"---
name: anb
description: Use when a task asks what a team decided or knows, or asks to find, read or write a task, rule, decision or note in `.agent-notebook/`; when a line that begins `agent-notebook:` appears in the session; or when `anb` refuses a command or `anb check` prints a diagnostic such as error[modified].
metadata:
  managed-by: anb
---

# agent-notebook

`.agent-notebook/` holds what a team knows about this repository, one Markdown file per record, and `anb` writes the files. `anb <command> --help` lists the options of a command, and [references/commands.md](references/commands.md) shows every command with one reply.

## Records

| Type | Directory | What it holds | When a session receives it |
|---|---|---|---|
| task | `tasks/` | a piece of work with its steps and its log | at session start, while it is the current task |
| rule | `rules/` | a standing instruction for whoever works here | at session start when it names no path, otherwise on the first touch of a file its paths match |
| decision | `decisions/` | a choice that was made, and why | on the first touch of a file it is bound to, or when a search finds it; where `delivery.prompt` is on, also when a message matches its title |
| note | `notes/` | a fact, a term or an idea | when a search finds it; where `delivery.prompt` is on, also when a message matches its title |

A record's name is its file name without `.md`. A name never changes, so a rule can have a name that begins with `decision.`. `archive/` holds the records that have ended, `local/` holds records that stay on this machine, and `~/.agent-notebook/` is the global notebook, with the same layout.

A decision bound to seven lines of code:

```markdown
---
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
```

## Finding a record

`anb list <text>` lists the records whose name or title has a word that begins with each part of the text. When the first word is `tasks`, `rules`, `decisions` or `notes`, it lists that type only. `anb show <name>` prints a record with the status of each binding and the records that name it. `anb context` prints the text a session starts with, and `anb context <path>` prints the records bound to that file, or to the files under that directory.

## Writing a record

| Command | What it does |
|---|---|
| `anb add <type> "<title>" --body "<text>"` | writes a new record; git's `user.name` is its author and the current task is its task, and `--body-file <file>` takes a longer body |
| `anb bind <name> <binding>` | binds a record to code, or binds it again after the code changed |
| `anb start <task>` | makes a task the current task of this working tree |
| `anb log "<entry>"` | appends a dated entry to the log of the current task |
| `anb close --outcome "<how it ended>"` | closes the current task and moves it to the archive |
| `anb archive <name>` | moves a record that has ended to the archive |
| `anb move <name> --local` | moves a record to `local/`; `--global` moves it to the global notebook and `--shared` brings it back |

A rule or a decision gives its reason in its body, so write the body in the command that adds the record. To change the text of a record later, edit its file: its name, its author and its date stay as they are, and `anb check` reads the result. `anb add --supersedes <name>` is for a record the team replaces with another one. The new record gets its own name and date, and the old one moves to the archive.

## Bindings

A binding is one item of a record's `paths`, and it has one of two shapes:

```yaml
paths:
  - src/shipping/**
  - path: src/gateway.js#L11-L17
    checksum: 1b6e83c2240f8885
```

A bare string is a file, a directory or a pattern, written from the repository root in the syntax Claude Code reads in the `paths` of a rule. A directory is written as `dir/**`. A mapping binds lines of one file, named with GitHub's fragment `#L<first>-L<last>`, and holds the checksum of those lines. `anb add --path` and `anb bind` compute the checksum. A rule takes patterns only, and lines belong to a decision.

## Diagnostics

`anb check` reports each problem as `error[code]: what is wrong` with its place in the record. Its `= note:` lines give facts, and its `= help:` lines give a command that runs as written. When a command refuses, or `check` prints a code you do not know, read [references/messages.md](references/messages.md).

A failing binding is `moved`, `modified` or `deleted`. `anb check --fix` rewrites a moved binding that has one new place. For the other two, read the record and the change that the help line names, then repair the record in one of three ways:

1. When it still holds, `anb bind <name> '<path>#L<first>-L<last>'` binds it to the lines as they are now.
2. When it no longer holds, edit it, or write the record that replaces it with `anb add <type> "<title>" --supersedes <name>`.
3. When the code it describes is gone, `anb archive <name>` ends it.

## Lines that begin with `agent-notebook:`

By default, a hook that `anb setup` installs adds a text that begins with `agent-notebook:` when a session starts, and the first time you read or change a file with your file tools, point a search tool at that file, or name it in a shell command. A file you reach any other way brings nothing until you run `anb context <path>`. Where `delivery.prompt` is on, a message that matches a record adds one too. The text names the current task with its next step and its last log entry, the rules of this repository, or the records bound to the file in hand, each by its name and title. `anb show <name>` prints any of them whole. Where no hook runs, `anb context` prints the same texts.
"#;
