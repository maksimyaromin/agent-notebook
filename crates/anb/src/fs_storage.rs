//! The filesystem adapter behind the Storage seam, and where the notebook
//! root lives on disk.
//!
//! Writes sync a new temporary file before replacing the target. Unix
//! hosts also sync directory entries, including newly created parents.
//! A sync error after rename can mean the write is visible but not durable;
//! callers reconcile exact bytes before retrying a multi-file operation.
//! Private `.tmp` directories exclude their contents from Git before a
//! metadata write, independently of the notebook's own ignore rules.
//!
//! A symlink is never a record, wherever it points: the seam cannot vouch
//! for a file it did not write, and following one would let a link
//! committed to a project decide what a later reader's `show` prints.

use crate::catalog;
use anb_core::{Storage, StorageError};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::fs;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Private practices for a local project. Linked worktrees use their common
/// Git directory as identity; unrelated checkouts and non-Git directories do
/// not share personal preferences just because their names match.
///
/// # Errors
/// A project path that cannot be resolved.
pub fn personal_root(project: &Path, user: &Path) -> Result<PathBuf, StorageError> {
    let anchor = project_anchor(project);
    let identity = crate::git::common_dir(anchor).unwrap_or_else(|| anchor.to_path_buf());
    let identity = identity.canonicalize().map_err(|error| StorageError::Io {
        path: identity.display().to_string(),
        detail: error.to_string(),
    })?;
    let digest = Sha256::digest(identity.as_os_str().as_encoded_bytes());
    let mut key = String::with_capacity(64);
    for byte in digest {
        let _ = write!(key, "{byte:02x}");
    }
    Ok(user.join("projects").join(key))
}

/// The project `start` belongs to: the nearest ancestor already holding a
/// notebook or a repository, else `start` itself. A directory above `.git`
/// belongs to another project. It is what a relative path in the notebook
/// is read from — the working directory of the moment is not stable enough
/// to mean anything to a later reader.
#[must_use]
pub fn project_anchor(start: &Path) -> &Path {
    for dir in start.ancestors() {
        if dir.join(NOTEBOOK_DIR).is_dir() || holds_git(dir) {
            return dir;
        }
    }
    start
}

/// Whether `start` or a directory above it holds `.git`, the directory of
/// a repository or the file that points a worktree at one.
#[must_use]
pub fn in_repository(start: &Path) -> bool {
    start.ancestors().any(holds_git)
}

fn holds_git(dir: &Path) -> bool {
    dir.join(".git").exists()
}

/// The user's own notebook root inside `home`: the notebook `--global`
/// names. `None` without a home, or with one that is not an absolute
/// path.
#[must_use]
pub fn user_root(home: Option<&Path>) -> Option<PathBuf> {
    home.filter(|home| home.is_absolute())
        .map(|home| home.join(NOTEBOOK_DIR))
}

/// The suffix on the temp file [`FsStorage::write`] renames from.
const TEMP_SUFFIX: &str = "tmp";

pub const NOTEBOOK_ENV: &str = "ANB_NOTEBOOK";

/// The notebook's directory in the project.
pub const NOTEBOOK_DIR: &str = ".agent-notebook";

pub struct FsStorage {
    root: PathBuf,
}

impl FsStorage {
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        FsStorage { root }
    }

    fn absolute(&self, path: &str) -> PathBuf {
        self.root.join(path)
    }

    /// A failure names the file as the filesystem knows it, root included:
    /// a seam path alone leaves the reader guessing which notebook it was.
    fn failed(&self, path: &str, error: &std::io::Error) -> StorageError {
        StorageError::Io {
            path: self.absolute(path).display().to_string(),
            detail: error.to_string(),
        }
    }

    /// The first directory of `path`, from the root down, that is a
    /// symlink. The filesystem follows a link anywhere in a path, so a check
    /// of the file alone would let a linked directory decide what is read
    /// and written.
    fn linked_directory<'p>(&self, path: &'p str) -> Option<&'p str> {
        path.match_indices('/')
            .map(|(end, _)| &path[..end])
            .find(|directory| is_symlink(&self.absolute(directory)))
    }

    fn ignore_private_directory(&self, path: &str) -> Result<(), StorageError> {
        let Some(directory) = private_directory(path) else {
            return Ok(());
        };
        let absolute = self.absolute(directory);
        if is_symlink(&absolute) {
            return Err(self.failed(directory, &symlink_refused()));
        }
        let ignore = format!("{directory}/.gitignore");
        match self.read(&ignore) {
            Ok(content) if matches!(content.as_str(), "*" | "*\n") => Ok(()),
            Ok(_) => Err(self.failed(
                &ignore,
                &std::io::Error::new(ErrorKind::InvalidInput, catalog::PRIVATE_IGNORE_FILE),
            )),
            Err(StorageError::NotFound { .. }) => self.write_atomically(&ignore, "*\n"),
            Err(error) => Err(error),
        }
    }

    fn write_atomically(&self, path: &str, content: &str) -> Result<(), StorageError> {
        if let Some(link) = self.linked_directory(path) {
            return Err(self.failed(
                link,
                &std::io::Error::new(ErrorKind::InvalidInput, catalog::SYMLINK_NOT_A_DIRECTORY),
            ));
        }
        let target = self.absolute(path);
        if is_symlink(&target) {
            return Err(self.failed(path, &symlink_refused()));
        }
        let directory = target.parent().expect("a joined path has a parent");
        if path.starts_with("local/") {
            create_local_directory(&self.root).map_err(|error| self.failed(path, &error))?;
        }
        create_directory_tree(directory).map_err(|error| self.failed(path, &error))?;
        let permissions = match fs::metadata(&target) {
            Ok(metadata) => Some(metadata.permissions()),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(self.failed(path, &error)),
        };
        let (mut pending, mut file) =
            Pending::create(&target).map_err(|error| self.failed(path, &error))?;
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)
                .map_err(|error| self.failed(path, &error))?;
        }
        file.write_all(content.as_bytes())
            .map_err(|error| self.failed(path, &error))?;
        file.sync_all().map_err(|error| self.failed(path, &error))?;
        fs::rename(&pending.path, &target).map_err(|error| self.failed(path, &error))?;
        pending.persisted = true;
        sync_directory(directory).map_err(|error| self.failed(path, &error))
    }
}

impl Storage for FsStorage {
    fn list(&self, dir: &str) -> Result<Vec<String>, StorageError> {
        if self.linked_directory(&format!("{dir}/")).is_some() {
            return Ok(Vec::new());
        }
        let entries = match fs::read_dir(self.absolute(dir)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(self.failed(dir, &error)),
        };
        let private = private_directory(&format!("{dir}/")).is_some();
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| self.failed(dir, &error))?;
            if private && is_symlink(&entry.path()) {
                return Err(StorageError::Io {
                    path: entry.path().display().to_string(),
                    detail: catalog::SYMLINK_NOT_PRIVATE.to_owned(),
                });
            }
            if !names_a_file(&entry) {
                continue;
            }
            // A name outside UTF-8 cannot be addressed through the seam's
            // string paths, so it cannot be a record's file.
            if let Some(name) = entry.file_name().to_str() {
                paths.push(format!("{dir}/{name}"));
            }
        }
        paths.sort();
        Ok(paths)
    }

    fn read(&self, path: &str) -> Result<String, StorageError> {
        let absolute = self.absolute(path);
        if self.linked_directory(path).is_some() || is_symlink(&absolute) {
            if private_directory(path).is_some() {
                return Err(self.failed(path, &symlink_refused()));
            }
            return Err(StorageError::NotFound {
                path: path.to_owned(),
            });
        }
        let bytes = match fs::read(&absolute) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(StorageError::NotFound {
                    path: path.to_owned(),
                });
            }
            Err(error) => return Err(self.failed(path, &error)),
        };
        String::from_utf8(bytes).map_err(|_| StorageError::NotUtf8 {
            path: path.to_owned(),
        })
    }

    fn write(&mut self, path: &str, content: &str) -> Result<(), StorageError> {
        self.ignore_private_directory(path)?;
        self.write_atomically(path, content)
    }

    fn remove(&mut self, path: &str) -> Result<(), StorageError> {
        if self.linked_directory(path).is_some() {
            return Err(StorageError::NotFound {
                path: path.to_owned(),
            });
        }
        match fs::remove_file(self.absolute(path)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Err(StorageError::NotFound {
                path: path.to_owned(),
            }),
            Err(error) => Err(self.failed(path, &error)),
        }
    }

    /// The filesystem answers this from the inode, so an id's existence
    /// costs a `stat` rather than the record it names.
    fn exists(&self, path: &str) -> Result<bool, StorageError> {
        if self.linked_directory(path).is_some() {
            return Ok(false);
        }
        match fs::symlink_metadata(self.absolute(path)) {
            Ok(found) => Ok(found.is_file()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(self.failed(path, &error)),
        }
    }
}

/// Whether the entry names a file to read. The kind usually arrives with
/// the listing, so on most platforms this costs nothing to ask.
fn names_a_file(entry: &fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|kind| kind.is_file())
}

fn private_directory(path: &str) -> Option<&str> {
    path.split_once('/')
        .map(|(directory, _)| directory)
        .filter(|directory| {
            directory.eq_ignore_ascii_case(".tmp")
                || Path::new(directory)
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("tmp"))
        })
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| found.is_symlink())
}

fn symlink_refused() -> std::io::Error {
    std::io::Error::new(ErrorKind::InvalidInput, catalog::SYMLINK_NOT_A_RECORD)
}

/// A temporary file owned by one write. Error unwinding removes it unless
/// the rename committed; abrupt process termination may leave an ignored sibling.
///
/// A new file uses the process umask; a replacement receives its target's
/// permissions before it becomes visible.
struct Pending {
    path: PathBuf,
    persisted: bool,
}

impl Pending {
    fn create(target: &Path) -> std::io::Result<(Pending, fs::File)> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = target.parent().unwrap_or(Path::new("."));
        let name = target.file_name().unwrap_or_default().to_string_lossy();
        loop {
            let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(
                ".{name}.{}.{sequence}.{TEMP_SUFFIX}",
                std::process::id()
            ));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    return Ok((
                        Pending {
                            path,
                            persisted: false,
                        },
                        file,
                    ));
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
    }
}

/// The notebook's directory for one machine, which git never tracks.
const LOCAL: &str = "local";

/// Creates `local/` in the notebook at `notebook` when it is missing,
/// with a `.gitignore` of `*`, so that git leaves everything under it
/// untracked even where the notebook's own `.gitignore` is missing. A
/// `.gitignore` already there is left as it is.
///
/// # Errors
/// The error of creating the directory or writing its `.gitignore`.
pub(crate) fn create_local_directory(notebook: &Path) -> std::io::Result<()> {
    let local = notebook.join(LOCAL);
    create_directory_tree(&local)?;
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(local.join(".gitignore"))
    {
        Ok(mut ignore) => {
            ignore.write_all(b"*\n")?;
            ignore.sync_all()?;
            sync_directory(&local)
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// Sync each new directory's entry before a later record write depends on it.
pub(crate) fn create_directory_tree(directory: &Path) -> std::io::Result<()> {
    let missing: Vec<&Path> = directory
        .ancestors()
        .filter(|path| !path.as_os_str().is_empty())
        .take_while(|path| !path.exists())
        .collect();
    fs::create_dir_all(directory)?;
    for created in missing.iter().rev() {
        sync_directory(
            created
                .parent()
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?;
    }
    Ok(())
}

#[cfg(unix)]
fn sync_directory(directory: &Path) -> std::io::Result<()> {
    fs::File::open(directory)?.sync_all()
}

#[cfg(not(unix))]
fn sync_directory(_directory: &Path) -> std::io::Result<()> {
    Ok(())
}

impl Drop for Pending {
    fn drop(&mut self) {
        if !self.persisted {
            let _ = fs::remove_file(&self.path);
        }
    }
}
