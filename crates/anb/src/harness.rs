//! The seam between anb and an agent's harness: what anb installs in the
//! harness's files, the events its hooks hand to `anb hook`, the reply it
//! reads back and the cap it puts on that reply's text.

mod agents_md;
pub(crate) mod block;
mod claude_code;
mod codex;
mod command;
mod hook_file;
mod pi;

pub use agents_md::AgentsMd;
pub use claude_code::ClaudeCode;
pub use codex::Codex;
pub use command::Shell;
pub(crate) use command::paths as command_paths;
pub use pi::Pi;

pub(crate) use hook_file::is_earlier_command;

use anb_core::config::Delivery;
use anb_core::message::Message;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// One hook event, as `anb hook` delivers on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub moment: Moment,
    /// The session the harness names, when it names one.
    pub session: Option<String>,
    /// The working directory of the session, when the event gives it.
    pub directory: Option<PathBuf>,
    /// The configuration directory the harness runs from, when the event
    /// tells it and anb links rules into it.
    pub config_dir: Option<PathBuf>,
}

/// The moments of a session that a hook delivers a text at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    /// The session started, resumed, was cleared, compacted or forked.
    /// `fresh` when the context that held earlier deliveries is gone.
    SessionStart { fresh: bool },
    /// The agent is about to read or change the files at `paths`.
    Touch { paths: Vec<PathBuf> },
    /// The agent is about to run `command`, written for `shell`. Each
    /// existing file of the project that it names counts as touched.
    Command { command: String, shell: Shell },
    /// The agent is about to search the file or the directory at `path`.
    /// A file counts as touched.
    Search { path: PathBuf },
    /// The user sent `prompt`.
    Prompt { prompt: String },
}

/// Each file an installation or a removal looked at, from the repository
/// root, with what it did to the file.
pub type Edits = Vec<(PathBuf, Edit)>;

pub trait Harness {
    /// What installing anb's parts into the harness's files in
    /// `repository` changes, read from its files and written nowhere: a
    /// hook entry for each moment `delivery` switches on and the
    /// instruction block, in place of the parts anb wrote before.
    /// Everything else in those files stays as it was.
    ///
    /// # Errors
    /// A file that cannot be read, or that anb cannot edit without changing
    /// what it does not own.
    fn installation(
        &self,
        repository: &Repository,
        delivery: &Delivery,
    ) -> Result<Vec<Change>, Box<Message>>;

    /// What taking anb's parts out of the harness's files in `repository`
    /// changes, written nowhere.
    ///
    /// # Errors
    /// A file that cannot be read, or whose block anb cannot find whole.
    fn removal(&self, repository: &Repository) -> Result<Vec<Change>, Box<Message>>;

    /// What taking out the hook entries an earlier release of anb wrote
    /// changes, whose commands this release does not have; written
    /// nowhere. anb's current entries stay.
    ///
    /// # Errors
    /// A file that cannot be read.
    fn stale_removal(&self, _repository: &Repository) -> Result<Vec<Change>, Box<Message>> {
        Ok(Vec::new())
    }

    /// Writes [`Harness::installation`].
    ///
    /// # Errors
    /// As [`Harness::installation`], and a file that cannot be written.
    fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edits, Box<Message>> {
        write(
            repository,
            &self.installation(&Repository::on_disk(repository), delivery)?,
        )
    }

    /// Writes [`Harness::removal`].
    ///
    /// # Errors
    /// As [`Harness::removal`], and a file that cannot be written.
    fn remove(&self, repository: &Path) -> Result<Edits, Box<Message>> {
        write(repository, &self.removal(&Repository::on_disk(repository))?)
    }

    /// Which directories of rules a link puts where the harness loads rule
    /// files itself; `None` for a harness that loads none.
    fn rule_links(&self, _directories: &Directories) -> Option<RuleLinks> {
        None
    }

    /// The links at `place` that hand the rule directories to the harness,
    /// where it loads rule files itself; a link already there is an
    /// unchanged part.
    ///
    /// # Errors
    /// Something anb did not write stands where a link goes.
    fn linking(
        &self,
        _directories: &Directories,
        _place: LinkPlace,
    ) -> Result<Vec<Change>, Box<Message>> {
        Ok(Vec::new())
    }

    /// The removal of anb's links at `place`. Whatever else stands where a
    /// link would be is not anb's and stays.
    fn unlinking(&self, _directories: &Directories, _place: LinkPlace) -> Vec<Change> {
        Vec::new()
    }

    /// Writes the links of both places and returns the links it wrote.
    ///
    /// # Errors
    /// As [`Harness::linking`], and a link that cannot be written. Nothing
    /// is written when a place refuses.
    fn link_rules(&self, directories: &Directories) -> Result<Vec<PathBuf>, Box<Message>> {
        let mut changes = self.linking(directories, LinkPlace::Project)?;
        changes.extend(self.linking(directories, LinkPlace::Home)?);
        let edits = write(directories.repository, &changes)?;
        Ok(edits
            .into_iter()
            .filter(|(_, edit)| *edit == Edit::Wrote)
            .map(|(link, _)| directories.repository.join(link))
            .collect())
    }
}

/// Where a harness's links to rule directories are: in the project, for
/// its notebook, or in the home directory, for the global notebook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPlace {
    Project,
    Home,
}

/// What an installation or a removal does to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// From the repository root, or absolute for a file outside it.
    pub file: PathBuf,
    pub edit: Edit,
    /// Whether anb's part was in the file before.
    pub present: bool,
    pub part: Part,
    pub after: After,
}

/// anb's part in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// The hook entries of `events`, written in place of the entries of
    /// an earlier release in `replaced`.
    HookEntries {
        events: Vec<String>,
        replaced: Vec<EarlierEntry>,
    },
    /// The instruction block.
    Block,
    /// A file anb leaves as it is because it imports the file the block
    /// goes into.
    Imports(&'static str),
    /// A file that is anb's as a whole.
    File,
    /// A link to the directory `target`.
    Link { target: PathBuf },
}

/// A hook entry an earlier release of anb wrote, whose command this
/// release does not have: the command and the events it ran on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarlierEntry {
    pub command: String,
    pub events: Vec<String>,
}

/// What the file is after a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    Same,
    Text(String),
    Deleted,
    /// A link that points at this path.
    Link(PathBuf),
    Unlinked,
}

/// Writes `changes` to the files under `repository`, in their order.
///
/// # Errors
/// The first file or link that cannot be written; those before it are
/// written.
pub fn write(repository: &Path, changes: &[Change]) -> Result<Edits, Box<Message>> {
    for change in changes {
        let path = repository.join(&change.file);
        let unwritable = |error: std::io::Error| {
            Box::new(Message::Unwritable {
                path: shown(&change.file),
                detail: error.to_string(),
            })
        };
        match &change.after {
            After::Same => {}
            After::Text(text) => {
                if let Some(directory) = path.parent() {
                    fs::create_dir_all(directory).map_err(unwritable)?;
                }
                fs::write(&path, text).map_err(unwritable)?;
            }
            After::Deleted => match fs::remove_file(&path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(unwritable(error)),
                _ => {}
            },
            After::Link(pointer) => {
                if let Some(directory) = path.parent() {
                    fs::create_dir_all(directory).map_err(unwritable)?;
                }
                symlink_directory(pointer, &path).map_err(unwritable)?;
            }
            After::Unlinked => {
                // Windows keeps a link to a directory as a directory entry.
                fs::remove_file(&path)
                    .or_else(|_| fs::remove_dir(&path))
                    .map_err(unwritable)?;
            }
        }
    }
    Ok(changes
        .iter()
        .map(|change| (change.file.clone(), change.edit))
        .collect())
}

/// `path` with `.` and `..` resolved by its names alone.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normal.pop();
            }
            other => normal.push(other),
        }
    }
    normal
}

/// `file` as messages name it, with `/` between its parts.
#[must_use]
pub fn shown(file: &Path) -> String {
    file.to_string_lossy().replace('\\', "/")
}

#[cfg(unix)]
fn symlink_directory(pointer: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(pointer, link)
}

#[cfg(windows)]
fn symlink_directory(pointer: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(pointer, link)
}

/// A repository's files as a plan reads them: the files on disk, with the
/// changes `with` laid over them as if they were written.
pub struct Repository {
    root: PathBuf,
    planned: Vec<Change>,
}

impl Repository {
    #[must_use]
    pub fn on_disk(root: &Path) -> Repository {
        Repository {
            root: root.to_path_buf(),
            planned: Vec::new(),
        }
    }

    /// These files with `changes` laid over them; a later change to a file
    /// stands over an earlier one.
    #[must_use]
    pub fn with(mut self, changes: &[Change]) -> Repository {
        self.planned.extend_from_slice(changes);
        self
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// What the last change laid over `file` leaves there; `None` where no
    /// change touches the file.
    fn planned(&self, file: &str) -> Option<&After> {
        self.planned
            .iter()
            .rev()
            .find(|change| change.file == Path::new(file) && change.after != After::Same)
            .map(|change| &change.after)
    }

    /// The text of `file`, a path from the root; `None` when there is
    /// none.
    pub(crate) fn read(&self, file: &str) -> Result<Option<String>, Box<Message>> {
        match self.planned(file) {
            Some(After::Text(text)) => Ok(Some(text.clone())),
            Some(After::Deleted | After::Unlinked | After::Link(_)) => Ok(None),
            Some(After::Same) | None => read(&self.root.join(file), file),
        }
    }

    /// Whether anything stands at `file`, a link that points nowhere
    /// included.
    pub(crate) fn exists(&self, file: &str) -> bool {
        match self.planned(file) {
            Some(After::Deleted | After::Unlinked) => false,
            Some(After::Text(_) | After::Link(_)) => true,
            Some(After::Same) | None => fs::symlink_metadata(self.root.join(file)).is_ok(),
        }
    }

    pub(crate) fn is_link(&self, file: &str) -> bool {
        match self.planned(file) {
            Some(After::Link(_)) => true,
            Some(_) => false,
            None => fs::read_link(self.root.join(file)).is_ok(),
        }
    }
}

/// The text of the file at `path`, named `file` in messages; `None` when
/// there is none.
pub(crate) fn read(path: &Path, file: &str) -> Result<Option<String>, Box<Message>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Box::new(Message::Unreadable {
            path: file.to_owned(),
            detail: error.to_string(),
        })),
    }
}

/// A harness that runs `anb hook` on the events of a session.
pub trait Hooks: Harness {
    /// The most characters the harness hands to the model in one hook
    /// text.
    fn cap(&self) -> usize;

    /// The event in `input`, the bytes the harness wrote to the hook's
    /// standard input; `None` for an event or a tool nothing is delivered
    /// on, and for input that is not an event.
    fn event(&self, input: &[u8]) -> Option<Event>;

    /// What `anb hook` prints to hand `text` to the session at `moment`,
    /// and `notice` to the person, its line ending included.
    fn reply(&self, moment: &Moment, text: &str, notice: Option<&str>) -> String;

    /// Names `session`, and this harness as the agent, to the commands the
    /// agent runs later in the session, where the harness offers a way.
    /// Failing to is no failure of the hook.
    fn export_session(&self, session: &str);
}

/// What an installation or a removal did to a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Wrote,
    Removed,
    Unchanged,
}

/// The directories a harness's rule links live in and point at.
pub struct Directories<'a> {
    /// The root of the repository.
    pub repository: &'a Path,
    /// The project's notebook.
    pub notebook: &'a Path,
    /// The home directory, which holds the global notebook.
    pub home: Option<&'a Path>,
    /// Claude Code's configuration directory, whose `rules/` receives the
    /// link to the global notebook's rules.
    pub config_dir: Option<&'a Path>,
}

/// Which directories of rules the harness loads itself, through a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleLinks {
    /// The notebook's `rules/`.
    pub shared: bool,
    /// The notebook's `local/rules/`.
    pub local: bool,
    /// The global notebook's `rules/`; `None` when the configuration
    /// directory that link belongs in is not known.
    pub global: Option<bool>,
}

impl RuleLinks {
    /// How many of the links are not there, of those whose place is known.
    #[must_use]
    pub fn missing(&self) -> usize {
        [Some(self.shared), Some(self.local), self.global]
            .into_iter()
            .filter(|linked| *linked == Some(false))
            .count()
    }
}
