//! What one working tree keeps under the notebook's `local/state/`: the
//! lock every writing command takes, and the current task.

use crate::fs_storage::create_directory_tree;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

const STATE: &str = "local/state";

/// The operating system's lock on the notebook, released when this value
/// drops or the process exits, so no wait outlives a writer that crashed.
pub struct Lock {
    _file: File,
}

/// Takes the lock of the notebook in `notebook`, waiting for as long as
/// another writer holds it; `waiting` is called once before a wait.
///
/// # Errors
/// The error of creating, opening or locking the lock's file.
pub fn lock(notebook: &Path, waiting: impl FnOnce()) -> io::Result<Lock> {
    let directory = notebook.join(STATE);
    create_directory_tree(&directory)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join("lock"))?;
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            waiting();
            file.lock()?;
        }
        Err(TryLockError::Error(error)) => return Err(error),
    }
    Ok(Lock { _file: file })
}

/// The name of the working tree's current task: the first line of
/// `local/state/task`, while the branch on its second line, when it names
/// one, is the branch checked out.
#[must_use]
pub fn current_task(notebook: &Path, branch: Option<&str>) -> Option<String> {
    let text = fs::read_to_string(notebook.join(STATE).join("task")).ok()?;
    let mut lines = text.lines().map(str::trim);
    let task = lines.next().filter(|task| !task.is_empty())?;
    match lines.next().filter(|recorded| !recorded.is_empty()) {
        Some(recorded) if Some(recorded) != branch => None,
        _ => Some(task.to_owned()),
    }
}
