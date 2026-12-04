//! The format 2 command line: the clap definitions, and one function for
//! each command that builds the adapters, calls the Core and prints.

use crate::catalog;
use crate::fs_storage::{FsStorage, NOTEBOOK_DIR, project_anchor};
use crate::git::GitHistory;
use crate::report::{self, Diagnostic, Format, Report};
use crate::settings;
use crate::working_tree::WorkingTree;
use anb_core::config::{Config, FORMAT};
use anb_core::history::{History, NoHistory};
use anb_core::message::Message;
use anb_core::notebook::{Notebook, Place, RecordFile};
use anb_core::record::Type;
use anb_core::tree::{Tree, TreeError};
use anb_core::{StorageError, check};
use clap::{Args, Parser, Subcommand};
use std::io::{self, ErrorKind, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(name = "anb", version, about = catalog::ABOUT)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = catalog::CHECK_ABOUT)]
    Check(CheckArgs),
}

#[derive(Debug, Args)]
struct CheckArgs {
    #[arg(long, help = catalog::FIX_HELP)]
    fix: bool,
    #[arg(long, value_enum, default_value_t = Format::Full, help = catalog::OUTPUT_FORMAT_HELP)]
    output_format: Format,
    #[arg(long, value_name = "PATH", help = catalog::OUTPUT_FILE_HELP)]
    output_file: Option<PathBuf>,
}

/// Whether the notebook of the project `start` belongs to is written in
/// format 2 or later.
#[must_use]
pub fn serves(start: &Path) -> bool {
    let notebook = FsStorage::new(project_anchor(start).join(NOTEBOOK_DIR));
    settings::format(&notebook).is_some_and(|format| format >= i64::from(FORMAT))
}

/// The entry point of the format 2 command line. A wrong command line exits
/// with clap's code 2, as a command that cannot run does.
#[must_use]
pub fn main() -> ExitCode {
    let cli = Cli::parse();
    let start = std::env::current_dir().unwrap_or_default();
    let outcome = match cli.command {
        Command::Check(args) => run_check(&start, &args),
    };
    match outcome {
        Ok(exit) => exit,
        Err(refusal) => {
            let _ = report::refusal(&refusal, styled(&io::stderr()), &mut io::stderr());
            ExitCode::from(2)
        }
    }
}

/// `anb check`: exits 1 when an error is left, 0 otherwise.
fn run_check(start: &Path, args: &CheckArgs) -> Result<ExitCode, Box<Message>> {
    let root = project_anchor(start).to_path_buf();
    let directory = root.join(NOTEBOOK_DIR);
    if !directory.is_dir() {
        return Err(Box::new(Message::NoNotebook {
            directory: start.display().to_string(),
        }));
    }
    let mut storage = FsStorage::new(directory);
    let tree = WorkingTree::open(root.clone());
    let config = settings::load(&storage, &tree);
    if config.format < FORMAT {
        return Err(Box::new(Message::OlderFormat));
    }
    config.ensure_writable()?;
    match GitHistory::open(&root) {
        Some(history) => checked(&root, &mut storage, &tree, &history, true, &config, args),
        None => checked(&root, &mut storage, &tree, &NoHistory, false, &config, args),
    }
}

fn checked(
    root: &Path,
    storage: &mut FsStorage,
    tree: &WorkingTree,
    history: &impl History,
    asked: bool,
    config: &Config,
    args: &CheckArgs,
) -> Result<ExitCode, Box<Message>> {
    let unreadable = |error| unreadable(root, error);
    let mut notebook = load(storage, root)?;
    let mut changes = Vec::new();
    if args.fix {
        changes = check::fix(storage, &notebook, tree, history).map_err(|error| match error {
            check::FixError::Tree(error) => tree_unreadable(error),
            check::FixError::Storage(error) => unreadable(error),
        })?;
        notebook = load(storage, root)?;
    }
    let diagnostics = check::check(&notebook, tree, history, config)
        .map_err(tree_unreadable)?
        .into_iter()
        .filter_map(|message| {
            check::level(&message, config).map(|level| Diagnostic { message, level })
        })
        .collect();
    let source = |file: &str| {
        tree.read(file)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
    };
    let mut report = Report {
        diagnostics,
        changes,
        records: live(&notebook).count(),
        bindings: live(&notebook)
            .filter(|file| file.record_type != Type::Task)
            .map(|file| file.record.paths().len())
            .sum(),
        fixable: check::fixable(&notebook, tree, history).map_err(tree_unreadable)?,
        history: asked,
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
/// in the file and the concise one on standard output.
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
        Some(_) => Format::Concise,
        None => args.output_format,
    };
    report.styled = styled(&io::stdout());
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

fn load(storage: &FsStorage, root: &Path) -> Result<Notebook, Box<Message>> {
    Notebook::load(storage, NOTEBOOK_DIR).map_err(|error| unreadable(root, error))
}

/// The records the summary counts: those outside the archive. A task's
/// `paths` are a misplaced field, not bindings.
fn live(notebook: &Notebook) -> impl Iterator<Item = &RecordFile> {
    notebook
        .records()
        .iter()
        .filter(|file| file.place != Place::Archive)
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

fn tree_unreadable(error: TreeError) -> Box<Message> {
    let (path, detail) = match error {
        TreeError::NotFound { path } => (path, ErrorKind::NotFound.to_string()),
        TreeError::Io { path, detail } => (path, detail),
    };
    Box::new(Message::Unreadable { path, detail })
}
