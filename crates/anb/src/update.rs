//! The version a notebook requires, and how to install it: the method
//! that installed the running anb, read from the path of its binary, the
//! package manager run on a person's consent, and the anb that `PATH`
//! finds after it.

use crate::catalog;
use crate::prompter::{Choice, Prompter};
use anb_core::message::Message;
use anb_core::write::Reply;
use semver::Version;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The npm package that installs anb.
const PACKAGE: &str = "@supolka/agent-notebook";

/// The directory npm 11 installs the package into under a global prefix;
/// the commands it links are in the prefix's `bin`.
const NPM_GLOBAL: &str = "/lib/node_modules/@supolka/agent-notebook/node_modules/";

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

/// The method that installed an anb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Install {
    /// `npm install --global`.
    NpmGlobal,
    /// `pnpm add --global`.
    PnpmGlobal,
    /// A project's `node_modules`, the cache of `npx`, a build from
    /// source, a copied binary: anb does not update what another tool or a
    /// person put there.
    Unknown,
}

impl Install {
    /// The method that installed the binary at `binary`, a path with its
    /// links resolved. The layouts are those npm 11 and pnpm 11 write on
    /// macOS and Linux; a path on Windows is an unknown install until the
    /// layouts there are measured.
    #[must_use]
    pub fn of(binary: &Path) -> Install {
        let path = binary.to_string_lossy();
        if path.contains(NPM_GLOBAL) {
            return Install::NpmGlobal;
        }
        if pnpm_store(&path).is_some() {
            return Install::PnpmGlobal;
        }
        Install::Unknown
    }

    /// The method that installed the running anb.
    #[must_use]
    pub fn running() -> Install {
        binary().map_or(Install::Unknown, |binary| Install::of(&binary))
    }

    /// The command that installs `version` by this method; `None` for an
    /// unknown one.
    #[must_use]
    pub fn command(self, version: &Version) -> Option<Vec<String>> {
        let words: &[&str] = match self {
            Install::NpmGlobal => &["npm", "install", "--global"],
            Install::PnpmGlobal => &["pnpm", "add", "--global"],
            Install::Unknown => return None,
        };
        let mut command: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        command.push(package(version));
        Some(command)
    }
}

/// The npm package of anb at `version`, as a package manager installs it.
#[must_use]
pub fn package(version: &Version) -> String {
    format!("{PACKAGE}@{version}")
}

/// Where `path` enters `/store/v<n>/links/`, where pnpm's global store
/// keeps a package. The store is in `PNPM_HOME`, the directory where pnpm
/// links the commands of a global package.
fn pnpm_store(path: &str) -> Option<usize> {
    path.match_indices("/store/v")
        .find(|(start, marker)| {
            let rest = &path[start + marker.len()..];
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            digits > 0 && rest[digits..].starts_with("/links/")
        })
        .map(|(start, _)| start)
}

/// The running anb's binary, with its links resolved.
fn binary() -> Option<PathBuf> {
    std::env::current_exe().and_then(std::fs::canonicalize).ok()
}

/// The directory where the package manager that installed `binary` links
/// the command `anb`.
fn linked_in(binary: &Path) -> Option<PathBuf> {
    let path = binary.to_string_lossy();
    if let Some(prefix) = path.find(NPM_GLOBAL) {
        return Some(Path::new(&path[..prefix]).join("bin"));
    }
    pnpm_store(&path).map(|store| PathBuf::from(&path[..store]))
}

/// The command that installs `version` the way the running anb was
/// installed.
///
/// # Errors
/// `unknown-install` where anb cannot tell how it was installed.
pub fn command(version: &Version) -> Result<Vec<String>, Box<Message>> {
    let binary = binary();
    binary
        .as_deref()
        .and_then(|binary| Install::of(binary).command(version))
        .ok_or_else(|| {
            Box::new(Message::UnknownInstall {
                path: binary.unwrap_or_default().display().to_string(),
                version: version.clone(),
            })
        })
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
    let directory = binary().as_deref().and_then(linked_in).unwrap_or_default();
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
