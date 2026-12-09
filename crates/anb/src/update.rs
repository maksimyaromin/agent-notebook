//! The version a notebook requires, and how to install it: the method
//! that installed the running anb, read from the path of its binary, the
//! package manager run on a person's consent, and the anb that `PATH`
//! finds after it.

use crate::catalog;
use crate::install::{self, Install};
use crate::prompter::{Choice, Prompter};
use anb_core::message::Message;
use anb_core::write::Reply;
use semver::Version;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The version of this anb.
#[must_use]
pub fn version() -> Version {
    // Cargo refuses a package whose version is not SemVer, so the parse
    // cannot fail on a build cargo made.
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_else(|_| Version::new(0, 0, 0))
}

/// A notebook's `min-version` that the running anb does not meet, as a
/// session is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub required: Version,
    /// The running anb's.
    pub version: Version,
    /// What installs `required` the way the running anb was installed;
    /// `None` where anb cannot tell how it was installed.
    pub command: Option<Vec<String>>,
}

/// The command that installs `version` the way the running anb was
/// installed.
///
/// # Errors
/// `unsupported-update` where anb recognizes the install and runs
/// nothing for it, and `unknown-install` where it does not recognize it.
pub fn command(version: &Version) -> Result<Vec<String>, Box<Message>> {
    let (binary, install) = install::running();
    let path = binary.unwrap_or_default().display().to_string();
    let unsupported = |method: &str, lockfile: Option<PathBuf>| Message::UnsupportedUpdate {
        method: method.to_owned(),
        path: path.clone(),
        lockfile: lockfile.map(|lockfile| lockfile.display().to_string()),
        version: version.clone(),
    };
    let refusal = match install {
        Install::Global { method, .. } => return Ok(method.command(version)),
        Install::RunOnce(command) => unsupported(command.name(), None),
        Install::Configured(tool) => unsupported(tool.name(), None),
        Install::Locked {
            directory,
            lockfile,
        } => unsupported(
            lockfile.manager(),
            Some(directory.join(lockfile.file_name())),
        ),
        Install::Unrecognized => Message::UnknownInstall {
            path,
            version: version.clone(),
        },
    };
    Err(Box::new(refusal))
}

/// Asks the person whether to install what `requirement` names. False when
/// they choose not to or cancel, and where anb cannot tell how it was
/// installed, since there is no command to offer then.
pub fn offer(prompter: &mut impl Prompter, requirement: &Requirement) -> bool {
    let Some(command) = &requirement.command else {
        return false;
    };
    let choices = [
        Choice {
            value: true,
            label: catalog::OFFER_INSTALL,
            hint: catalog::offer_hint(command),
        },
        Choice {
            value: false,
            label: catalog::OFFER_DECLINE,
            hint: String::new(),
        },
    ];
    prompter
        .choose_one(&catalog::offer_question(requirement), &choices, &true)
        .unwrap_or(false)
}

/// Runs `command`, which installs `version`, as one process with standard
/// input and error inherited and standard output sent to `stdout`, then
/// asks the anb that `PATH` finds first for its version, as a hook will
/// find it.
///
/// The command never runs through a shell, and runs from a directory that
/// belongs to no project, since a package manager reads the settings
/// (`.npmrc`, `packageManager`, a workspace) of the directory it runs in
/// and of the directories above it.
///
/// # Errors
/// `update-failed` when the command does not succeed, and `shadowed`
/// when the anb on `PATH` prints another version.
pub fn run(command: &[String], version: &Version, stdout: Stdio) -> Result<Reply, Box<Message>> {
    let failed = |exit_code, detail| {
        Box::new(Message::UpdateFailed {
            command: command.to_vec(),
            exit_code,
            detail,
            running: self::version(),
        })
    };
    let Some((program, args)) = command.split_first() else {
        return Err(failed(None, None));
    };
    let outside = Outside::new().map_err(|error| failed(None, Some(error.to_string())))?;
    let status = Command::new(program)
        .args(args)
        .current_dir(&outside.0)
        .stdout(stdout)
        .status()
        .map_err(|error| failed(None, Some(error.to_string())))?;
    if !status.success() {
        return Err(failed(status.code(), None));
    }
    let (_, install) = install::running();
    let directory = install.linked_in().unwrap_or(Path::new("")).to_path_buf();
    let Some(path) = first_on_path() else {
        return Ok(Reply::Installed {
            version: version.clone(),
            path: directory.join(ANB).display().to_string(),
            next: None,
        });
    };
    let found = version_of(&path);
    if found != version.to_string() {
        return Err(Box::new(Message::Shadowed {
            found,
            path: path.display().to_string(),
            manager: program.clone(),
            version: version.clone(),
            directory: directory.display().to_string(),
        }));
    }
    Ok(Reply::Installed {
        version: version.clone(),
        path: path.display().to_string(),
        next: None,
    })
}

const ANB: &str = if cfg!(windows) { "anb.exe" } else { "anb" };

fn first_on_path() -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|directory| directory.join(ANB))
        .find(|candidate| candidate.is_file())
}

/// The version the anb at `path` prints, without the name before it; what
/// it printed, whole, when that is not `anb <version>`.
fn version_of(path: &Path) -> String {
    let printed = Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_default();
    match printed.strip_prefix("anb ") {
        Some(version) => version.to_owned(),
        None => printed,
    }
}

/// The working directory of a package manager: `/` on Unix, and on
/// Windows a new temporary directory, removed afterwards.
struct Outside(PathBuf);

impl Outside {
    #[cfg(not(windows))]
    #[allow(
        clippy::unnecessary_wraps,
        reason = "the same function on Windows creates a directory, which can fail"
    )]
    fn new() -> std::io::Result<Outside> {
        Ok(Outside(PathBuf::from("/")))
    }

    #[cfg(windows)]
    fn new() -> std::io::Result<Outside> {
        let directory = std::env::temp_dir().join(format!("anb-update-{}", std::process::id()));
        std::fs::create_dir_all(&directory)?;
        Ok(Outside(directory))
    }
}

#[cfg(windows)]
impl Drop for Outside {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
