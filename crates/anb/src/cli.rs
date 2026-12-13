//! The command line: the clap definitions, and one function for
//! each command that builds the adapters, calls the Core and prints.

use crate::catalog;
use crate::fs_storage::{
    FsStorage, NOTEBOOK_DIR, NOTEBOOK_ENV, personal_root, project_anchor, user_root,
};
use crate::git::{self, GitHistory, Probe, Uncommitted};
use crate::harness::{self, ClaudeCode, Codex, Directories, Event, Hooks, Moment, Pi, RuleLinks};
use crate::prompter::Cliclack;
use crate::report::{
    self, BindingStatus, Diagnostic, Format, HistoryAnswer, Link, Referral, Report, View,
    WorkingFile,
};
use crate::settings;
use crate::setup;
use crate::skill::Skill;
use crate::state;
use crate::update::{self, Requirement};
use crate::wizard;
use crate::working_tree::WorkingTree;
use anb_core::check;
use anb_core::config::{CloseRecords, RulesDelivery};
use anb_core::config::{Config, DEFAULT_DEADLINE_MS, FORMAT, TEAM_FILE};
use anb_core::context::{self, CurrentTask, Session};
use anb_core::history::{History, NoHistory};
use anb_core::message::Message;
use anb_core::migrate;
use anb_core::notebook::{Notebook, Place, Query, RecordFile, Reference};
use anb_core::record::{Entry, Name, Type};
use anb_core::tree::{MemoryTree, Scope, Tree, TreeError};
use anb_core::write::{
    self, AuthorSource, Destination, Draft, Opened, Reply, SetupFile, WorkingFiles,
};
use anb_core::{Storage, StorageError};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::io::{self, ErrorKind, IsTerminal, Read as _, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Parser)]
#[command(name = "anb", version, about = catalog::ABOUT)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
    #[arg(long, global = true, help = catalog::JSON_HELP)]
    json: bool,
    #[arg(long, global = true, value_name = "PATH", help = catalog::NOTEBOOK_HELP)]
    notebook: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = catalog::SETUP_ABOUT)]
    Setup(SetupArgs),
    #[command(about = catalog::CHECK_ABOUT)]
    Check(CheckArgs),
    #[command(about = catalog::ADD_ABOUT)]
    Add(AddArgs),
    #[command(about = catalog::BIND_ABOUT)]
    Bind(BindArgs),
    #[command(about = catalog::SHOW_ABOUT)]
    Show(ShowArgs),
    #[command(about = catalog::LIST_ABOUT)]
    List(ListArgs),
    #[command(about = catalog::START_ABOUT)]
    Start(StartArgs),
    #[command(about = catalog::LOG_ABOUT)]
    Log(LogArgs),
    #[command(about = catalog::CLOSE_ABOUT)]
    Close(CloseArgs),
    #[command(about = catalog::ARCHIVE_ABOUT)]
    Archive(NamesArgs),
    #[command(about = catalog::RESTORE_ABOUT)]
    Restore(NamesArgs),
    #[command(about = catalog::MOVE_ABOUT)]
    Move(MoveArgs),
    #[command(about = catalog::CONTEXT_ABOUT)]
    Context(ContextArgs),
    #[command(about = catalog::HOOK_ABOUT)]
    Hook(HookArgs),
    #[command(about = catalog::MIGRATE_ABOUT)]
    Migrate(MigrateArgs),
    #[command(about = catalog::SKILL_ABOUT)]
    Skill(SkillArgs),
    #[command(about = catalog::UPDATE_ABOUT)]
    Update(UpdateArgs),
}

#[derive(Debug, Args)]
struct CheckArgs {
    #[arg(long, help = catalog::FIX_HELP)]
    fix: bool,
    #[arg(long, value_enum, default_value_t = Format::Full, help = catalog::OUTPUT_FORMAT_HELP)]
    output_format: Format,
    #[arg(long, value_name = "PATH", help = catalog::OUTPUT_FILE_HELP)]
    output_file: Option<PathBuf>,
    #[arg(long, conflicts_with = "notebook", help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct AddArgs {
    #[arg(value_name = "TYPE", value_parser = clap::builder::PossibleValuesParser::new(Type::WORDS), help = catalog::TYPE_HELP)]
    record_type: String,
    #[arg(help = catalog::TITLE_HELP)]
    title: String,
    #[arg(long, value_name = "TEXT", conflicts_with = "body_file", help = catalog::BODY_HELP)]
    body: Option<String>,
    #[arg(long, value_name = "PATH", help = catalog::BODY_FILE_HELP)]
    body_file: Option<PathBuf>,
    #[arg(long = "path", value_name = "BINDING", conflicts_with = "global", help = catalog::PATH_HELP)]
    paths: Vec<String>,
    #[arg(long = "link", value_name = "TARGET", help = catalog::LINK_HELP)]
    links: Vec<String>,
    #[arg(long = "tag", value_name = "TAG", help = catalog::TAG_HELP)]
    tags: Vec<String>,
    #[arg(long = "field", value_name = "NAME=VALUE", value_parser = field, help = catalog::FIELD_HELP)]
    fields: Vec<(String, String)>,
    #[arg(long, value_name = "NAME", conflicts_with = "no_task", help = catalog::TASK_HELP)]
    task: Option<String>,
    #[arg(long, help = catalog::NO_TASK_HELP)]
    no_task: bool,
    #[arg(long, value_name = "NAME", help = catalog::SUPERSEDES_HELP)]
    supersedes: Option<String>,
    #[arg(long, value_name = "NAME", help = catalog::ASSIGNEE_HELP)]
    assignee: Option<String>,
    #[arg(long, value_name = "SLUG", help = catalog::NAME_HELP)]
    name: Option<String>,
    #[arg(long, value_name = "NAME", help = catalog::AGENT_HELP)]
    agent: Option<String>,
    #[arg(long, conflicts_with = "global", help = catalog::LOCAL_HELP)]
    local: bool,
    #[arg(long, conflicts_with = "notebook", help = catalog::GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct BindArgs {
    #[arg(value_name = "RECORD", help = catalog::RECORD_HELP)]
    record: String,
    #[arg(value_name = "BINDING", required_unless_present = "remove", help = catalog::BINDINGS_HELP)]
    bindings: Vec<String>,
    #[arg(long, value_name = "BINDING", help = catalog::REPLACE_HELP)]
    replace: Option<String>,
    #[arg(long, value_name = "BINDING", conflicts_with_all = ["bindings", "replace"], help = catalog::REMOVE_HELP)]
    remove: Option<String>,
    #[arg(long, conflicts_with_all = ["notebook", "bindings", "replace"], help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct ShowArgs {
    #[arg(value_name = "NAME", help = catalog::RECORD_HELP)]
    name: String,
    #[arg(long, conflicts_with = "notebook", help = catalog::SHOW_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct ListArgs {
    #[arg(value_name = "TEXT", help = catalog::LIST_TEXT_HELP)]
    words: Vec<String>,
    #[arg(long, value_name = "TAG", help = catalog::LIST_TAG_HELP)]
    tag: Option<String>,
    #[arg(long, value_name = "NAME", help = catalog::LIST_AUTHOR_HELP)]
    author: Option<String>,
    #[arg(long, value_name = "NAME", help = catalog::LIST_ASSIGNEE_HELP)]
    assignee: Option<String>,
    #[arg(long, value_name = "PATH", help = catalog::LIST_PATH_HELP)]
    path: Option<String>,
    #[arg(long, value_name = "NAME", help = catalog::LIST_TASK_HELP)]
    task: Option<String>,
    #[arg(long = "field", value_name = "NAME[=VALUE]", help = catalog::LIST_FIELD_HELP)]
    fields: Vec<String>,
    #[arg(long, help = catalog::ARCHIVE_HELP)]
    archive: bool,
    #[arg(long, conflicts_with = "global", help = catalog::LIST_LOCAL_HELP)]
    local: bool,
    #[arg(long, conflicts_with = "notebook", help = catalog::LIST_GLOBAL_HELP)]
    global: bool,
    #[arg(long, value_name = "N", help = catalog::LIMIT_HELP)]
    limit: Option<usize>,
}

#[derive(Debug, Args)]
struct StartArgs {
    #[arg(value_name = "TASK", required = true, help = catalog::START_TASK_HELP)]
    task: Vec<String>,
    #[arg(long, conflicts_with = "notebook", help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct LogArgs {
    #[arg(help = catalog::LOG_TEXT_HELP)]
    text: String,
    #[arg(long, value_name = "NAME", help = catalog::LOG_TASK_HELP)]
    task: Option<String>,
    #[arg(long, conflicts_with = "notebook", help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct CloseArgs {
    #[arg(value_name = "TASK", help = catalog::CLOSE_TASK_HELP)]
    task: Option<String>,
    #[arg(long, value_name = "TEXT", help = catalog::OUTCOME_HELP)]
    outcome: Option<String>,
    #[arg(long, conflicts_with = "keep_records", help = catalog::WITH_RECORDS_HELP)]
    with_records: bool,
    #[arg(long, help = catalog::KEEP_RECORDS_HELP)]
    keep_records: bool,
    #[arg(long, conflicts_with = "notebook", help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct NamesArgs {
    #[arg(value_name = "NAME", required = true, help = catalog::NAMES_HELP)]
    names: Vec<String>,
    #[arg(long, conflicts_with = "notebook", help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
#[command(group = clap::ArgGroup::new("destination").required(true))]
struct MoveArgs {
    #[arg(value_name = "NAME", required = true, help = catalog::MOVE_NAMES_HELP)]
    names: Vec<String>,
    #[arg(long, group = "destination", help = catalog::MOVE_SHARED_HELP)]
    shared: bool,
    #[arg(long, group = "destination", help = catalog::MOVE_LOCAL_HELP)]
    local: bool,
    #[arg(long, group = "destination", help = catalog::MOVE_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct ContextArgs {
    #[arg(value_name = "PATH", help = catalog::CONTEXT_PATHS_HELP)]
    paths: Vec<PathBuf>,
    #[arg(long, value_name = "TEXT", conflicts_with = "paths", help = catalog::CONTEXT_PROMPT_HELP)]
    prompt: Option<String>,
    #[arg(long, conflicts_with = "notebook", help = catalog::NOTEBOOK_GLOBAL_HELP)]
    global: bool,
}

#[derive(Debug, Args)]
struct HookArgs {
    #[arg(long, value_enum, help = catalog::HOOK_AGENT_HELP)]
    agent: Agent,
}

/// The harnesses `anb hook` reads events from.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Agent {
    ClaudeCode,
    Codex,
    Pi,
}

impl Agent {
    fn harness(self) -> Box<dyn Hooks> {
        match self {
            Agent::ClaudeCode => Box::new(ClaudeCode),
            Agent::Codex => Box::new(Codex),
            Agent::Pi => Box::new(Pi),
        }
    }
}

#[derive(Debug, Args)]
struct SetupArgs {
    #[arg(long, help = catalog::SETUP_YES_HELP)]
    yes: bool,
    #[arg(long = "agent", value_enum, value_name = "AGENT", help = catalog::SETUP_AGENT_HELP)]
    agents: Vec<SetupAgent>,
    #[arg(long, value_enum, conflicts_with_all = ["remove", "global"], help = catalog::SETUP_LEVEL_HELP)]
    level: Option<SetupLevel>,
    #[arg(long, value_enum, conflicts_with = "remove", help = catalog::SETUP_RULES_HELP)]
    rules: Option<SetupRules>,
    #[arg(long = "ci", value_enum, value_name = "FORGE", conflicts_with_all = ["remove", "global"], help = catalog::SETUP_CI_HELP)]
    forges: Vec<SetupForge>,
    #[arg(long, conflicts_with_all = ["remove", "global"], help = catalog::SETUP_GIT_HOOK_HELP)]
    git_hook: bool,
    #[arg(long = "extends", value_name = "FILE", conflicts_with_all = ["remove", "global"], help = catalog::SETUP_EXTENDS_HELP)]
    extends: Vec<String>,
    #[arg(long, conflicts_with_all = ["agents", "notebook"], help = catalog::SETUP_GLOBAL_HELP)]
    global: bool,
    #[arg(long, value_name = "DIR", requires = "global", help = catalog::SETUP_CLAUDE_CONFIG_DIR_HELP)]
    claude_config_dir: Option<PathBuf>,
    #[command(flatten)]
    instead: SetupInstead,
}

impl SetupArgs {
    /// Whether the command line names no option of its own, which on a
    /// terminal starts the wizard.
    fn names_nothing(&self) -> bool {
        !self.yes
            && self.agents.is_empty()
            && self.level.is_none()
            && self.rules.is_none()
            && self.forges.is_empty()
            && !self.git_hook
            && self.extends.is_empty()
            && !self.global
            && !self.instead.remove
            && !self.instead.check
    }
}

/// What `anb setup` does in place of installing.
#[derive(Debug, Args)]
struct SetupInstead {
    #[arg(long, conflicts_with = "check", help = catalog::SETUP_REMOVE_HELP)]
    remove: bool,
    #[arg(long, conflicts_with = "global", help = catalog::SETUP_CHECK_HELP)]
    check: bool,
}

/// The agents `anb setup --agent` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum SetupAgent {
    ClaudeCode,
    Codex,
    Pi,
    AgentsMd,
    None,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SetupLevel {
    Full,
    Session,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SetupRules {
    List,
    Native,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum SetupForge {
    Github,
    Gitlab,
    None,
}

#[derive(Debug, Args)]
struct MigrateArgs {
    #[arg(long, help = catalog::MIGRATE_GLOBAL_HELP)]
    global: bool,
    #[arg(long, help = catalog::DRY_RUN_HELP)]
    dry_run: bool,
}

#[derive(Debug, Args)]
struct UpdateArgs {
    #[arg(value_name = "VERSION", help = catalog::UPDATE_VERSION_HELP)]
    version: Option<semver::Version>,
    #[arg(long, help = catalog::UPDATE_YES_HELP)]
    yes: bool,
}

#[derive(Debug, Args)]
struct SkillArgs {
    #[arg(value_name = "DIRECTORY", help = catalog::SKILL_DIRECTORY_HELP)]
    directory: Option<PathBuf>,
    #[arg(long, requires = "directory", help = catalog::SKILL_CHECK_HELP)]
    check: bool,
}

/// `--field`'s `name=value`.
fn field(text: &str) -> Result<(String, String), &'static str> {
    text.split_once('=')
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .ok_or(catalog::FIELD_FORM)
}

/// Where a command runs, and the notebook directory its command line names.
struct Origin {
    directory: PathBuf,
    notebook: Option<PathBuf>,
}

impl Origin {
    /// The project's notebook: `--notebook` from the working directory,
    /// else `ANB_NOTEBOOK` from the root of the repository, else
    /// `.agent-notebook` there. The variable is exported once and outlives
    /// every `cd`, which is why it is not read from the working directory.
    fn project_notebook(&self) -> PathBuf {
        if let Some(named) = &self.notebook {
            return self.directory.join(named);
        }
        let root = project_anchor(&self.directory);
        match notebook_variable() {
            Some(named) => root.join(named),
            None => root.join(NOTEBOOK_DIR),
        }
    }

    /// Whether `--notebook` or `ANB_NOTEBOOK` names the notebook, so that
    /// no directory above is searched.
    fn names_notebook(&self) -> bool {
        self.notebook.is_some() || notebook_variable().is_some()
    }
}

/// This program's command line split at its subcommand, the first word that
/// is neither a global option nor the value of one: the notebook
/// `--notebook` names, and the words from the subcommand on.
fn command_line() -> (Option<PathBuf>, Vec<std::ffi::OsString>) {
    let mut notebook = None;
    let mut words = std::env::args_os().skip(1);
    while let Some(word) = words.next() {
        match word.to_str() {
            Some("--json") => {}
            Some("--notebook") => notebook = words.next().map(PathBuf::from),
            Some(option) if option.starts_with("--notebook=") => {
                notebook = Some(PathBuf::from(&option["--notebook=".len()..]));
            }
            _ => return (notebook, std::iter::once(word).chain(words).collect()),
        }
    }
    (notebook, Vec::new())
}

/// Whether `error` is a command line of `anb hook` that does not parse,
/// as opposed to a request for help or the version.
fn is_hook(error: &clap::Error) -> bool {
    use clap::error::ErrorKind;
    if matches!(
        error.kind(),
        ErrorKind::DisplayHelp
            | ErrorKind::DisplayVersion
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    ) {
        return false;
    }
    command_line().1.first().and_then(|word| word.to_str()) == Some("hook")
}

/// Whether `words`, from the subcommand on, are the hook command of an
/// earlier release and ask for neither help nor the version, which clap
/// answers.
fn is_earlier_hook(words: &[std::ffi::OsString]) -> bool {
    let Some(words) = words
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<Vec<&str>>>()
    else {
        return false;
    };
    let asks_clap = words
        .iter()
        .any(|word| matches!(*word, "--help" | "-h" | "--version" | "-V"));
    !asks_clap && harness::is_earlier_command(&words)
}

fn notebook_variable() -> Option<std::ffi::OsString> {
    std::env::var_os(NOTEBOOK_ENV).filter(|named| !named.is_empty())
}

/// The entry point of the command line. A wrong command line exits
/// with clap's code 2, as a command that cannot run does, except for
/// `anb hook`: an agent's harness blocks the session's action on exit 2
/// from a hook, so a hook entry this anb cannot parse exits 1, which the
/// harness reports without blocking anything.
#[must_use]
pub fn main() -> ExitCode {
    let (notebook, words) = command_line();
    if is_earlier_hook(&words) {
        return run_earlier_hook(&Origin {
            directory: std::env::current_dir().unwrap_or_default(),
            notebook,
        });
    }
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if is_hook(&error) => {
            let _ = error.print();
            eprintln!("{}", catalog::UNKNOWN_HOOK_COMMAND);
            return ExitCode::FAILURE;
        }
        Err(error) => error.exit(),
    };
    let origin = Origin {
        directory: std::env::current_dir().unwrap_or_default(),
        notebook: cli.notebook,
    };
    let start = &origin;
    let json = cli.json;
    let outcome = match cli.command {
        Command::Setup(args) => run_setup(start, &args, json),
        Command::Check(mut args) => {
            if json {
                args.output_format = Format::Json;
            }
            run_check(start, &args)
        }
        Command::Add(args) => run_add(start, &args, json),
        Command::Bind(args) => run_bind(start, &args, json),
        Command::Show(args) => run_show(start, &args, json),
        Command::List(args) => run_list(start, &args, json),
        Command::Move(args) => run_move(start, &args, json),
        Command::Migrate(args) => run_migrate(start, &args, json),
        Command::Start(args) => run_start(start, &args, json),
        Command::Log(args) => run_log(start, &args, json),
        Command::Close(args) => run_close(start, &args, json),
        Command::Archive(args) => run_archive_or_restore(start, &args, json, write::archive),
        Command::Restore(args) => run_archive_or_restore(start, &args, json, write::restore),
        Command::Context(args) => run_context(start, &args, json),
        Command::Hook(args) => Ok(run_hook(start, &args)),
        Command::Skill(args) => run_skill(&args, json),
        Command::Update(args) => run_update(start, &args, json),
    };
    match outcome {
        Ok(exit) => exit,
        Err(refusal) if json => {
            let _ = writeln!(
                io::stdout(),
                "{}",
                serde_json::to_value(&*refusal).unwrap_or_default()
            );
            ExitCode::from(2)
        }
        Err(refusal) => {
            let _ = report::refusal(&refusal, styled(&io::stderr()), &mut io::stderr());
            offer_after(&refusal);
            ExitCode::from(2)
        }
    }
}

/// After a write refused for the notebook's `min-version`, on a terminal,
/// the offer to install that version; once it is installed, the refused
/// command to run again. The write stays refused, whatever the answer.
fn offer_after(refusal: &Message) {
    let Message::VersionTooOld {
        required,
        version,
        command: Some(command),
        ..
    } = refusal
    else {
        return;
    };
    if !on_a_terminal() {
        return;
    }
    let requirement = Requirement {
        required: required.clone(),
        version: version.clone(),
        command: Some(command.clone()),
    };
    if !update::offer(&mut Cliclack::new(styled(&io::stderr())), &requirement) {
        return;
    }
    let refused = std::iter::once("anb".to_owned())
        .chain(
            std::env::args_os()
                .skip(1)
                .map(|arg| arg.to_string_lossy().into_owned()),
        )
        .collect();
    let outcome = install(command, required, false).and_then(|mut reply| {
        if let Reply::Installed { next, .. } = &mut reply {
            *next = Some(refused);
        }
        print_replies(&[reply], false)
    });
    if let Err(refusal) = outcome {
        let _ = report::refusal(&refusal, styled(&io::stderr()), &mut io::stderr());
    }
}

/// `anb update`: installs the version named when it is not the running
/// one, or the notebook's `min-version` when this anb does not meet it,
/// the way this anb was installed: with `--yes`, or after asking at a
/// terminal.
fn run_update(start: &Origin, args: &UpdateArgs, json: bool) -> Result<ExitCode, Refusal> {
    let version = update::version();
    let target = if let Some(target) = &args.version {
        if target.cmp_precedence(&version) == Ordering::Equal {
            return print_replies(
                &[Reply::Unchanged {
                    version,
                    required: None,
                }],
                json,
            );
        }
        target.clone()
    } else {
        let location = find_notebook(start, false)?;
        let tree = WorkingTree::open(location.root.clone());
        let storage = FsStorage::new(location.directory.clone());
        let config = settings::load(&storage, &tree, &location.name, location.global);
        let Some(required) = config.unmet_min_version(&version) else {
            let required = config.min_version.map(|required| required.version);
            return print_replies(&[Reply::Unchanged { version, required }], json);
        };
        required.version.clone()
    };
    let command = update::command(&target)?;
    if !args.yes {
        if json || !on_a_terminal() {
            return Err(Box::new(Message::NoConsent));
        }
        let requirement = Requirement {
            required: target.clone(),
            version,
            command: Some(command.clone()),
        };
        if !update::offer(&mut Cliclack::new(styled(&io::stderr())), &requirement) {
            return Ok(ExitCode::from(2));
        }
    }
    let reply = install(&command, &target, json)?;
    print_replies(&[reply], json)
}

/// Runs `command`, which installs `version`, after the line that names it.
/// With `json` the package manager's output goes to standard error, so
/// that standard output holds the reply alone.
fn install(command: &[String], version: &semver::Version, json: bool) -> Result<Reply, Refusal> {
    let _ = report::status_line(
        &catalog::running(command),
        styled(&io::stderr()),
        &mut io::stderr(),
    );
    let stdout = if json {
        Stdio::from(io::stderr())
    } else {
        Stdio::inherit()
    };
    update::run(command, version, stdout)
}

type Refusal = Box<Message>;

/// A notebook on disk: the repository it stands in, its directory, and
/// the name messages give the directory.
struct NotebookDir {
    root: PathBuf,
    directory: PathBuf,
    name: String,
    global: bool,
}

/// The notebook of the project `start` runs in, or with `global` the
/// global notebook in the home directory.
fn find_notebook(start: &Origin, global: bool) -> Result<NotebookDir, Refusal> {
    let location = if global {
        let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) else {
            return Err(Box::new(Message::NoNotebook {
                directory: "~".to_owned(),
            }));
        };
        let home = PathBuf::from(home);
        NotebookDir {
            directory: home.join(NOTEBOOK_DIR),
            root: home,
            name: format!("~/{NOTEBOOK_DIR}"),
            global: true,
        }
    } else {
        let root = project_anchor(&start.directory).to_path_buf();
        let directory = start.project_notebook();
        NotebookDir {
            name: relative_name(&root, &directory),
            directory,
            root,
            global: false,
        }
    };
    if location.directory.is_dir() {
        return Ok(location);
    }
    if global || start.names_notebook() {
        return Err(Box::new(Message::NoNotebookAt {
            path: location.directory.display().to_string(),
        }));
    }
    Err(Box::new(Message::NoNotebook {
        directory: start.directory.display().to_string(),
    }))
}

/// `directory` as messages name it: from the repository root when it is
/// inside the repository, else whole.
fn relative_name(root: &Path, directory: &Path) -> String {
    match existing_canonical(directory).strip_prefix(existing_canonical(root)) {
        Ok(relative) => relative.display().to_string(),
        Err(_) => directory
            .canonicalize()
            .unwrap_or_else(|_| directory.to_path_buf())
            .display()
            .to_string(),
    }
}

/// `path` canonical up to the last directory that exists, with the names
/// below it as given: a notebook setup has not created yet compares with
/// its repository by the same form of path. On Windows that form expands
/// a short name such as `RUNNER~1` the working directory may hold.
fn existing_canonical(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => existing_canonical(parent).join(name),
        _ => path.to_path_buf(),
    }
}

/// The notebook's storage and settings to read, refused when the notebook
/// is written in format 1. A newer format is read as far as this build
/// understands it.
fn open(location: &NotebookDir, tree: &impl Tree) -> Result<(FsStorage, Config), Refusal> {
    let storage = FsStorage::new(location.directory.clone());
    let config = settings::load(&storage, tree, &location.name, location.global);
    ensure_current(&storage, &config, location)?;
    Ok((storage, config))
}

/// The files of the project for a command whose answer or writes depend
/// on git's view of them, refused where git fails.
fn tree_to_write(location: &NotebookDir) -> Result<WorkingTree, Refusal> {
    let tree = WorkingTree::open(location.root.clone());
    if let Probe::Failed { detail } = tree.probe() {
        return Err(git_failed(location, detail.clone()));
    }
    Ok(tree)
}

/// Refuses a command that changes a project's notebook where git fails,
/// for a command that lists no files. The global notebook stands in no
/// repository, so git is not asked.
fn ensure_git_works(location: &NotebookDir) -> Result<(), Refusal> {
    if location.global {
        return Ok(());
    }
    match git::probe(&location.root) {
        Probe::Failed { detail } => Err(git_failed(location, detail)),
        Probe::Repository | Probe::NoRepository => Ok(()),
    }
}

fn git_failed(location: &NotebookDir, detail: Option<String>) -> Refusal {
    Box::new(Message::GitFailed {
        directory: location.root.display().to_string(),
        detail,
    })
}

/// The files of the project for a command that only reads: where git
/// fails, every file under the project directory.
fn tree_to_read(location: &NotebookDir) -> WorkingTree {
    let tree = WorkingTree::open(location.root.clone());
    match tree.probe() {
        Probe::Failed { .. } => tree.with_every_file(),
        Probe::Repository | Probe::NoRepository => tree,
    }
}

/// The warning a command that only reads prints before its answer when
/// git failed as `tree` was opened.
fn git_failed_reading(location: &NotebookDir, tree: &WorkingTree) -> Option<Message> {
    let Probe::Failed { detail } = tree.probe() else {
        return None;
    };
    Some(Message::GitFailedReading {
        directory: location.root.display().to_string(),
        detail: detail.clone(),
    })
}

/// Writes `warning` to standard error, as an object with `json`, unless
/// the settings silence it.
fn warn(warning: Option<Message>, config: &Config, json: bool) {
    let Some(warning) = warning.filter(|warning| check::level(warning, config).is_some()) else {
        return;
    };
    let stderr = io::stderr();
    let _ = if json {
        writeln!(
            stderr.lock(),
            "{}",
            serde_json::to_value(&warning).unwrap_or_default()
        )
    } else {
        report::diagnostic(&warning, styled(&stderr), &mut stderr.lock())
    };
}

/// Refuses a notebook of format 1: one whose `config.toml` names format 1,
/// or one without `config.toml`, which 0.10 never wrote and `setup` and
/// `migrate` always write. A directory that cannot be read is not refused
/// here, so that the read which follows reports why.
fn ensure_current(
    storage: &FsStorage,
    config: &Config,
    location: &NotebookDir,
) -> Result<(), Refusal> {
    let settings = storage.exists(TEAM_FILE).unwrap_or(true);
    if config.format < FORMAT || !settings {
        return Err(Box::new(if location.global {
            Message::GlobalOlderFormat
        } else {
            Message::OlderFormat
        }));
    }
    Ok(())
}

/// The notebook's storage and settings to write, refused as well when this
/// anb is older than the notebook's `min-version`, or the notebook is
/// written in a format newer than this build writes.
fn open_to_write(location: &NotebookDir, tree: &impl Tree) -> Result<(FsStorage, Config), Refusal> {
    let (storage, config) = open(location, tree)?;
    ensure_writable(&config)?;
    Ok((storage, config))
}

/// Refuses a write as [`Config::ensure_writable`] does for this anb, with
/// the command that installs the required version.
fn ensure_writable(config: &Config) -> Result<(), Refusal> {
    config
        .ensure_writable(&update::version())
        .map_err(|mut refusal| {
            name_install_command(refusal.as_mut());
            refusal
        })
}

/// Fills the `command` of a message about an unmet `min-version`: the one
/// that installs the required version the way this anb was installed. The
/// Core leaves it `None` because it knows no package manager.
fn name_install_command(message: &mut Message) {
    if let Message::VersionTooOld {
        required, command, ..
    }
    | Message::CheckedByOlderVersion {
        required, command, ..
    }
    | Message::ReadByOlderVersion {
        required, command, ..
    } = message
    {
        *command = update::command(required).ok();
    }
}

/// The notebook's `min-version` when this anb does not meet it.
fn requirement(config: &Config) -> Option<Requirement> {
    let version = update::version();
    let required = config.unmet_min_version(&version)?.version.clone();
    Some(Requirement {
        command: update::command(&required).ok(),
        required,
        version,
    })
}

/// Before a command that only reads, the warning that this anb does not
/// meet the notebook's `min-version`, on standard error when it is a
/// terminal. A program reads the refusal of a write instead, and an agent
/// the session text.
fn warn_reader(config: &Config, json: bool) {
    let stderr = io::stderr();
    if json || !stderr.is_terminal() {
        return;
    }
    let Some(Requirement {
        required,
        version,
        command,
    }) = requirement(config)
    else {
        return;
    };
    let message = Message::ReadByOlderVersion {
        required,
        version,
        command,
    };
    let _ = report::diagnostic(&message, styled(&stderr), &mut stderr.lock());
}

fn read_notebook(storage: &FsStorage, location: &NotebookDir) -> Result<Notebook, Refusal> {
    Notebook::load(storage, &location.name).map_err(|error| unreadable(&location.root, error))
}

/// The notebook's lock; a wait for it is announced on standard error.
fn lock(location: &NotebookDir) -> Result<state::Lock, Refusal> {
    state::lock(&location.directory, || {
        let _ = report::status_line(
            &catalog::blocking(),
            styled(&io::stderr()),
            &mut io::stderr(),
        );
    })
    .map_err(|error| {
        Box::new(Message::Unwritable {
            path: format!("{}/local/state/lock", location.name),
            detail: error.to_string(),
        })
    })
}

fn run_add(start: &Origin, args: &AddArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    if args.global {
        return add(&location, &MemoryTree::new(), args, json);
    }
    let tree = tree_to_write(&location)?;
    add(&location, &tree, args, json)
}

fn add(
    location: &NotebookDir,
    tree: &impl Tree,
    args: &AddArgs,
    json: bool,
) -> Result<ExitCode, Refusal> {
    let (mut storage, config) = open_to_write(location, tree)?;
    let (author, author_from) = author()?;
    let body = body(args)?;
    let _lock = lock(location)?;
    let notebook = read_notebook(&storage, location)?;
    let named = |text: &String| {
        write::existing(&notebook, text, &config).map(|file| file.record.name().clone())
    };
    let task = match (&args.task, args.no_task) {
        (Some(task), _) => Some(named(task)?),
        (None, true) => None,
        (None, false) => match current_task(location, &notebook) {
            CurrentTask::One(task) => Some(task),
            CurrentTask::None | CurrentTask::Several { .. } => None,
        },
    };
    let draft = Draft {
        record_type: record_type(&args.record_type),
        title: args.title.clone(),
        body,
        name: args.name.clone(),
        author,
        author_from,
        agent: agent(args.agent.as_ref()),
        created: jiff::Zoned::now().date().to_string(),
        task,
        supersedes: args.supersedes.as_ref().map(named).transpose()?,
        assignee: args.assignee.clone(),
        paths: args.paths.clone(),
        links: args.links.clone(),
        tags: args.tags.clone(),
        fields: args.fields.clone(),
        local: args.local,
    };
    let reply = write::add(&mut storage, &notebook, tree, &config, &draft)?;
    print_replies(&[reply], json)
}

/// The author of a new record: `ANB_AUTHOR` when it is set, else git's
/// `user.name`.
fn author() -> Result<(String, AuthorSource), Refusal> {
    if let Some(author) = std::env::var("ANB_AUTHOR")
        .ok()
        .filter(|author| !author.is_empty())
    {
        return Ok((author, AuthorSource::AnbAuthor));
    }
    git::user_name()
        .map(|author| (author, AuthorSource::GitUserName))
        .ok_or_else(|| Box::new(Message::NoAuthor))
}

/// The body of a new record: `--body`, or the file `--body-file` names,
/// `-` for standard input.
fn body(args: &AddArgs) -> Result<String, Refusal> {
    if let Some(body) = &args.body {
        return Ok(body.clone());
    }
    let Some(path) = &args.body_file else {
        return Ok(String::new());
    };
    let unreadable = |error: io::Error| {
        Box::new(Message::Unreadable {
            path: path.display().to_string(),
            detail: error.to_string(),
        })
    };
    if path.as_os_str() == "-" {
        let mut text = String::new();
        io::stdin().read_to_string(&mut text).map_err(unreadable)?;
        return Ok(text);
    }
    std::fs::read_to_string(path).map_err(unreadable)
}

fn current_task(location: &NotebookDir, notebook: &Notebook) -> CurrentTask {
    current_task_of(location, notebook, session().as_deref())
}

/// The current task as `session` finds it.
fn current_task_of(
    location: &NotebookDir,
    notebook: &Notebook,
    session: Option<&str>,
) -> CurrentTask {
    let branch = branch(location);
    state::current_task(&location.directory, notebook, session, branch.as_deref())
}

/// The session the harness reported to this command: `ANB_SESSION`, which
/// the hooks of Claude Code and Pi export, else the thread of Codex.
fn session() -> Option<String> {
    std::env::var("ANB_SESSION")
        .ok()
        .filter(|session| !session.is_empty())
        .or_else(Codex::thread)
}

fn record_type(word: &str) -> Type {
    Type::ALL
        .into_iter()
        .find(|record_type| record_type.word() == word)
        .unwrap_or(Type::Note)
}

/// `anb start`.
fn run_start(start: &Origin, args: &StartArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    if location.global {
        return start_task(&location, &MemoryTree::new(), args, json);
    }
    let tree = tree_to_write(&location)?;
    start_task(&location, &tree, args, json)
}

fn start_task(
    location: &NotebookDir,
    tree: &impl Tree,
    args: &StartArgs,
    json: bool,
) -> Result<ExitCode, Refusal> {
    let (mut storage, config) = open_to_write(location, tree)?;
    let branch = branch(location);
    let recorded = branch
        .as_deref()
        .filter(|branch| !git::is_default_branch(&location.root, branch));
    let person = author().ok().map(|(person, _)| person);
    let _lock = lock(location)?;
    let notebook = read_notebook(&storage, location)?;
    let reply = write::start(
        &mut storage,
        &notebook,
        &config,
        &args.task.join(" "),
        recorded,
        person.as_deref(),
    )?;
    if let Reply::Started { record, .. } = &reply {
        state::set_current_task(
            &location.directory,
            record.as_str(),
            session().as_deref(),
            branch.as_deref(),
        )
        .map_err(|error| state_unwritable(location, &error))?;
    }
    print_replies(&[reply], json)
}

/// The branch checked out in the repository the notebook stands in; none
/// for the global notebook, which stands in no repository.
fn branch(location: &NotebookDir) -> Option<String> {
    if location.global {
        return None;
    }
    git::branch(&location.root)
}

/// `anb log`.
fn run_log(start: &Origin, args: &LogArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    ensure_git_works(&location)?;
    let (mut storage, config) = open_to_write(&location, &MemoryTree::new())?;
    let entry = entry(&args.text)?;
    let _lock = lock(&location)?;
    let notebook = read_notebook(&storage, &location)?;
    let task = task_or_current(&location, &notebook, args.task.as_deref())?;
    let reply = write::log(&mut storage, &notebook, &config, &task, &entry)?;
    print_replies(&[reply], json)
}

type MoveRecords = fn(&mut FsStorage, &Notebook, &Config, &[String]) -> Result<Vec<Reply>, Refusal>;

/// `anb archive` and `anb restore`: `move_records` moves the named
/// records between the working set and the archive.
fn run_archive_or_restore(
    start: &Origin,
    args: &NamesArgs,
    json: bool,
    move_records: MoveRecords,
) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    ensure_git_works(&location)?;
    let (mut storage, config) = open_to_write(&location, &MemoryTree::new())?;
    let _lock = lock(&location)?;
    let notebook = read_notebook(&storage, &location)?;
    let replies = move_records(&mut storage, &notebook, &config, &args.names)?;
    print_replies(&replies, json)
}

/// `anb close`.
fn run_close(start: &Origin, args: &CloseArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    if location.global {
        return close_task(&location, &MemoryTree::new(), args, json);
    }
    let tree = tree_to_write(&location)?;
    close_task(&location, &tree, args, json)
}

fn close_task(
    location: &NotebookDir,
    tree: &impl Tree,
    args: &CloseArgs,
    json: bool,
) -> Result<ExitCode, Refusal> {
    let (mut storage, config) = open_to_write(location, tree)?;
    let outcome = args.outcome.as_deref().map(entry).transpose()?;
    let records = match (args.with_records, args.keep_records) {
        (true, _) => Some(CloseRecords::Archive),
        (_, true) => Some(CloseRecords::Keep),
        _ => None,
    };
    let _lock = lock(location)?;
    let notebook = read_notebook(&storage, location)?;
    let task = task_or_current(location, &notebook, args.task.as_deref())?;
    let mut reply = write::close(
        &mut storage,
        &notebook,
        &config,
        &task,
        outcome.as_ref(),
        records,
    )?;
    if let Reply::Closed { record, files, .. } = &mut reply {
        state::clear_current_task(&location.directory, record.as_str())
            .map_err(|error| state_unwritable(location, &error))?;
        *files = measure_working_files(location, record);
    }
    print_replies(&[reply], json)
}

/// The task's directory of working files, `local/files/<task>/`, with
/// how many files it holds at any depth and their bytes.
fn measure_working_files(location: &NotebookDir, task: &Name) -> Option<WorkingFiles> {
    let relative = format!("local/files/{task}");
    let directory = location.directory.join(&relative);
    if !directory.is_dir() {
        return None;
    }
    let (mut count, mut bytes) = (0, 0);
    let mut pending = vec![directory];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                pending.push(entry.path());
            } else if metadata.is_file() {
                count += 1;
                bytes += metadata.len();
            }
        }
    }
    Some(WorkingFiles {
        directory: format!("{}/{relative}", location.name),
        count,
        bytes,
    })
}

/// A log entry of today by the author of new records.
fn entry(text: &str) -> Result<Entry, Refusal> {
    let (author, _) = author()?;
    Ok(Entry {
        date: jiff::Zoned::now().date().to_string(),
        author,
        agent: agent(None),
        text: text.to_owned(),
    })
}

/// `--agent` when it is given, else `ANB_AGENT`, else Codex in a command
/// that Codex runs.
fn agent(given: Option<&String>) -> Option<String> {
    given
        .cloned()
        .or_else(|| {
            std::env::var("ANB_AGENT")
                .ok()
                .filter(|agent| !agent.is_empty())
        })
        .or_else(|| Codex::thread().map(|_| Codex::AGENT.to_owned()))
}

/// The task `named` names, else the current task.
fn task_or_current(
    location: &NotebookDir,
    notebook: &Notebook,
    named: Option<&str>,
) -> Result<String, Refusal> {
    if let Some(named) = named {
        return Ok(named.to_owned());
    }
    match current_task(location, notebook) {
        CurrentTask::One(task) => Ok(task.to_string()),
        CurrentTask::None => Err(Box::new(Message::NoTask)),
        CurrentTask::Several { branch, tasks } => {
            Err(Box::new(Message::TasksOnBranch { branch, tasks }))
        }
    }
}

fn state_unwritable(location: &NotebookDir, error: &io::Error) -> Refusal {
    Box::new(Message::Unwritable {
        path: format!("{}/local/state", location.name),
        detail: error.to_string(),
    })
}

fn run_bind(start: &Origin, args: &BindArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    if location.global {
        return bind(&location, &MemoryTree::new(), &NoHistory, args, json);
    }
    let tree = tree_to_write(&location)?;
    match GitHistory::open(&location.root) {
        Some(history) => bind(&location, &tree, &history, args, json),
        None => bind(&location, &tree, &NoHistory, args, json),
    }
}

fn bind(
    location: &NotebookDir,
    tree: &impl Tree,
    history: &impl History,
    args: &BindArgs,
    json: bool,
) -> Result<ExitCode, Refusal> {
    let (mut storage, config) = open_to_write(location, tree)?;
    let _lock = lock(location)?;
    let notebook = read_notebook(&storage, location)?;
    let replies = match &args.remove {
        Some(binding) => vec![write::unbind(
            &mut storage,
            &notebook,
            &config,
            &args.record,
            binding,
        )?],
        None => write::bind(
            &mut Opened {
                storage: &mut storage,
                notebook: &notebook,
                config: &config,
            },
            tree,
            history,
            &args.record,
            &args.bindings,
            args.replace.as_deref(),
        )?,
    };
    print_replies(&replies, json)
}

fn print_replies(replies: &[Reply], json: bool) -> Result<ExitCode, Refusal> {
    let mut stdout = io::stdout().lock();
    let written = report::replies(replies, json, styled(&io::stdout()), &mut stdout);
    finish(written.and_then(|()| stdout.flush()))
}

/// `anb show`: the record of that name in the project's notebook, or with
/// `--global` in the global one when the project has no notebook or no
/// record of that name.
fn run_show(start: &Origin, args: &ShowArgs, json: bool) -> Result<ExitCode, Refusal> {
    let view = match project_view(start, &args.name, json) {
        Ok(view) => view,
        Err(refusal)
            if args.global
                && matches!(
                    *refusal,
                    Message::NoNotebook { .. }
                        | Message::NoNotebookAt { .. }
                        | Message::NoRecord { .. }
                ) =>
        {
            global_view(start, &args.name)?
        }
        Err(refusal) => return Err(refusal),
    };
    let mut stdout = io::stdout().lock();
    finish(report::show(&view, json, &mut stdout).and_then(|()| stdout.flush()))
}

fn project_view(start: &Origin, name: &str, json: bool) -> Result<View, Refusal> {
    let location = find_notebook(start, false)?;
    let tree = tree_to_read(&location);
    let (storage, config) = open(&location, &tree)?;
    warn_reader(&config, json);
    let git_failed = git_failed_reading(&location, &tree);
    let history = match git_failed {
        Some(_) => None,
        None => GitHistory::open(&location.root),
    };
    warn(git_failed, &config, json);
    let notebook = read_notebook(&storage, &location)?;
    let file = write::existing(&notebook, name, &config)?;
    match history {
        Some(history) => view(&location, &notebook, &config, file, &tree, &history),
        None => view(&location, &notebook, &config, file, &tree, &NoHistory),
    }
}

fn global_view(start: &Origin, name: &str) -> Result<View, Refusal> {
    let location = find_notebook(start, true)?;
    let tree = MemoryTree::new();
    let (storage, config) = open(&location, &tree)?;
    let notebook = read_notebook(&storage, &location)?;
    let file = write::existing(&notebook, name, &config)?;
    view(&location, &notebook, &config, file, &tree, &NoHistory)
}

/// What `anb show` prints of `file`.
fn view(
    location: &NotebookDir,
    notebook: &Notebook,
    config: &Config,
    file: &RecordFile,
    tree: &impl Tree,
    history: &impl History,
) -> Result<View, Refusal> {
    let record = &file.record;
    let max_items = config.messages.max_items as usize;
    let diagnostics =
        check::bindings(notebook, tree, history, file, max_items).map_err(tree_unreadable)?;
    let bindings = record
        .paths()
        .iter()
        .zip(&diagnostics)
        .map(|((item, _), diagnostic)| {
            BindingStatus::of(report::item_text(item), diagnostic.as_ref())
        })
        .collect();
    let links_to = notebook
        .targets(file)
        .into_iter()
        .map(|target| Link {
            record: target.name,
            place: target.record.map(|record| record.place),
        })
        .collect();
    let mut superseded_by = Vec::new();
    let mut named_by = Vec::new();
    let mut records = Vec::new();
    for referrer in notebook.referrers(record.name()) {
        let referral = Referral {
            record: referrer.file.record.name().clone(),
            place: referrer.file.place,
            reference: referrer.reference,
        };
        let list = match referrer.reference {
            Reference::Supersedes => &mut superseded_by,
            Reference::Task if file.record_type == Type::Task => &mut records,
            _ => &mut named_by,
        };
        if !list
            .iter()
            .any(|known: &Referral| known.record == referral.record)
        {
            list.push(referral);
        }
    }
    Ok(View {
        name: record.name().clone(),
        record_type: file.record_type,
        place: file.place,
        file: file.path.clone(),
        bindings,
        links_to,
        superseded_by,
        named_by,
        records,
        files: working_files(location, file),
        text: record.print(),
    })
}

/// The files in a task's directory of working files, `local/files/<task>/`.
fn working_files(location: &NotebookDir, file: &RecordFile) -> Vec<WorkingFile> {
    if file.record_type != Type::Task {
        return Vec::new();
    }
    let name = file.record.name().to_string();
    let directory = location.directory.join("local/files").join(&name);
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<WorkingFile> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let metadata = entry.metadata().ok().filter(std::fs::Metadata::is_file)?;
            let base = entry.file_name().to_string_lossy().into_owned();
            Some(WorkingFile {
                path: format!("{}/local/files/{name}/{base}", location.name),
                size: usize::try_from(metadata.len()).unwrap_or(usize::MAX),
            })
        })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files
}

/// `anb migrate`. The run writes only when the migration can be undone:
/// in a project, git holds every file of the notebook or the changes of a
/// migration that began; the global notebook, which is in no repository,
/// is copied beside itself first. It never writes over a journal of 0.10
/// that holds files to recover.
fn run_migrate(start: &Origin, args: &MigrateArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    let mut storage = FsStorage::new(location.directory.clone());
    ensure_migratable(&storage, &location)?;
    let parts = installed_parts(&location, args.global)?;
    let unreadable = |error| unreadable(&location.root, error);
    let store = if args.global {
        None
    } else {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        user_root(home.as_deref())
            .and_then(|user| personal_root(&location.root, &user).ok())
            .filter(|store| store.is_dir())
    };
    let personal_name = store
        .as_ref()
        .map(|store| store.display().to_string())
        .unwrap_or_default();
    let mut personal = store.clone().map(FsStorage::new);
    let copy = args.global.then(|| {
        (
            location
                .directory
                .with_file_name(format!("{NOTEBOOK_DIR}.format-1")),
            format!("~/{NOTEBOOK_DIR}.format-1"),
        )
    });
    let copy_name = copy.as_ref().map(|(_, name)| name.as_str());
    // A code link of the global notebook names a path of no one project,
    // so none is looked up and each becomes a binding as written.
    let tree: Box<dyn Tree> = if args.global {
        Box::new(MemoryTree::new())
    } else {
        Box::new(tree_to_read(&location))
    };
    let plan = |storage: &FsStorage, personal: Option<&FsStorage>| {
        migrate::plan(
            storage,
            personal.map(|store| store as &dyn anb_core::Storage),
            tree.as_ref(),
        )
        .map(|plan| {
            if args.global {
                plan
            } else {
                plan.requiring(update::version())
            }
        })
        .map_err(unreadable)
    };
    // A file of the installed parts that cannot be written is refused
    // after the reply of the records, which are written by then.
    let reply = |planned: &migrate::Plan, parts: Result<Vec<SetupFile>, Refusal>| {
        let (parts, refusal) = match parts {
            Ok(parts) => (parts, None),
            Err(refusal) => (Vec::new(), Some(refusal)),
        };
        let printed = print_replies(
            &[planned.reply(
                &location.name,
                &personal_name,
                copy_name,
                parts,
                args.dry_run,
            )],
            json,
        );
        match refusal {
            Some(refusal) => Err(refusal),
            None => printed,
        }
    };
    if args.dry_run {
        let planned = plan(&storage, personal.as_ref())?;
        return reply(&planned, Ok(parts.files()));
    }
    let begun = migrate::begun(&storage).map_err(unreadable)?;
    if !begun {
        undoable(&location, copy.as_ref(), &parts.paths())?;
    }
    let _lock = lock(&location)?;
    if let (Some((path, name)), false) = (&copy, begun) {
        copied(&location.directory, path).map_err(|error| {
            Box::new(Message::Unwritable {
                path: name.clone(),
                detail: error.to_string(),
            })
        })?;
    }
    let planned = plan(&storage, personal.as_ref())?;
    migrate::apply(
        &mut storage,
        personal
            .as_mut()
            .map(|store| store as &mut dyn anb_core::Storage),
        &planned,
    )
    .map_err(|error| unwritable(&location.root, error))?;
    remove_directories(&location.directory, store.as_deref(), &planned);
    reply(&planned, written(parts))
}

fn written(parts: setup::Setup) -> Result<Vec<SetupFile>, Refusal> {
    let files = parts.files();
    parts.write()?;
    Ok(files)
}

/// Refuses a migration of a notebook that requires a newer anb, that is
/// format 2 or newer already, or that holds the journals of a migration
/// 0.10 did not finish.
fn ensure_migratable(storage: &FsStorage, location: &NotebookDir) -> Result<(), Refusal> {
    ensure_writable(&settings::load(
        storage,
        &MemoryTree::new(),
        &location.name,
        location.global,
    ))?;
    if let Some(format) = settings::format(storage).filter(|format| *format >= i64::from(FORMAT)) {
        return Err(Box::new(Message::CurrentFormat {
            format: u32::try_from(format).unwrap_or(u32::MAX),
        }));
    }
    let journals =
        migrate::unfinished(storage).map_err(|error| unreadable(&location.root, error))?;
    if journals.is_empty() {
        return Ok(());
    }
    Err(Box::new(Message::UnfinishedMigration {
        directory: location.name.clone(),
        journals: journals
            .iter()
            .map(|journal| format!("{}/{journal}", location.name))
            .collect(),
    }))
}

/// The parts 0.10 installed into the repository of the notebook at
/// `location`, rewritten as `anb setup` writes them, planned and written
/// nowhere. The global notebook stands in no repository, so it has none.
fn installed_parts(location: &NotebookDir, global: bool) -> Result<setup::Setup, Refusal> {
    if global {
        return Ok(setup::Setup::new(&location.root));
    }
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let site = setup::Site {
        repository: location.root.clone(),
        notebook: location.directory.clone(),
        name: location.name.clone(),
        claude_config_dir: home.as_deref().map(setup::ConfigDir::recorded),
        home,
    };
    setup::migration(&site)
}

fn run_setup(start: &Origin, args: &SetupArgs, json: bool) -> Result<ExitCode, Refusal> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let options = options(args);
    if args.global {
        let Some(home) = home else {
            return Err(Box::new(Message::NoNotebook {
                directory: "~".to_owned(),
            }));
        };
        let claude_config_dir = match &args.claude_config_dir {
            Some(given) => setup::ConfigDir::named(given, &home, &start.directory),
            None => setup::ConfigDir::recorded(&home),
        };
        let site = setup::Site {
            notebook: home.join(NOTEBOOK_DIR),
            name: NOTEBOOK_DIR.to_owned(),
            repository: home.clone(),
            home: Some(home),
            claude_config_dir: Some(claude_config_dir),
        };
        let setup = if args.instead.remove {
            setup::global_removal(&site)
        } else {
            setup::global(&site, options.rules)?
        };
        return print_replies(&[setup.write()?], json);
    }
    let repository = project_anchor(&start.directory).to_path_buf();
    let notebook = start.project_notebook();
    let site = setup::Site {
        name: relative_name(&repository, &notebook),
        notebook,
        repository,
        claude_config_dir: home.as_deref().map(setup::ConfigDir::recorded),
        home,
    };
    gate_setup(&site)?;
    if args.instead.remove {
        let reply = setup::removal(&site, options.agents.as_deref())?.write()?;
        return print_replies(&[reply], json);
    }
    let found = setup::found(&site);
    let plan = if args.names_nothing() && !json && on_a_terminal() {
        match wizard::ask(&found, &site, &mut Cliclack::new(styled(&io::stderr())))? {
            Some(plan) => plan,
            None => return Ok(ExitCode::from(2)),
        }
    } else {
        setup::plan(&found, options)
    };
    let changes = setup::changes(&site, &plan)?;
    if !args.instead.check {
        let reply = changes.write()?;
        return print_replies(&[reply], json);
    }
    print_replies(&[changes.reply(true)], json)?;
    let differing = changes.differing();
    let mut stdout = io::stdout().lock();
    for message in &differing {
        let written = if json {
            writeln!(
                stdout,
                "{}",
                serde_json::to_value(message).unwrap_or_default()
            )
        } else {
            report::diagnostic(message, styled(&io::stdout()), &mut stdout)
        };
        finish(written)?;
    }
    finish(stdout.flush())?;
    Ok(if differing.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Refuses a setup where git fails, and a setup of a notebook that
/// requires a newer anb, its `--check` as well: the check lists what setup
/// would write, and setup writes nothing there.
fn gate_setup(site: &setup::Site) -> Result<(), Refusal> {
    if let Probe::Failed { detail } = git::probe(&site.repository) {
        return Err(Box::new(Message::GitFailed {
            directory: site.repository.display().to_string(),
            detail,
        }));
    }
    if !site.notebook.is_dir() {
        return Ok(());
    }
    let tree = WorkingTree::open(site.repository.clone());
    let config = settings::load(
        &FsStorage::new(site.notebook.clone()),
        &tree,
        &site.name,
        false,
    );
    ensure_writable(&config)
}

/// Whether a person sits at this run: the wizard reads standard input and
/// draws on standard error, and the replies go to standard output.
fn on_a_terminal() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal()
}

/// What the command line `anb setup <args>` asks for.
///
/// # Errors
/// The command line does not parse.
pub fn setup_options(args: &[String]) -> Result<setup::Options, clap::Error> {
    let words = ["anb", "setup"]
        .into_iter()
        .map(str::to_owned)
        .chain(args.iter().cloned());
    let Command::Setup(args) = Cli::try_parse_from(words)?.command else {
        unreachable!("the command line names setup");
    };
    Ok(options(&args))
}

fn options(args: &SetupArgs) -> setup::Options {
    setup::Options {
        agents: (!args.agents.is_empty()).then(|| {
            args.agents
                .iter()
                .filter_map(|agent| match agent {
                    SetupAgent::ClaudeCode => Some(setup::Agent::ClaudeCode),
                    SetupAgent::Codex => Some(setup::Agent::Codex),
                    SetupAgent::Pi => Some(setup::Agent::Pi),
                    SetupAgent::AgentsMd => Some(setup::Agent::AgentsMd),
                    SetupAgent::None => None,
                })
                .collect()
        }),
        level: args.level.map(|level| match level {
            SetupLevel::Full => setup::Level::Full,
            SetupLevel::Session => setup::Level::Session,
        }),
        rules: args.rules.map(|rules| match rules {
            SetupRules::List => RulesDelivery::List,
            SetupRules::Native => RulesDelivery::Native,
            SetupRules::Off => RulesDelivery::Off,
        }),
        forges: (!args.forges.is_empty()).then(|| {
            args.forges
                .iter()
                .filter_map(|forge| match forge {
                    SetupForge::Github => Some(setup::Forge::Github),
                    SetupForge::Gitlab => Some(setup::Forge::Gitlab),
                    SetupForge::None => None,
                })
                .collect()
        }),
        git_hook: args.git_hook,
        extends: args.extends.clone(),
    }
}

/// Removes the directories `planned` leaves with no file in `notebook` and
/// in `store`, the store of personal records, and the directories of
/// 0.10's sessions and journals.
fn remove_directories(notebook: &Path, store: Option<&Path>, planned: &migrate::Plan) {
    // `remove_dir` removes only an empty directory, so a directory that
    // gained a file after the plan was read keeps it.
    let directories = planned
        .directories
        .iter()
        .map(|directory| notebook.join(directory))
        .chain(store.iter().flat_map(|store| {
            planned
                .personal_directories
                .iter()
                .map(|directory| store.join(directory))
        }))
        .chain(
            migrate::FORMAT_1_DIRECTORIES
                .iter()
                .map(|directory| notebook.join(directory)),
        );
    for directory in directories {
        let _ = std::fs::remove_dir(directory);
    }
}

/// Refuses a migration that could not be undone: a copy of the global
/// notebook would be written over an earlier one, or git does not hold
/// every file of the project's notebook and every file of `rewritten`, the
/// paths from the repository root that the migration writes beside it.
fn undoable(
    location: &NotebookDir,
    copy: Option<&(PathBuf, String)>,
    rewritten: &[PathBuf],
) -> Result<(), Refusal> {
    if let Some((path, name)) = copy {
        if path.exists() {
            return Err(Box::new(Message::CopyExists { copy: name.clone() }));
        }
        return Ok(());
    }
    let mut paths = vec![location.directory.clone()];
    paths.extend_from_slice(rewritten);
    match git::uncommitted(&location.root, &paths) {
        Uncommitted::NoRepository => Err(Box::new(Message::NoRepository {
            directory: location.name.clone(),
        })),
        Uncommitted::Failed { detail } => Err(Box::new(Message::GitFailedForMigration {
            directory: location.name.clone(),
            detail,
        })),
        Uncommitted::Files(files) if !files.is_empty() => {
            Err(Box::new(Message::UncommittedChanges {
                directory: location.name.clone(),
                files,
            }))
        }
        Uncommitted::Files(_) => Ok(()),
    }
}

/// Copies the directory `from` to `to` through a sibling with a `.tmp`
/// suffix, renamed into place when whole: a copy that stopped half way is
/// never at `to`, and the next run starts it again.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    let mut partial = to.as_os_str().to_owned();
    partial.push(".tmp");
    let partial = PathBuf::from(partial);
    if partial.exists() {
        std::fs::remove_dir_all(&partial)?;
    }
    copy_directory(from, &partial)?;
    std::fs::rename(&partial, to)
}

fn copy_directory(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_directory(&entry.path(), &target)?;
        } else if kind.is_symlink() {
            copy_link(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(std::fs::read_link(from)?, to)
}

#[cfg(not(unix))]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::copy(from, to).map(|_| ())
}

/// `anb move`. The global notebook is read when the move goes there, or
/// when a name is not in the project's notebook.
fn run_move(start: &Origin, args: &MoveArgs, json: bool) -> Result<ExitCode, Refusal> {
    let destination = if args.shared {
        Destination::Shared
    } else if args.local {
        Destination::Local
    } else {
        Destination::Global
    };
    let location = find_notebook(start, false)?;
    let tree = tree_to_write(&location)?;
    let (mut storage, config) = open_to_write(&location, &tree)?;
    let _lock = lock(&location)?;
    let notebook = read_notebook(&storage, &location)?;
    let mut project = Opened {
        storage: &mut storage,
        notebook: &notebook,
        config: &config,
    };
    let outside_project = |text: &String| {
        Name::parse(text)
            .ok()
            .and_then(|name| notebook.find(&name))
            .is_none()
    };
    if destination != Destination::Global && !args.names.iter().any(outside_project) {
        let replies = write::r#move(
            &mut project,
            None::<&mut Opened<'_, FsStorage>>,
            &args.names,
            destination,
        )?;
        return print_replies(&replies, json);
    }
    let global = find_notebook(start, true)?;
    let empty = MemoryTree::new();
    let (mut global_storage, global_config) = open_to_write(&global, &empty)?;
    let _global_lock = if same_directory(&global.directory, &location.directory) {
        None
    } else {
        Some(lock(&global)?)
    };
    let global_notebook = read_notebook(&global_storage, &global)?;
    let mut global = Opened {
        storage: &mut global_storage,
        notebook: &global_notebook,
        config: &global_config,
    };
    let replies = write::r#move(&mut project, Some(&mut global), &args.names, destination)?;
    print_replies(&replies, json)
}

/// Whether two paths name the same directory: the global notebook is the
/// project's own when a command runs in the home directory, and its lock
/// is already held.
fn same_directory(one: &Path, other: &Path) -> bool {
    match (one.canonicalize(), other.canonicalize()) {
        (Ok(one), Ok(other)) => one == other,
        _ => false,
    }
}

/// `anb context`: the session-start text; with paths, the first-touch text
/// of each; with `--prompt`, what the message brings. Every text is
/// printed whole, whatever the `delivery` settings are.
fn run_context(start: &Origin, args: &ContextArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    if location.global {
        return context_of(start, &location, &MemoryTree::new(), None, args, json);
    }
    let tree = tree_to_read(&location);
    let warning = git_failed_reading(&location, &tree);
    context_of(start, &location, &tree, warning, args, json)
}

fn context_of(
    start: &Origin,
    location: &NotebookDir,
    tree: &impl Tree,
    git_failed: Option<Message>,
    args: &ContextArgs,
    json: bool,
) -> Result<ExitCode, Refusal> {
    let (storage, config) = open(location, tree)?;
    warn_reader(&config, json);
    warn(git_failed, &config, json);
    let notebook = read_notebook(&storage, location)?;
    let none = BTreeSet::new();
    let mut stdout = io::stdout().lock();
    let written = if let Some(message) = &args.prompt {
        let records = context::prompt(&notebook, message, &none, &config);
        report::context(&catalog::prompt(&records), &records, json, &mut stdout)
    } else if args.paths.is_empty() {
        let global = global_notebook(start, location)?;
        let current = current_task(location, &notebook);
        let person = author().ok().map(|(person, _)| person);
        let session = context::session(
            &notebook,
            global.notebook(),
            tree,
            &current,
            person.as_deref(),
            &config,
        )
        .map_err(tree_unreadable)?;
        let session = global.named_in(session);
        let text = catalog::session_start(&session, &location.name, requirement(&config).as_ref());
        report::context(&text, &session, json, &mut stdout)
    } else {
        let mut touches = Vec::new();
        for path in &args.paths {
            let path = repository_path(&location.root, &start.directory, path)?;
            touches.push(context::touch(&notebook, tree, &path, &none).map_err(tree_unreadable)?);
        }
        let mut text: Vec<String> = Vec::new();
        for lines in touches.iter().map(catalog::first_touch) {
            if lines.is_empty() {
                continue;
            }
            if !text.is_empty() {
                text.push(String::new());
            }
            text.extend(lines);
        }
        report::context(&text, &touches, json, &mut stdout)
    };
    finish(written.and_then(|()| stdout.flush()))
}

/// `anb hook`: the text the event on standard input brings, in the reply
/// its harness reads. It prints nothing when there is nothing to deliver
/// and exits 0 once its arguments parse, so a hook never stops the session
/// it runs in. In a notebook of format 1 it tells the session so at its
/// start, and nothing else.
///
/// The notebook's `delivery.deadline-ms` bounds the work from the start of
/// the hook to its reply. Until that setting is read, the bound is its
/// default: the wait for the event and the opening of the notebook take no
/// longer whatever the setting says.
fn run_hook(start: &Origin, args: &HookArgs) -> ExitCode {
    let begun = Instant::now();
    let opening = milliseconds(DEFAULT_DEADLINE_MS);
    git::end_by(begun + opening);
    let agent = args.agent;
    let harness = agent.harness();
    let Some(input) = hook_input(opening) else {
        return ExitCode::SUCCESS;
    };
    let Some(event) = harness.event(&input) else {
        return ExitCode::SUCCESS;
    };
    if let (Moment::SessionStart { .. }, Some(session)) = (&event.moment, &event.session) {
        harness.export_session(session);
    }
    let directory = event
        .directory
        .clone()
        .unwrap_or_else(|| start.directory.clone());
    if named_files(&event.moment, &directory).is_some_and(|files| files.is_empty()) {
        return ExitCode::SUCCESS;
    }
    let origin = Origin {
        directory,
        notebook: start.notebook.clone(),
    };
    let opened = within(opening.saturating_sub(begun.elapsed()), move || {
        HookNotebook::open(origin)
    });
    // A git call the opening's end killed reads as git failing, so a
    // notebook opened after that end brings nothing.
    let notebook = match opened {
        Some(Ok(notebook)) if begun.elapsed() < opening => notebook,
        Some(Err(Unopened::OlderFormat { directory })) => {
            git::wait_for_calls();
            print_older_format(harness.as_ref(), &event.moment, &directory);
            return ExitCode::SUCCESS;
        }
        _ => {
            git::wait_for_calls();
            return ExitCode::SUCCESS;
        }
    };
    let end = begun + milliseconds(notebook.config.delivery.deadline_ms);
    git::end_by(end);
    let moment = event.moment.clone();
    let left = end.saturating_duration_since(Instant::now());
    let printed = reply_within(harness.as_ref(), &moment, left, move || {
        brought(&notebook, agent.harness().as_ref(), &event)
    });
    // A git call still running at the end is killed and answers nothing, and
    // the work goes on without that answer: a reply that comes at the end
    // may then leave out records the notebook holds, so it is not printed.
    let printed = if Instant::now() < end {
        printed
    } else {
        String::new()
    };
    git::wait_for_calls();
    let _ = write!(io::stdout(), "{printed}");
    ExitCode::SUCCESS
}

/// `anb hook` without `--agent`, or `anb status --hook`: the hook
/// command an earlier release's setup wrote, which this release does not
/// have. Those releases wrote it on session start alone, and their notebook
/// is format 1, which `anb migrate` rewrites with these entries. So in a
/// notebook of format 1 it says so at session start, in the reply Claude
/// Code and Codex both read, and nothing else. Anywhere else it fails
/// without blocking the session and names the command that rewrites anb's
/// entries.
fn run_earlier_hook(start: &Origin) -> ExitCode {
    let begun = Instant::now();
    let opening = milliseconds(DEFAULT_DEADLINE_MS);
    git::end_by(begun + opening);
    let harness = ClaudeCode;
    let event = hook_input(opening).and_then(|input| harness.event(&input));
    let older_format = event.as_ref().and_then(|event| {
        let origin = Origin {
            directory: event
                .directory
                .clone()
                .unwrap_or_else(|| start.directory.clone()),
            notebook: start.notebook.clone(),
        };
        match within(opening.saturating_sub(begun.elapsed()), move || {
            HookNotebook::open(origin)
        }) {
            Some(Err(Unopened::OlderFormat { directory })) => Some(directory),
            _ => None,
        }
    });
    git::wait_for_calls();
    if let (Some(event), Some(directory)) = (event, older_format) {
        print_older_format(&harness, &event.moment, &directory);
        return ExitCode::SUCCESS;
    }
    eprintln!("{}", catalog::EARLIER_HOOK_COMMAND);
    ExitCode::FAILURE
}

/// The bytes the harness wrote to standard input, read within `deadline`.
///
/// The input has no size limit. The events of Claude Code and Codex that
/// anb reads were recorded at 279 to 860 bytes, prompts and patches
/// included, but a prompt, a patch or the content of a file the agent
/// writes has no bound of its own, and a limit would drop the first touch
/// of a large file. The deadline bounds the wait instead.
fn hook_input(deadline: Duration) -> Option<Vec<u8>> {
    let read = within(deadline, || {
        let mut input = Vec::new();
        io::stdin().read_to_end(&mut input).map(|_| input)
    });
    read?.ok()
}

/// Prints, at session start, the text and the notice of a notebook of
/// format 1 at `directory`, in the reply of `harness`; at any other
/// moment nothing.
fn print_older_format(harness: &dyn Hooks, moment: &Moment, directory: &str) {
    if !matches!(moment, Moment::SessionStart { .. }) {
        return;
    }
    let text = catalog::older_format_session(directory, &update::version()).join("\n");
    let _ = write!(
        io::stdout(),
        "{}",
        harness.reply(moment, &text, Some(catalog::OLDER_FORMAT_NOTICE))
    );
}

fn milliseconds(count: u32) -> Duration {
    Duration::from_millis(u64::from(count))
}

/// What `anb hook` prints at `moment`: the reply of `harness` around what
/// `work` brings within `deadline`; nothing when its text is empty or not
/// ready by then.
fn reply_within(
    harness: &dyn Hooks,
    moment: &Moment,
    deadline: Duration,
    work: impl FnOnce() -> Brought + Send + 'static,
) -> String {
    match within(deadline, work) {
        Some(brought) if !brought.text.is_empty() => {
            harness.reply(moment, &brought.text, brought.notice.as_deref())
        }
        _ => String::new(),
    }
}

/// What an event brings: the text for the session, and at session start
/// the line for the person while this anb does not meet the notebook's
/// `min-version`.
#[derive(Default)]
struct Brought {
    text: String,
    notice: Option<String>,
}

impl From<String> for Brought {
    fn from(text: String) -> Self {
        Brought { text, notice: None }
    }
}

/// What `work` returns within `deadline`; `None` when it has not finished
/// by then. Unfinished work runs on in its own thread until the process
/// exits, so a caller that gives up must end the process soon after.
fn within<T: Send + 'static>(
    deadline: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver.recv_timeout(deadline).ok()
}

/// The project notebook an event of a hook falls in, with its settings.
struct HookNotebook {
    origin: Origin,
    location: NotebookDir,
    tree: WorkingTree,
    storage: FsStorage,
    config: Config,
}

/// Why a hook reads no notebook.
enum Unopened {
    /// The project has none, or it cannot be opened.
    None,
    /// The notebook at `directory`, from the repository root, is format 1.
    OlderFormat { directory: String },
}

impl HookNotebook {
    /// The notebook of the project `origin` runs in.
    fn open(origin: Origin) -> Result<Self, Unopened> {
        let location = find_notebook(&origin, false).map_err(|_| Unopened::None)?;
        let tree = tree_to_read(&location);
        let (storage, config) = open(&location, &tree).map_err(|refusal| match *refusal {
            Message::OlderFormat => Unopened::OlderFormat {
                directory: location.name.clone(),
            },
            _ => Unopened::None,
        })?;
        Ok(HookNotebook {
            origin,
            location,
            tree,
            storage,
            config,
        })
    }
}

/// What `event` brings to the session, empty when it brings nothing.
fn brought(notebook: &HookNotebook, harness: &dyn Hooks, event: &Event) -> Brought {
    let HookNotebook {
        origin,
        location,
        tree,
        storage,
        config,
    } = notebook;
    let session = event.session.as_deref();
    if let Moment::SessionStart { fresh } = event.moment {
        if let (true, Some(session)) = (fresh, session) {
            let _ = state::forget_delivered(&location.directory, session);
        }
        state::remove_old_sessions(&location.directory, config.session.forget_after_days);
    }
    let delivery = &config.delivery;
    let switched_on = match event.moment {
        Moment::SessionStart { .. } => delivery.session_start,
        Moment::Touch { .. } | Moment::Command { .. } | Moment::Search { .. } => {
            delivery.first_touch
        }
        Moment::Prompt { .. } => delivery.prompt,
    };
    if !switched_on {
        return Brought::default();
    }
    let Ok(notebook) = read_notebook(storage, location) else {
        return catalog::UNREADABLE_NOTEBOOK.to_owned().into();
    };
    let requirement = requirement(config);
    let hook = Hook {
        origin,
        location,
        harness,
        config,
        notebook: &notebook,
        tree,
        session,
        config_dir: event.config_dir.as_deref(),
        requirement: requirement.as_ref(),
    };
    let lines = match &event.moment {
        Moment::SessionStart { .. } => hook.session_start(),
        Moment::Touch { paths } => hook.first_touch(paths),
        Moment::Command { .. } | Moment::Search { .. } => {
            hook.first_touch(&named_files(&event.moment, &origin.directory).unwrap_or_default())
        }
        Moment::Prompt { prompt } => Ok(hook.prompt(prompt)),
    };
    match lines {
        Ok(lines) => Brought {
            text: lines.join("\n"),
            notice: match &event.moment {
                Moment::SessionStart { .. } => session_notice(requirement.as_ref(), tree.probe()),
                Moment::Touch { .. }
                | Moment::Command { .. }
                | Moment::Search { .. }
                | Moment::Prompt { .. } => None,
            },
        },
        Err(ReadFailed) => catalog::UNREADABLE_NOTEBOOK.to_owned().into(),
    }
}

/// The files a command or a search at `moment` names: each existing
/// regular file of the project around `directory`, a relative path read
/// from `directory`, once and in the order named. `None` at a moment
/// that names no files this way.
fn named_files(moment: &Moment, directory: &Path) -> Option<Vec<PathBuf>> {
    let named: Vec<PathBuf> = match moment {
        Moment::Command { command, shell } => harness::command_paths(command, *shell)
            .into_iter()
            .map(PathBuf::from)
            .collect(),
        Moment::Search { path } => vec![path.clone()],
        Moment::SessionStart { .. } | Moment::Touch { .. } | Moment::Prompt { .. } => return None,
    };
    let directory = harness::normalize(directory);
    let root = project_anchor(&directory);
    let mut files: Vec<PathBuf> = Vec::new();
    for path in named {
        let path = harness::normalize(&directory.join(path));
        if path.starts_with(root) && path.is_file() && !files.contains(&path) {
            files.push(path);
        }
    }
    Some(files)
}

/// The line for the person at a session start: the one of the required
/// version, then the one of git's failure, each on a line of its own.
fn session_notice(requirement: Option<&Requirement>, probe: &Probe) -> Option<String> {
    let git_failed = match probe {
        Probe::Failed { detail } => Some(catalog::git_failed_notice(detail.as_deref())),
        Probe::Repository | Probe::NoRepository => None,
    };
    let lines: Vec<String> = requirement
        .map(catalog::notice)
        .into_iter()
        .chain(git_failed)
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// A notebook, or a file the check reads, that a hook could not read.
struct ReadFailed;

/// A hook run on one event of `session`, in the project at `location`.
struct Hook<'a> {
    origin: &'a Origin,
    location: &'a NotebookDir,
    harness: &'a dyn Hooks,
    config: &'a Config,
    notebook: &'a Notebook,
    tree: &'a WorkingTree,
    session: Option<&'a str>,
    /// The configuration directory the harness runs the session from.
    config_dir: Option<&'a Path>,
    /// The notebook's `min-version`, when this anb does not meet it.
    requirement: Option<&'a Requirement>,
}

impl Hook<'_> {
    /// The session-start text, with the rules this hook lists.
    fn session_start(&self) -> Result<Vec<String>, ReadFailed> {
        let global = global_notebook(self.origin, self.location).map_err(|_| ReadFailed)?;
        let current = current_task_of(self.location, self.notebook, self.session);
        let person = author().ok().map(|(person, _)| person);
        let facts = context::session(
            self.notebook,
            global.notebook(),
            self.tree,
            &current,
            person.as_deref(),
            self.config,
        )
        .map_err(|_| ReadFailed)?;
        let facts = global.named_in(facts);
        let listed = self.listed_rules();
        let missing = self.missing_links(listed.native, global.notebook());
        let git_failed = match self.tree.probe() {
            Probe::Failed { detail } => catalog::git_failed_lines(detail.as_deref()),
            Probe::Repository | Probe::NoRepository => Vec::new(),
        };
        let kept = |listed: bool, titles: Vec<String>| if listed { titles } else { Vec::new() };
        let facts = Session {
            rules: kept(listed.shared, facts.rules),
            local: kept(listed.local, facts.local),
            global: kept(listed.global, facts.global),
            ..facts
        };
        Ok(catalog::hook_session_start(
            &facts,
            &self.location.name,
            &missing,
            self.requirement,
            &git_failed,
            self.harness.cap(),
        ))
    }

    /// The first-touch text of the files at `paths`: for each, the
    /// records bound to it that this session has not received, the rules
    /// this hook lists among them. A record bound to several of the files
    /// stands under the first, and the texts share the harness's cap.
    fn first_touch(&self, paths: &[PathBuf]) -> Result<Vec<String>, ReadFailed> {
        let listed = self.listed_rules();
        let mut delivered = self.delivered();
        let mut lines: Vec<String> = Vec::new();
        for path in paths {
            let Ok(path) = repository_path(&self.location.root, &self.origin.directory, path)
            else {
                continue;
            };
            let mut touch = context::touch(self.notebook, self.tree, &path, &delivered)
                .map_err(|_| ReadFailed)?;
            touch.records.retain(|record| {
                record.record_type != Type::Rule
                    || match self.notebook.find(&record.name).map(|file| file.place) {
                        Some(Place::Shared) => listed.shared,
                        Some(Place::Local) => listed.local,
                        _ => false,
                    }
            });
            let taken = if lines.is_empty() {
                0
            } else {
                catalog::printed_length(&lines) + "\n\n".len()
            };
            let room = self.harness.cap().saturating_sub(taken);
            let fitted = catalog::hook_first_touch(&touch, listed.shared || listed.local, room);
            let shown: Vec<Name> = touch.records[..fitted.shown]
                .iter()
                .map(|record| record.name.clone())
                .collect();
            self.remember(shown.iter());
            delivered.extend(shown);
            if fitted.lines.is_empty() || catalog::printed_length(&fitted.lines) > room {
                continue;
            }
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.extend(fitted.lines);
        }
        Ok(lines)
    }

    /// What `prompt` brings: the records it names that this session has
    /// not received, without rules when the settings switch them off.
    fn prompt(&self, prompt: &str) -> Vec<String> {
        let mut records = context::prompt(self.notebook, prompt, &self.delivered(), self.config);
        if self.config.delivery.rules == RulesDelivery::Off {
            records.retain(|record| {
                self.notebook
                    .find(&record.name)
                    .is_some_and(|file| file.record_type != Type::Rule)
            });
        }
        let fitted = catalog::hook_prompt(&records, self.harness.cap());
        self.remember(records[..fitted.shown].iter().map(|record| &record.name));
        fitted.lines
    }

    /// The records this session has received.
    fn delivered(&self) -> BTreeSet<Name> {
        self.session
            .map(|session| state::delivered(&self.location.directory, session))
            .unwrap_or_default()
    }

    /// Adds `names` to the records this session has received. A session
    /// whose file cannot be written receives them again at the next event.
    fn remember<'n>(&self, names: impl Iterator<Item = &'n Name>) {
        if let Some(session) = self.session {
            let names: Vec<Name> = names.cloned().collect();
            let _ = state::remember_delivered(&self.location.directory, session, &names);
        }
    }

    /// The kinds of rules this hook lists itself: none when the settings
    /// switch rules off, else each kind no link hands to the harness. The
    /// link to the global notebook's rules is looked for in the
    /// configuration directory of the session, wherever setup put it.
    fn listed_rules(&self) -> Listed {
        let home = home_directory();
        let links = self.harness.rule_links(&Directories {
            repository: &self.location.root,
            notebook: &self.location.directory,
            home: home.as_deref(),
            config_dir: self.config_dir,
        });
        let rules = self.config.delivery.rules;
        let off = rules == RulesDelivery::Off;
        let linked = links.unwrap_or(RuleLinks {
            shared: false,
            local: false,
            global: None,
        });
        Listed {
            shared: !off && !linked.shared,
            local: !off && !linked.local,
            global: !off && linked.global != Some(true),
            native: links.filter(|_| rules == RulesDelivery::Native),
        }
    }

    /// The links of `native` that are not there although a rule stands
    /// behind them, in this notebook or in `global`. A directory without
    /// rules gives the harness nothing to load, linked or not.
    fn missing_links(
        &self,
        native: Option<RuleLinks>,
        global: Option<&Notebook>,
    ) -> catalog::MissingLinks {
        let Some(links) = native else {
            return catalog::MissingLinks::default();
        };
        let holds_rule = |notebook: &Notebook, place: Place| {
            notebook
                .records()
                .iter()
                .any(|file| file.place == place && file.record_type == Type::Rule)
        };
        let global_missing = links.global == Some(false)
            && global.is_some_and(|global| holds_rule(global, Place::Shared));
        let missing = [
            !links.shared && holds_rule(self.notebook, Place::Shared),
            !links.local && holds_rule(self.notebook, Place::Local),
            global_missing,
        ];
        catalog::MissingLinks {
            count: missing.into_iter().filter(|missing| *missing).count(),
            global: self
                .config_dir
                .zip(home_directory().as_deref())
                .filter(|_| global_missing)
                .map(|(config_dir, home)| missing_global_link(config_dir, home)),
        }
    }
}

/// The home directory the environment names.
fn home_directory() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
}

/// Where the missing link to the global notebook's rules goes for a
/// session run from `config_dir`, and where setup writes it when that is
/// another directory.
fn missing_global_link(config_dir: &Path, home: &Path) -> catalog::MissingGlobalLink {
    let recorded = setup::ConfigDir::recorded(home);
    let from_home = |path: &Path| match path.strip_prefix(home) {
        Ok(inside) => format!("~/{}", harness::shown(inside)),
        Err(_) => harness::shown(path),
    };
    catalog::MissingGlobalLink {
        config_dir: from_home(config_dir),
        setup_config_dir: (recorded.path != config_dir).then(|| from_home(&recorded.path)),
    }
}

/// The kinds of rules a hook lists.
struct Listed {
    shared: bool,
    local: bool,
    global: bool,
    /// The links as the harness has them, where the settings leave the
    /// rules to it.
    native: Option<RuleLinks>,
}

/// The global notebook beside a project's.
enum GlobalNotebook {
    /// There is none, or it is the project's own.
    None,
    Read(Notebook),
    /// It is still format 1, so none of its records is read; the place
    /// is how a text names it.
    OlderFormat(String),
}

impl GlobalNotebook {
    fn notebook(&self) -> Option<&Notebook> {
        match self {
            GlobalNotebook::Read(notebook) => Some(notebook),
            GlobalNotebook::None | GlobalNotebook::OlderFormat(_) => None,
        }
    }

    /// The facts of a session beside this global notebook.
    fn named_in(&self, session: Session) -> Session {
        match self {
            GlobalNotebook::OlderFormat(place) => Session {
                older_format: vec![place.clone()],
                ..session
            },
            GlobalNotebook::None | GlobalNotebook::Read(_) => session,
        }
    }
}

fn global_notebook(start: &Origin, project: &NotebookDir) -> Result<GlobalNotebook, Refusal> {
    let Ok(global) = find_notebook(start, true) else {
        return Ok(GlobalNotebook::None);
    };
    if same_directory(&global.directory, &project.directory) {
        return Ok(GlobalNotebook::None);
    }
    let storage = FsStorage::new(global.directory.clone());
    if settings::format(&storage).is_none_or(|format| format < i64::from(FORMAT)) {
        return Ok(GlobalNotebook::OlderFormat(global.name));
    }
    read_notebook(&storage, &global).map(GlobalNotebook::Read)
}

/// `path`, given from the working directory `directory` or absolute, as a
/// path from the repository root `root` with `/` between its parts.
fn repository_path(root: &Path, directory: &Path, path: &Path) -> Result<String, Refusal> {
    let mut parts: Vec<&std::ffi::OsStr> = Vec::new();
    let joined = directory.join(path);
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    let root: Vec<&std::ffi::OsStr> = root
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    match parts.strip_prefix(&root[..]) {
        Some(inside) if !inside.is_empty() => Ok(inside
            .iter()
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")),
        _ => Err(Box::new(Message::Outside {
            path: path.display().to_string(),
            notebook: None,
        })),
    }
}

/// `anb skill`.
fn run_skill(args: &SkillArgs, json: bool) -> Result<ExitCode, Refusal> {
    let skill = Skill::render();
    let Some(directory) = &args.directory else {
        let mut stdout = io::stdout().lock();
        return finish(write!(stdout, "{}", skill.text()).and_then(|()| stdout.flush()));
    };
    let named = directory.display().to_string();
    if args.check {
        return check_skill(&skill, directory, &named, json);
    }
    skill.write(directory).map_err(|(path, error)| {
        Box::new(Message::Unwritable {
            path,
            detail: error.to_string(),
        })
    })?;
    print_replies(&[Reply::Wrote { directory: named }], json)
}

/// `anb skill <directory> --check`: a diagnostic for each file that
/// differs, and exit code 1 when one does.
fn check_skill(
    skill: &Skill,
    directory: &Path,
    named: &str,
    json: bool,
) -> Result<ExitCode, Refusal> {
    let differing = skill.differences(directory).map_err(|(path, error)| {
        Box::new(Message::Unreadable {
            path,
            detail: error.to_string(),
        })
    })?;
    let mut stdout = io::stdout().lock();
    let styled = styled(&io::stdout());
    for file in &differing {
        let message = Message::SkillDiffers {
            file: format!("{named}/{file}"),
            directory: named.to_owned(),
        };
        let written = if json {
            writeln!(
                stdout,
                "{}",
                serde_json::to_value(&message).unwrap_or_default()
            )
        } else {
            report::diagnostic(&message, styled, &mut stdout)
        };
        finish(written)?;
    }
    finish(stdout.flush())?;
    Ok(if differing.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// What the path of `anb list --path` names in the project. The global
/// notebook stands in no repository, so there every path is a file's.
fn list_scope(
    location: &NotebookDir,
    path: &str,
    config: &Config,
    json: bool,
) -> Result<Scope, Refusal> {
    if location.global {
        return Ok(Scope::file(path));
    }
    let tree = tree_to_read(location);
    warn(git_failed_reading(location, &tree), config, json);
    Scope::of(&tree, path).map_err(tree_unreadable)
}

fn run_list(start: &Origin, args: &ListArgs, json: bool) -> Result<ExitCode, Refusal> {
    let location = find_notebook(start, args.global)?;
    let tree = MemoryTree::new();
    let (storage, config) = open(&location, &tree)?;
    warn_reader(&config, json);
    let notebook = read_notebook(&storage, &location)?;
    let mut words = args.words.iter().peekable();
    let record_type = words
        .next_if(|word| plural(word).is_some())
        .and_then(|word| plural(word));
    let mut places = if args.local {
        vec![Place::Local]
    } else {
        vec![Place::Shared, Place::Local]
    };
    if args.archive {
        places.push(Place::LocalArchive);
        if !args.local {
            places.push(Place::Archive);
        }
    }
    let query = Query {
        places,
        record_type,
        text: words
            .flat_map(|word| word.split_whitespace())
            .map(str::to_owned)
            .collect(),
        tag: args.tag.clone(),
        author: args.author.clone(),
        assignee: args.assignee.clone(),
        path: args
            .path
            .as_deref()
            .map(|path| list_scope(&location, path, &config, json))
            .transpose()?,
        task: args
            .task
            .as_ref()
            .map(|task| {
                write::existing(&notebook, task, &config).map(|file| file.record.name().clone())
            })
            .transpose()?,
        fields: args
            .fields
            .iter()
            .map(|field| match field.split_once('=') {
                Some((name, value)) => (name.to_owned(), Some(value.to_owned())),
                None => (field.clone(), None),
            })
            .collect(),
    };
    let selected = notebook.select(&query);
    let mut stdout = io::stdout().lock();
    let written = report::list(&selected, args.limit, record_type, json, &mut stdout);
    finish(written.and_then(|()| stdout.flush()))
}

/// The type a plural word of `anb list` names.
fn plural(word: &str) -> Option<Type> {
    Type::ALL
        .into_iter()
        .find(|record_type| word.strip_suffix('s') == Some(record_type.word()))
}

/// Exit code 0 when the reply was written; a closed pipe is no failure.
fn finish(written: io::Result<()>) -> Result<ExitCode, Refusal> {
    match written {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(Box::new(Message::Unwritable {
            path: catalog::STANDARD_OUTPUT.to_owned(),
            detail: error.to_string(),
        })),
        _ => Ok(ExitCode::SUCCESS),
    }
}

/// `anb check`: exits 1 when an error is left, 0 otherwise.
fn run_check(start: &Origin, args: &CheckArgs) -> Result<ExitCode, Box<Message>> {
    let location = find_notebook(start, args.global)?;
    if location.global {
        return checked(&location, &MemoryTree::new(), &NoHistory, false, args);
    }
    let tree = tree_to_write(&location)?;
    match GitHistory::open(&location.root) {
        Some(history) => checked(&location, &tree, &history, true, args),
        None => checked(&location, &tree, &NoHistory, false, args),
    }
}

fn checked(
    location: &NotebookDir,
    tree: &impl Tree,
    history: &impl History,
    asked: bool,
    args: &CheckArgs,
) -> Result<ExitCode, Box<Message>> {
    let (mut storage, config) = if args.fix {
        open_to_write(location, tree)?
    } else {
        open(location, tree)?
    };
    let _lock = if args.fix {
        Some(lock(location)?)
    } else {
        None
    };
    let unreadable = |error| unreadable(&location.root, error);
    let mut notebook = read_notebook(&storage, location)?;
    let mut changes = Vec::new();
    if args.fix {
        changes =
            check::fix(&mut storage, &notebook, tree, history).map_err(|error| match error {
                check::FixError::Tree(error) => tree_unreadable(error),
                check::FixError::Storage(error) => unreadable(error),
            })?;
        notebook = read_notebook(&storage, location)?;
    }
    let diagnosis = check::diagnose(&notebook, tree, history, &config).map_err(tree_unreadable)?;
    let diagnostics = check::required_version(&config, &update::version())
        .map(|mut message| {
            name_install_command(&mut message);
            message
        })
        .into_iter()
        .chain(diagnosis.messages)
        .filter_map(|message| {
            check::level(&message, &config).map(|level| Diagnostic { message, level })
        })
        .collect();
    // The global notebook stands in no repository, so its files are read
    // from the notebook's own storage.
    let source = |file: &str| {
        tree.read(file)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .or_else(|| {
                let inside = file.strip_prefix(&location.name)?.strip_prefix('/')?;
                storage.read(inside).ok()
            })
    };
    let mut report = Report {
        diagnostics,
        changes,
        records: live(&notebook).count(),
        bindings: live(&notebook)
            .filter(|file| file.record_type != Type::Task)
            .map(|file| file.record.paths().len())
            .sum(),
        fixable: diagnosis.fixable,
        history: match (asked, history.none_failed()) {
            (false, _) => HistoryAnswer::Absent,
            (true, true) => HistoryAnswer::Answered,
            (true, false) => HistoryAnswer::Failed,
        },
        styled: false,
        source: &source,
    };
    print(&mut report, args)?;
    Ok(if report.errors() > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// The report on standard output; with `--output-file`, the chosen format
/// in the file and the full report on standard output, for the person who
/// reads the job's log.
fn print(report: &mut Report, args: &CheckArgs) -> Result<(), Box<Message>> {
    if let Some(path) = &args.output_file {
        let mut encoded = Vec::new();
        report::write(report, args.output_format, &mut encoded)
            .and_then(|()| std::fs::write(path, encoded))
            .map_err(|error| {
                Box::new(Message::Unwritable {
                    path: path.display().to_string(),
                    detail: error.to_string(),
                })
            })?;
    }
    let format = match args.output_file {
        Some(_) => Format::Full,
        None => args.output_format,
    };
    report.styled = matches!(format, Format::Full | Format::Concise) && styled(&io::stdout());
    let mut stdout = io::stdout().lock();
    let written = report::write(report, format, &mut stdout);
    match written.and_then(|()| stdout.flush()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(Box::new(Message::Unwritable {
            path: catalog::STANDARD_OUTPUT.to_owned(),
            detail: error.to_string(),
        })),
        _ => Ok(()),
    }
}

/// The records the summary counts: those outside the archive. A task's
/// `paths` are a misplaced field, not bindings.
fn live(notebook: &Notebook) -> impl Iterator<Item = &RecordFile> {
    notebook
        .records()
        .iter()
        .filter(|file| !file.place.is_archive())
}

/// Colour on a terminal, never in a pipe or where `NO_COLOR` is set.
fn styled(stream: &impl IsTerminal) -> bool {
    stream.is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}

fn unreadable(root: &Path, error: StorageError) -> Box<Message> {
    let (path, detail) = match error {
        StorageError::NotFound { path } => (path, ErrorKind::NotFound.to_string()),
        StorageError::NotUtf8 { path } => (path, ErrorKind::InvalidData.to_string()),
        StorageError::Io { path, detail } => (path, detail),
    };
    let path = Path::new(&path)
        .strip_prefix(root)
        .map_or(path.clone(), |relative| relative.display().to_string());
    Box::new(Message::Unreadable { path, detail })
}

fn unwritable(root: &Path, error: StorageError) -> Box<Message> {
    let (path, detail) = match error {
        StorageError::NotFound { path } => (path, ErrorKind::NotFound.to_string()),
        StorageError::NotUtf8 { path } => (path, ErrorKind::InvalidData.to_string()),
        StorageError::Io { path, detail } => (path, detail),
    };
    let path = Path::new(&path)
        .strip_prefix(root)
        .map_or(path.clone(), |relative| relative.display().to_string());
    Box::new(Message::Unwritable { path, detail })
}

fn tree_unreadable(error: TreeError) -> Box<Message> {
    let (path, detail) = match error {
        TreeError::NotFound { path } => (path, ErrorKind::NotFound.to_string()),
        TreeError::Io { path, detail } => (path, detail),
        TreeError::Unlisted { detail } => (".".to_owned(), detail.unwrap_or_default()),
    };
    Box::new(Message::Unreadable { path, detail })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn prompt() -> Moment {
        Moment::Prompt {
            prompt: "Write a function".to_owned(),
        }
    }

    #[test]
    fn a_hook_whose_text_is_not_ready_by_the_deadline_prints_nothing() {
        let (release, released) = mpsc::channel::<()>();
        let printed = reply_within(
            Agent::ClaudeCode.harness().as_ref(),
            &prompt(),
            Duration::ZERO,
            move || {
                let _ = released.recv();
                "agent-notebook: a late text".to_owned().into()
            },
        );
        drop(release);
        assert_eq!(printed, "");
    }

    #[test]
    fn a_hook_whose_text_is_ready_in_time_prints_the_reply_of_its_harness() {
        let harness = Agent::ClaudeCode.harness();
        let deadline = milliseconds(DEFAULT_DEADLINE_MS);
        let printed = reply_within(harness.as_ref(), &prompt(), deadline, || {
            "agent-notebook: a text".to_owned().into()
        });
        assert_eq!(
            printed,
            harness.reply(&prompt(), "agent-notebook: a text", None)
        );
    }
}
