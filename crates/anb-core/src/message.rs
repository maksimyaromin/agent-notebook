//! What the Core reports: one value per diagnostic, with typed fields.
//!
//! The Core never words a message. The command line turns each value into
//! its sentence, and a program reads the same value as JSON.

use crate::binding::{BadBinding, Lines};
use crate::check::Warning;
use crate::config::{ConfigProblem, SettingsFile};
use crate::history::Commit;
use crate::notebook::Reference;
use crate::record::{Name, Type};
use semver::Version;
use serde::{Serialize, Serializer};

/// Why a directory is not Claude Code's configuration directory, which
/// holds the `.claude.json` Claude Code creates when it first starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConfigDirFailure {
    Missing,
    NotADirectory,
    NoClaudeJson,
}

/// What named Claude Code's configuration directory to `anb setup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConfigDirSource {
    /// `--claude-config-dir`.
    Flag,
    /// `claude-config-dir` in the global notebook's settings.
    Setting,
    /// Neither: `~/.claude`.
    Default,
}

/// A message serializes to its code, its level and its typed fields.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(remote = "Self", tag = "code", rename_all = "kebab-case")]
pub enum Message {
    /// A settings file has a key or a value the format does not take; the
    /// value that applied before it stays in force. `directory` is the
    /// notebook's, from the repository root.
    BadConfig {
        file: SettingsFile,
        directory: String,
        #[serde(flatten)]
        problem: Box<ConfigProblem>,
    },
    /// The notebook is written in a format newer than this build writes.
    NewerFormat {
        format: u32,
    },
    /// `version`, the running anb, is older than `required`, the
    /// notebook's `min-version` at `line` of `file`, so it writes nothing.
    /// `command` installs `required` the way this anb was installed;
    /// `None` where anb cannot tell how. The Core leaves it `None` and
    /// the host fills it in.
    VersionTooOld {
        file: String,
        line: usize,
        required: Version,
        version: Version,
        command: Option<Vec<String>>,
    },
    /// The check of an anb older than the notebook's `min-version`, which
    /// can differ from the check of the version the team requires.
    /// `command` is filled as for [`Message::VersionTooOld`].
    #[serde(rename = "version-too-old")]
    CheckedByOlderVersion {
        file: String,
        line: usize,
        required: Version,
        version: Version,
        command: Option<Vec<String>>,
    },
    /// A command that only reads runs on an anb older than the notebook's
    /// `min-version`. `command` is filled as for
    /// [`Message::VersionTooOld`].
    #[serde(rename = "version-too-old")]
    ReadByOlderVersion {
        required: Version,
        version: Version,
        command: Option<Vec<String>>,
    },
    /// `anb update` was run without `--yes` where it cannot ask a person.
    NoConsent,
    /// `anb update` cannot tell how the anb at `path` was installed, so it
    /// cannot install `version` the same way.
    UnknownInstall {
        path: String,
        version: Version,
    },
    /// `anb update` recognizes how the anb at `path` was installed,
    /// `method`, and has no command that installs `version` that way.
    /// `lockfile` is the path of the lockfile that pins it, where one does.
    /// The host names the methods, so the Core knows no package manager.
    UnsupportedUpdate {
        method: String,
        path: String,
        lockfile: Option<String>,
        version: Version,
    },
    /// `command`, the package manager's install, failed: it exited with
    /// `exit_code`, or with `None` it was stopped by a signal or did not start,
    /// for `detail`, the operating system's reason. `running` is the
    /// version of this anb, which is still installed.
    UpdateFailed {
        command: Vec<String>,
        exit_code: Option<i32>,
        detail: Option<String>,
        running: Version,
    },
    /// `manager` installed `version` in `directory`, and the anb that
    /// `PATH` finds first, at `path`, still prints `found` as its version.
    Shadowed {
        found: String,
        path: String,
        manager: String,
        version: Version,
        directory: String,
    },
    /// The notebook is written in format 1.
    OlderFormat,
    /// The global notebook is written in format 1.
    #[serde(rename = "older-format")]
    GlobalOlderFormat,
    /// `anb migrate` was given a notebook already written in `format`.
    CurrentFormat {
        format: u32,
    },
    /// `anb migrate` found changes git has not committed in `directory`,
    /// the notebook's directory; `files` are their paths from the
    /// repository root.
    UncommittedChanges {
        directory: String,
        files: Vec<String>,
    },
    /// `anb migrate` found no git repository around `directory`, the
    /// notebook's directory.
    NoRepository {
        directory: String,
    },
    /// `anb migrate` could not learn from git whether the files it changes
    /// beside `directory`, the notebook's directory, are committed: git did
    /// not start, or failed in a repository. `detail` is git's first error
    /// line, or why git did not start; `None` when git printed nothing.
    #[serde(rename = "git-failed")]
    GitFailedForMigration {
        directory: String,
        detail: Option<String>,
    },
    /// git did not start, or failed in the repository at `directory`, the
    /// absolute project directory, so a command that checks or writes did
    /// nothing. `detail` as for `GitFailedForMigration`.
    GitFailed {
        directory: String,
        detail: Option<String>,
    },
    /// git did not start, or failed in the repository at `directory`, so a
    /// command that only reads answered from every file under it. `detail`
    /// as for `GitFailedForMigration`.
    GitFailedReading {
        directory: String,
        detail: Option<String>,
    },
    /// `anb setup --git-hook` found no `.git` in `directory`, the project
    /// directory, or above it.
    #[serde(rename = "no-repository")]
    NoRepositoryForHook {
        directory: String,
    },
    /// `anb migrate` found journals of 0.10 migrations that did not finish
    /// in `directory`, the notebook's directory.
    UnfinishedMigration {
        directory: String,
        journals: Vec<String>,
    },
    /// `anb migrate --global` found `copy`, where it copies the global
    /// notebook before it writes.
    CopyExists {
        copy: String,
    },
    /// No notebook is in `directory` or a directory above it.
    NoNotebook {
        directory: String,
    },
    /// No notebook is at `path`, the directory `--notebook`, `ANB_NOTEBOOK`
    /// or `--global` names.
    #[serde(rename = "no-notebook")]
    NoNotebookAt {
        path: String,
    },
    /// A file the command needs cannot be read; `detail` is the operating
    /// system's reason.
    Unreadable {
        path: String,
        detail: String,
    },
    /// A file the command was asked to write cannot be written.
    Unwritable {
        path: String,
        detail: String,
    },
    /// `file`, the settings of an agent's harness, is not valid JSON, so
    /// anb leaves it as it is; `entry` is what anb would have added.
    #[serde(rename = "not-managed")]
    NotJson {
        file: String,
        entry: String,
    },
    /// `file` exists where anb would write a file or a link of its own, and
    /// anb did not write it; `entry` is what anb would have written.
    NotManaged {
        file: String,
        entry: String,
    },
    /// `file` differs from the file `anb skill` renders, or is missing;
    /// `directory` is the skill's directory as the command line named it.
    SkillDiffers {
        file: String,
        directory: String,
    },
    /// `directory` holds a skill anb did not write: its `SKILL.md` has no
    /// `managed-by: anb` under `metadata`.
    #[serde(rename = "not-managed")]
    SkillNotManaged {
        directory: String,
    },
    /// `anb setup --rules native` was given while Claude Code is neither
    /// among the agents named nor installed.
    NoClaudeCode,
    /// `anb setup --global` would link into a directory that is not
    /// Claude Code's configuration directory. `given` is the directory as
    /// `source` names it, `path` the absolute path it resolves to.
    NotClaudeConfigDir {
        given: String,
        path: String,
        failure: ConfigDirFailure,
        source: ConfigDirSource,
    },
    /// `anb setup --rules native` in a clone whose git does not make
    /// links: `core.symlinks` is false, so git checks a link out as a file
    /// that holds its target.
    NoLinks,
    /// `file`, a part `anb setup` installed, differs from what it writes
    /// now.
    SetupDiffers {
        file: String,
    },
    /// The hooks in `file` are not in the shape the harness documents, so
    /// anb leaves them as they are; `entry` is what anb would have added.
    #[serde(rename = "not-managed")]
    BadHooks {
        file: String,
        entry: String,
    },
    /// `file` has the line that opens anb's instruction block and no line
    /// that closes it, so anb cannot tell its block from the rest of the
    /// file and leaves the file as it is.
    UnclosedBlock {
        file: String,
    },
    BadFrontmatter {
        record: Name,
        #[serde(flatten)]
        at: Span,
        form: Form,
    },
    NoFrontmatter {
        record: Name,
        file: String,
    },
    BadName {
        file: String,
    },
    /// `files` are every file of the name, in the order the notebook reads
    /// them.
    DuplicateName {
        name: Name,
        files: Vec<String>,
    },
    /// A committed record refers to `target`, a record or a path that
    /// exists only under `local/`.
    LocalReference {
        record: Name,
        #[serde(flatten)]
        at: Span,
        target: String,
    },
    MissingField {
        record: Name,
        file: String,
        field: String,
    },
    BadValue {
        record: Name,
        #[serde(flatten)]
        at: Span,
        field: String,
        value: String,
        form: Form,
        /// The values a declared field takes, when its value is not one
        /// of them.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        values: Vec<String>,
        /// The settings file that declares the field, for a declared field.
        #[serde(skip_serializing_if = "Option::is_none")]
        settings: Option<String>,
    },
    /// `settings` is the notebook's settings file, where a field is
    /// declared; `None` for a key a field cannot be named.
    UnknownField {
        record: Name,
        #[serde(flatten)]
        at: Span,
        field: String,
        near: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        settings: Option<String>,
    },
    /// `declared_on` holds the types a declared field is declared for, and
    /// is `None` for a built-in field.
    MisplacedField {
        record: Name,
        #[serde(flatten)]
        at: Span,
        field: String,
        #[serde(rename = "type")]
        record_type: Type,
        declared_on: Option<Vec<String>>,
    },
    MissingRecord {
        record: Name,
        #[serde(flatten)]
        at: Span,
        reference: Reference,
        target: Name,
    },
    MissingMention {
        record: Name,
        #[serde(flatten)]
        at: Span,
        target: Name,
    },
    MissingLink {
        record: Name,
        #[serde(flatten)]
        at: Span,
        target: String,
    },
    /// `names` runs from `record` along `reference` back to `record`.
    Cycle {
        record: Name,
        #[serde(flatten)]
        at: Span,
        reference: Reference,
        names: Vec<Name>,
    },
    Superseded {
        record: Name,
        file: String,
        by: Name,
    },
    /// `record` is the first record of the working set that supersedes
    /// `target`, and `also` the `supersedes` lines of the others.
    SupersededTwice {
        record: Name,
        #[serde(flatten)]
        at: Span,
        target: Name,
        also: Vec<Span>,
    },
    BadBinding {
        record: Name,
        #[serde(flatten)]
        at: Span,
        #[serde(flatten)]
        problem: BadBinding,
    },
    RuleWithLines {
        record: Name,
        #[serde(flatten)]
        at: Span,
    },
    NoChecksum {
        record: Name,
        #[serde(flatten)]
        at: Span,
        path: String,
        lines: Lines,
    },
    /// The bound text, or the bound file, is at another path. `from` is
    /// the binding's path as the record writes it, `places` holds the
    /// first three places found, in path order, and `more` counts the rest.
    Moved {
        record: Name,
        #[serde(rename = "type")]
        record_type: Type,
        #[serde(flatten)]
        at: Span,
        from: String,
        places: Vec<Location>,
        more: usize,
        renamed: Option<Renamed>,
    },
    /// The bound file exists and the bound lines are nowhere. `path` is the
    /// bound file, or the file it was renamed to.
    Modified {
        record: Name,
        #[serde(rename = "type")]
        record_type: Type,
        #[serde(flatten)]
        at: Span,
        path: String,
        renamed: Option<Renamed>,
        changes: Option<Changes>,
    },
    /// Neither the bound file nor the bound text exists, or the pattern
    /// matches no file. `pattern` is whether the binding is a pattern other
    /// than a plain path.
    Deleted {
        record: Name,
        #[serde(rename = "type")]
        record_type: Type,
        #[serde(flatten)]
        at: Span,
        path: String,
        pattern: bool,
        removed_in: Option<Commit>,
    },
    /// `size` counts the characters of the title lines of the `rules`
    /// rules that name no path; `directory` is where rules are filed.
    /// `settings` is the notebook's settings file, which sets the limit.
    RulesOverLimit {
        directory: String,
        settings: String,
        size: usize,
        limit: usize,
        rules: usize,
    },
    SharedBranch {
        record: Name,
        #[serde(flatten)]
        at: Span,
        other: Name,
        branch: String,
    },
    /// git names no user and `ANB_AUTHOR` is empty.
    NoAuthor,
    /// No record is named `name`; `nearest` holds the names nearest it.
    NoRecord {
        name: String,
        nearest: Vec<Name>,
    },
    /// A new record would take `name`, which the record in `file` has.
    #[serde(rename = "duplicate-name")]
    NameTaken {
        name: Name,
        file: String,
    },
    /// The record is in the archive, where nothing is written to it.
    Archived {
        name: Name,
        file: String,
    },
    NotATask {
        name: Name,
        #[serde(rename = "type")]
        record_type: Type,
    },
    /// A task was given a binding.
    NoPaths,
    /// `declared` holds the fields declared for `record_type` in
    /// `settings`, the notebook's settings file.
    UndeclaredField {
        field: String,
        #[serde(rename = "type")]
        record_type: Type,
        declared: Vec<String>,
        settings: String,
    },
    /// A binding names a path where nothing is.
    NoPath {
        path: String,
    },
    NoMatch {
        pattern: String,
    },
    /// A binding names a path outside the repository, or inside the
    /// notebook's directory `notebook`.
    Outside {
        path: String,
        notebook: Option<String>,
    },
    BadRange {
        path: String,
        lines_in_file: usize,
        lines: Lines,
    },
    /// Every line of the range is blank.
    #[serde(rename = "bad-range")]
    BlankRange {
        path: String,
        lines: Lines,
    },
    /// The bound lines occur `count` times in their file.
    AmbiguousLines {
        path: String,
        lines: Lines,
        count: usize,
    },
    /// The file is binary by git's test, [`is_text`](crate::tree::is_text).
    NotText {
        path: String,
    },
    /// A rule was given a binding to lines.
    #[serde(rename = "rule-with-lines")]
    LinesOnRule {
        binding: String,
    },
    /// The record has several failing bindings to `path`, or several
    /// bindings that `--replace` names; `bindings` holds each.
    AmbiguousBinding {
        record: Name,
        path: String,
        bindings: Vec<String>,
        /// Whether the bindings are the record's failing ones.
        failing: bool,
    },
    /// The record has no binding `binding`; `bindings` holds those it has.
    NoBinding {
        record: Name,
        binding: String,
        bindings: Vec<String>,
    },
    /// A binding given to a command is neither a path nor a pattern.
    #[serde(rename = "bad-binding")]
    NotABinding {
        binding: String,
        #[serde(flatten)]
        problem: BadBinding,
    },
    /// Several open tasks match the text of `anb start`; `tasks` holds
    /// each, newest first.
    AmbiguousTask {
        text: String,
        tasks: Vec<Titled>,
    },
    /// A tag given to a command is not one word of lowercase letters,
    /// digits and hyphens.
    #[serde(rename = "bad-value")]
    BadTag {
        tag: String,
    },
    /// `anb restore` was given a record outside the archive.
    NotArchived {
        name: Name,
        file: String,
    },
    /// `anb close` was given no outcome, and the settings require one.
    NoOutcome,
    /// A command needs the current task, and none is found.
    NoTask,
    /// More than one open task names the checked-out branch, so none is
    /// the current task.
    #[serde(rename = "ambiguous-task")]
    TasksOnBranch {
        branch: String,
        tasks: Vec<Name>,
    },
    /// The task is in the archive: it was closed.
    ClosedTask {
        name: Name,
        file: String,
    },
    /// `text`, a title or a name, gives no slug.
    #[serde(rename = "bad-name")]
    NoSlug {
        text: String,
    },
    /// Records of the shared working set refer to `name`, which a move
    /// would take under `local/`.
    #[serde(rename = "local-reference")]
    CommittedReferrers {
        name: Name,
        referrers: Vec<Referrer>,
    },
    /// `name`, moving to the shared working set, refers to `targets`,
    /// which exist only under `local/`.
    #[serde(rename = "local-reference")]
    LocalTargets {
        name: Name,
        targets: Vec<Name>,
    },
    /// `name`, moving to the shared working set, links or is bound to
    /// `path`, which is under `local/`.
    #[serde(rename = "local-reference")]
    LocalPath {
        name: Name,
        path: String,
    },
    /// `name`, moving into or out of the global notebook, is bound to
    /// `paths`.
    #[serde(rename = "project-reference")]
    BoundToPaths {
        name: Name,
        paths: Vec<String>,
    },
    /// `name`, moving into or out of the global notebook, refers to
    /// `targets`, which stay where they are. `global` is whether they are
    /// records of the global notebook rather than of the project.
    #[serde(rename = "project-reference")]
    TargetsLeftBehind {
        name: Name,
        targets: Vec<Name>,
        global: bool,
    },
    /// Records that stay where they are refer to `name`, which moves into
    /// or out of the global notebook. `global` is whether they are records
    /// of the global notebook rather than of the project.
    #[serde(rename = "project-reference")]
    ReferrersLeftBehind {
        name: Name,
        referrers: Vec<Referrer>,
        global: bool,
    },
    /// The notebook a move would take `name` to already has a record of
    /// that name, in `file`.
    #[serde(rename = "duplicate-name")]
    NameInDestination {
        name: Name,
        file: String,
    },
}

/// A record that refers to another, and the first way it does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Referrer {
    pub record: Name,
    pub reference: Reference,
}

impl Message {
    /// The level a message has when the settings neither silence nor
    /// raise it.
    #[must_use]
    pub fn level(&self) -> Level {
        if self.warning().is_some() {
            Level::Warning
        } else {
            Level::Error
        }
    }

    /// The code of a warning, which the settings may silence or raise.
    #[must_use]
    pub fn warning(&self) -> Option<Warning> {
        match self {
            Message::BadConfig { .. } => Some(Warning::BadConfig),
            Message::MissingMention { .. } => Some(Warning::MissingMention),
            Message::MissingLink { .. } => Some(Warning::MissingLink),
            Message::SharedBranch { .. } => Some(Warning::SharedBranch),
            Message::GitFailedReading { .. } => Some(Warning::GitFailedReading),
            Message::CheckedByOlderVersion { .. } | Message::ReadByOlderVersion { .. } => {
                Some(Warning::VersionTooOld)
            }
            _ => None,
        }
    }
}

impl Serialize for Message {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        struct Fields<'a>(&'a Message);
        impl Serialize for Fields<'_> {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self.0 {
                    Message::Moved {
                        record,
                        at,
                        from,
                        places,
                        more,
                        renamed,
                        ..
                    } => MovedFields {
                        code: "moved",
                        record,
                        file: &at.file,
                        line: at.line,
                        column: at.column,
                        from,
                        to: places.iter().map(Location::path_with_lines).collect(),
                        more: (*more > 0).then_some(*more),
                        by: renamed.as_ref().map(|renamed| By {
                            commit: &renamed.commit.id,
                            author: &renamed.commit.author,
                            date: &renamed.commit.date,
                        }),
                        similarity: renamed.as_ref().map(|renamed| renamed.similarity),
                    }
                    .serialize(serializer),
                    message => Message::serialize(message, serializer),
                }
            }
        }
        #[derive(Serialize)]
        struct Leveled<'a> {
            #[serde(flatten)]
            fields: Fields<'a>,
            level: Level,
        }
        Leveled {
            fields: Fields(self),
            level: self.level(),
        }
        .serialize(serializer)
    }
}

/// A moved binding as a program reads it: the path it names, the places
/// it is found at, and the rename that took it there.
#[derive(Serialize)]
struct MovedFields<'a> {
    code: &'static str,
    record: &'a Name,
    file: &'a str,
    line: usize,
    column: usize,
    from: &'a str,
    to: Vec<String>,
    /// The places found beyond those in `to`, when there are any.
    #[serde(skip_serializing_if = "Option::is_none")]
    more: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<By<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    similarity: Option<u32>,
}

#[derive(Serialize)]
struct By<'a> {
    commit: &'a str,
    author: &'a str,
    date: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Error,
    Warning,
}

/// The part of a file a diagnostic underlines: the path from the
/// repository root, then line and column from 1. Column and length count
/// characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

/// What the format expected where a diagnostic points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// A `name: value` line, or the line of three hyphens that ends the frontmatter.
    Field,
    OneLine,
    Text,
    Quoted,
    List,
    BareString,
    UniqueField,
    Date,
    Tags,
    Name,
    /// One of the values a declared field takes.
    OneOf,
}

/// A record's name and title, as a refusal lists a candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Titled {
    pub name: Name,
    pub title: String,
}

/// A place where bound text or a bound file was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Location {
    pub path: String,
    pub lines: Option<Lines>,
}

impl Location {
    /// The path, with the GitHub fragment of the lines when there are lines.
    #[must_use]
    pub fn path_with_lines(&self) -> String {
        match self.lines {
            Some(lines) => format!("{}{}", self.path, lines.fragment()),
            None => self.path.clone(),
        }
    }
}

/// The rename that took a bound path to `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Renamed {
    pub to: String,
    pub commit: Commit,
    pub similarity: u32,
}

/// The commits that changed a bound file since `since`, the commit that
/// last wrote the record: the first three, newest first, and their count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Changes {
    pub since: String,
    pub commits: Vec<Commit>,
    pub count: usize,
}
