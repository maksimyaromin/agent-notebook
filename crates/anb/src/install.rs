//! How the running anb was installed, read from the resolved path of its
//! binary and a few files beside it: the method, the command that installs
//! another version the same way, and the directory where that command links
//! `anb`.
//!
//! The layouts are the ones each package manager wrote at its default
//! directories on macOS and Linux. A layout no row describes, a path on
//! Windows among them, is an install anb does not recognize.

use semver::Version;
use std::path::{Path, PathBuf};

/// The npm package that installs anb.
pub const PACKAGE: &str = "@supolka/agent-notebook";

/// The suffixes of the platform packages, one of which carries the binary.
/// The npm package's launcher, `packages/agent-notebook/bin/anb.js`, names
/// the same five; a platform added there needs its suffix here.
const PLATFORMS: [&str; 5] = [
    "darwin-arm64",
    "darwin-x64",
    "linux-x64",
    "linux-arm64",
    "win32-x64",
];

/// How an anb was installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Install {
    /// A command on `PATH`, which `method` updates; `linked_in` is the
    /// directory where it links `anb`, `None` where its own settings
    /// choose it.
    Global {
        method: Global,
        linked_in: Option<PathBuf>,
    },
    RunOnce(RunOnce),
    /// A dependency of `directory`, whose `lockfile` pins its version.
    Locked {
        directory: PathBuf,
        lockfile: Lockfile,
    },
    Configured(Configured),
    Unrecognized,
}

/// A package manager's global install.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Global {
    Npm,
    /// pnpm 11 or 12, which lay out the same directories.
    Pnpm,
    Pnpm10,
    /// Yarn 1; later versions of Yarn have no global install.
    Yarn,
    Bun,
    Volta,
    VitePlus,
    Deno,
}

/// A command that runs a package once from its cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOnce {
    Npx,
    PnpmDlx,
    Bunx,
    YarnDlx,
}

/// The lockfile that pins a dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lockfile {
    Npm,
    Pnpm,
    Yarn,
    YarnPnp,
    Bun,
}

/// A tool whose own configuration names the version it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Configured {
    Mise,
}

/// What [`of`] reads besides the binary's path.
pub trait Disk {
    fn exists(&self, path: &Path) -> bool;
    /// The text of the file at `path`; `None` when it cannot be read.
    fn read(&self, path: &Path) -> Option<String>;
}

/// The running anb's binary, with its links resolved, and how it was
/// installed.
#[must_use]
pub fn running() -> (Option<PathBuf>, Install) {
    let binary = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    let install = binary
        .as_deref()
        .map_or(Install::Unrecognized, |binary| of(binary, &FileSystem));
    (binary, install)
}

struct FileSystem;

impl Disk for FileSystem {
    fn exists(&self, path: &Path) -> bool {
        path.try_exists().unwrap_or(false)
    }

    fn read(&self, path: &Path) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }
}

/// How the binary at `binary`, a path with its links resolved, was
/// installed.
#[must_use]
pub fn of(binary: &Path, disk: &impl Disk) -> Install {
    let Some(path) = binary.to_str() else {
        return Install::Unrecognized;
    };
    let binary = Binary::new(path);
    let rows: [Row; 14] = [
        npx, pnpm_dlx, bunx, yarn_dlx, pnpm, pnpm_10, volta, vite_plus, bun, yarn, deno, mise,
        locked, npm,
    ];
    rows.iter()
        .find_map(|row| row(&binary, disk))
        .unwrap_or(Install::Unrecognized)
}

type Row = fn(&Binary, &dyn Disk) -> Option<Install>;

fn npx(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    binary.ends_with("_npx/<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb")?;
    Some(Install::RunOnce(RunOnce::Npx))
}

/// pnpm lays out a dlx cache as it lays out a project; the directory's
/// `package.json`, named `dlx`, is what tells them apart.
fn pnpm_dlx(binary: &Binary, disk: &dyn Disk) -> Option<Install> {
    let start = binary.ends_with(
        "dlx/<hash>/<id>/node_modules/.pnpm/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb",
    )?;
    let manifest = disk.read(&binary.directory(start + 3).join("package.json"))?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest).ok()?;
    (manifest["name"] == "dlx").then_some(Install::RunOnce(RunOnce::PnpmDlx))
}

fn bunx(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    binary.holds(".bun/install/cache/.bunx-<uid>")?;
    Some(Install::RunOnce(RunOnce::Bunx))
}

fn yarn_dlx(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    binary.holds("xfs-<hash>/dlx-<id>/.yarn/unplugged")?;
    Some(Install::RunOnce(RunOnce::YarnDlx))
}

fn pnpm(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let home = binary.holds("store/v11/links/@supolka/agent-notebook-<platform>")?;
    Some(Install::Global {
        method: Global::Pnpm,
        linked_in: Some(binary.directory(home).join("bin")),
    })
}

fn pnpm_10(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let home = binary.holds("global/5/.pnpm/@supolka+agent-notebook-<platform>@<version>")?;
    Some(Install::Global {
        method: Global::Pnpm10,
        linked_in: Some(binary.directory(home)),
    })
}

fn volta(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let home = binary.holds(
        ".volta/tools/image/packages/@supolka/agent-notebook/lib/node_modules/@supolka/agent-notebook/node_modules",
    )?;
    Some(Install::Global {
        method: Global::Volta,
        linked_in: Some(binary.directory(home).join(".volta/bin")),
    })
}

fn vite_plus(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let home = binary.holds(
        "vite-plus/packages/@supolka/agent-notebook/<id>/lib/node_modules/@supolka/agent-notebook/node_modules",
    )?;
    Some(Install::Global {
        method: Global::VitePlus,
        linked_in: Some(binary.directory(home).join("vite-plus/bin")),
    })
}

fn bun(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let home = binary
        .ends_with(".bun/install/global/node_modules/@supolka/agent-notebook-<platform>/bin/anb")?;
    Some(Install::Global {
        method: Global::Bun,
        linked_in: Some(binary.directory(home).join(".bun/bin")),
    })
}

fn yarn(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    binary
        .ends_with(".config/yarn/global/node_modules/@supolka/agent-notebook-<platform>/bin/anb")?;
    Some(Install::Global {
        method: Global::Yarn,
        linked_in: None,
    })
}

fn deno(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let home = binary
        .holds(".deno/bin/.anb/node_modules/.deno/@supolka+agent-notebook-<platform>@<version>")?;
    Some(Install::Global {
        method: Global::Deno,
        linked_in: Some(binary.directory(home).join(".deno/bin")),
    })
}

fn mise(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    binary.holds("mise/installs/npm-supolka-agent-notebook/<version>/node_modules/.mise")?;
    Some(Install::Configured(Configured::Mise))
}

/// A dependency of a directory, in one of the three layouts a package
/// manager writes there, named by the one lockfile the directory holds.
/// A bun or Yarn 1 global folder under another name holds the same files
/// as a project, so this cannot tell the two apart.
fn locked(binary: &Binary, disk: &dyn Disk) -> Option<Install> {
    let (start, layout) = [
        (
            Layout::Pnpm,
            "node_modules/.pnpm/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb",
        ),
        (
            Layout::Unplugged,
            ".yarn/unplugged/@supolka-agent-notebook-<platform>-npm-<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb",
        ),
        (
            Layout::NodeModules,
            "node_modules/@supolka/agent-notebook-<platform>/bin/anb",
        ),
    ]
    .into_iter()
    .find_map(|(layout, pattern)| Some((binary.ends_with(pattern)?, layout)))?;
    let directory = binary.directory(start);
    let beside = |file: &str| disk.exists(&directory.join(file));
    let lockfiles: Vec<Lockfile> = [Lockfile::Npm, Lockfile::Pnpm, Lockfile::Yarn, Lockfile::Bun]
        .into_iter()
        .filter(|lockfile| beside(lockfile.file_name()))
        .collect();
    let [lockfile] = lockfiles[..] else {
        return None;
    };
    let lockfile = match (layout, lockfile) {
        (Layout::NodeModules, Lockfile::Npm | Lockfile::Bun) | (Layout::Pnpm, Lockfile::Pnpm) => {
            lockfile
        }
        (Layout::NodeModules, Lockfile::Yarn) if beside("node_modules/.yarn-integrity") => lockfile,
        (Layout::Unplugged, Lockfile::Yarn) if beside(".pnp.cjs") => Lockfile::YarnPnp,
        _ => return None,
    };
    Some(Install::Locked {
        directory,
        lockfile,
    })
}

/// Where a package manager puts a dependency in a directory. The pnpm and
/// unplugged layouts also end in the plain one, so they are tried first.
#[derive(Clone, Copy)]
enum Layout {
    NodeModules,
    Pnpm,
    Unplugged,
}

fn npm(binary: &Binary, _: &dyn Disk) -> Option<Install> {
    let prefix = binary.ends_with(
        "lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-<platform>/bin/anb",
    )?;
    if binary.segments[..prefix].contains(&"@supolka") {
        return None;
    }
    Some(Install::Global {
        method: Global::Npm,
        linked_in: Some(binary.directory(prefix).join("bin")),
    })
}

impl Install {
    /// The command that installs `version` this way; `None` where anb
    /// runs nothing for it.
    #[must_use]
    pub fn command(&self, version: &Version) -> Option<Vec<String>> {
        let Install::Global { method, .. } = self else {
            return None;
        };
        Some(method.command(version))
    }

    /// The directory where the command of a global install links `anb`.
    #[must_use]
    pub fn linked_in(&self) -> Option<&Path> {
        match self {
            Install::Global { linked_in, .. } => linked_in.as_deref(),
            _ => None,
        }
    }
}

impl RunOnce {
    /// The command's name, as `unsupported-update` carries it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            RunOnce::Npx => "npx",
            RunOnce::PnpmDlx => "pnpm dlx",
            RunOnce::Bunx => "bunx",
            RunOnce::YarnDlx => "yarn dlx",
        }
    }
}

impl Configured {
    /// The tool's name, as `unsupported-update` carries it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Configured::Mise => "mise",
        }
    }
}

impl Lockfile {
    /// The package manager that writes it, as `unsupported-update`
    /// carries it.
    #[must_use]
    pub fn manager(self) -> &'static str {
        match self {
            Lockfile::Npm => "npm",
            Lockfile::Pnpm => "pnpm",
            Lockfile::Yarn | Lockfile::YarnPnp => "yarn",
            Lockfile::Bun => "bun",
        }
    }

    /// The file's name in the directory it pins.
    #[must_use]
    pub fn file_name(self) -> &'static str {
        match self {
            Lockfile::Npm => "package-lock.json",
            Lockfile::Pnpm => "pnpm-lock.yaml",
            Lockfile::Yarn | Lockfile::YarnPnp => "yarn.lock",
            Lockfile::Bun => "bun.lock",
        }
    }
}

impl Global {
    /// The command that installs `version` this way.
    #[must_use]
    pub fn command(self, version: &Version) -> Vec<String> {
        let package = package(version);
        let (words, package): (&[&str], String) = match self {
            Global::Npm => (&["npm", "install", "--global"], package),
            Global::Pnpm | Global::Pnpm10 => (&["pnpm", "add", "--global"], package),
            Global::Yarn => (&["yarn", "global", "add"], package),
            Global::Bun => (&["bun", "add", "--global"], package),
            Global::Volta => (&["volta", "install"], package),
            Global::VitePlus => (&["vp", "install", "--global"], package),
            Global::Deno => (
                &[
                    "deno",
                    "install",
                    "--global",
                    "--allow-all",
                    "--name",
                    "anb",
                    "--force",
                ],
                format!("npm:{package}"),
            ),
        };
        words
            .iter()
            .map(|word| (*word).to_owned())
            .chain([package])
            .collect()
    }
}

/// The npm package of anb at `version`, as a package manager installs it.
#[must_use]
pub fn package(version: &Version) -> String {
    format!("{PACKAGE}@{version}")
}

struct Binary<'a> {
    segments: Vec<&'a str>,
}

impl<'a> Binary<'a> {
    fn new(path: &'a str) -> Binary<'a> {
        Binary {
            segments: path.split('/').collect(),
        }
    }

    /// The index of the segment where `pattern` starts, when the path ends
    /// with it.
    fn ends_with(&self, pattern: &str) -> Option<usize> {
        let pattern: Vec<&str> = pattern.split('/').collect();
        let start = self.segments.len().checked_sub(pattern.len())?;
        fits_from(&self.segments[start..], &pattern).then_some(start)
    }

    /// The index of the segment where `pattern` first starts.
    fn holds(&self, pattern: &str) -> Option<usize> {
        let pattern: Vec<&str> = pattern.split('/').collect();
        (0..=self.segments.len().saturating_sub(pattern.len()))
            .find(|&start| fits_from(&self.segments[start..], &pattern))
    }

    /// The directory of the first `count` segments.
    fn directory(&self, count: usize) -> PathBuf {
        let directory = self.segments[..count].join("/");
        if directory.is_empty() {
            PathBuf::from("/")
        } else {
            PathBuf::from(directory)
        }
    }
}

fn fits_from(segments: &[&str], pattern: &[&str]) -> bool {
    segments.len() >= pattern.len()
        && segments
            .iter()
            .zip(pattern)
            .all(|(segment, pattern)| fits(segment, pattern))
}

/// Whether `segment` fits `pattern`, a segment of the measured layouts:
/// `<platform>` stands for a platform package's suffix, `<uid>` for a
/// user's numeric id, and any other name in angle brackets for one or more
/// characters a package manager chose.
fn fits(segment: &str, pattern: &str) -> bool {
    let Some(open) = pattern.find('<') else {
        return segment == pattern;
    };
    let Some(close) = pattern[open..].find('>').map(|close| open + close) else {
        return segment == pattern;
    };
    let Some(segment) = segment.strip_prefix(&pattern[..open]) else {
        return false;
    };
    let rest = &pattern[close + 1..];
    match &pattern[open + 1..close] {
        "platform" => PLATFORMS.iter().any(|platform| {
            segment
                .strip_prefix(platform)
                .is_some_and(|tail| fits(tail, rest))
        }),
        "uid" => {
            let digits = segment.bytes().take_while(u8::is_ascii_digit).count();
            digits > 0 && fits(&segment[digits..], rest)
        }
        _ => {
            !segment.is_empty()
                && segment
                    .char_indices()
                    .skip(1)
                    .map(|(end, _)| end)
                    .chain([segment.len()])
                    .any(|end| fits(&segment[end..], rest))
        }
    }
}
