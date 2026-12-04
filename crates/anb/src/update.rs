//! The version a notebook requires, and how to install it: the method
//! that installed the running anb, read from the path of its binary.

use semver::Version;
use std::path::Path;

/// The npm package that installs anb.
const PACKAGE: &str = "@supolka/agent-notebook";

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
    /// macOS and Linux.
    #[must_use]
    pub fn of(binary: &Path) -> Install {
        let path = binary.to_string_lossy();
        if path.contains("/lib/node_modules/@supolka/agent-notebook/node_modules/") {
            return Install::NpmGlobal;
        }
        if in_pnpm_store(&path) {
            return Install::PnpmGlobal;
        }
        Install::Unknown
    }

    /// The method that installed the running anb.
    #[must_use]
    pub fn running() -> Install {
        std::env::current_exe()
            .and_then(std::fs::canonicalize)
            .map_or(Install::Unknown, |binary| Install::of(&binary))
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
        command.push(format!("{PACKAGE}@{version}"));
        Some(command)
    }
}

/// Whether `path` runs through `/store/v<n>/links/`, where pnpm's global
/// store keeps a package.
fn in_pnpm_store(path: &str) -> bool {
    path.match_indices("/store/v").any(|(start, marker)| {
        let rest = &path[start + marker.len()..];
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        digits > 0 && rest[digits..].starts_with("/links/")
    })
}
