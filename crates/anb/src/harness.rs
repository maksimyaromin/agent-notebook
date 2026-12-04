//! The seam between anb and an agent's harness: what anb installs in the
//! harness's files, the events its hooks hand to `anb hook`, the reply it
//! reads back and the cap it puts on that reply's text.

mod agents_md;
pub(crate) mod block;
mod claude_code;
mod codex;
mod hook_file;
mod pi;

pub use agents_md::AgentsMd;
pub use claude_code::ClaudeCode;
pub use codex::Codex;
pub use pi::Pi;

use anb_core::config::Delivery;
use anb_core::message::Message;
use std::path::{Path, PathBuf};

/// One hook event, as `anb hook` delivers on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub moment: Moment,
    /// The session the harness names, when it names one.
    pub session: Option<String>,
    /// The working directory of the session, when the event gives it.
    pub directory: Option<PathBuf>,
}

/// The moments of a session that a hook delivers a text at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    /// The session started, resumed, was cleared, compacted or forked.
    /// `fresh` when the context that held earlier deliveries is gone.
    SessionStart { fresh: bool },
    /// The agent is about to read or change the files at `paths`.
    Touch { paths: Vec<PathBuf> },
    /// The user sent `prompt`.
    Prompt { prompt: String },
}

/// Each file an installation or a removal looked at, from the repository
/// root, with what it did to the file.
pub type Edits = Vec<(PathBuf, Edit)>;

pub trait Harness {
    /// Writes anb's parts into the harness's files in `repository`: a
    /// hook entry for each moment `delivery` switches on and the
    /// instruction block, in place of the parts anb wrote before.
    /// Everything else in those files stays as it was.
    ///
    /// # Errors
    /// A file that cannot be read or written, or that anb cannot edit
    /// without changing what it does not own.
    fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edits, Box<Message>>;

    /// Takes anb's parts out of the harness's files in `repository`.
    ///
    /// # Errors
    /// As [`Harness::install`].
    fn remove(&self, repository: &Path) -> Result<Edits, Box<Message>>;

    /// Which directories of rules a link puts where the harness loads rule
    /// files itself; `None` for a harness that loads none.
    fn rule_links(&self, _directories: &Directories) -> Option<RuleLinks> {
        None
    }

    /// Writes the links that hand the rule directories to the harness,
    /// where it loads rule files itself, and returns the links it wrote. A
    /// link already there is left as it is.
    ///
    /// # Errors
    /// Something anb did not write stands where a link goes, or a link
    /// cannot be written. Nothing is written then.
    fn link_rules(&self, _directories: &Directories) -> Result<Vec<PathBuf>, Box<Message>> {
        Ok(Vec::new())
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
    /// its line ending included.
    fn reply(&self, moment: &Moment, text: &str) -> String;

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
}

/// Which directories of rules the harness loads itself, through a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleLinks {
    /// The notebook's `rules/`.
    pub shared: bool,
    /// The notebook's `local/rules/`.
    pub local: bool,
    /// The global notebook's `rules/`.
    pub global: bool,
}

impl RuleLinks {
    /// How many of the links are not there.
    #[must_use]
    pub fn missing(&self) -> usize {
        [self.shared, self.local, self.global]
            .into_iter()
            .filter(|linked| !linked)
            .count()
    }
}
