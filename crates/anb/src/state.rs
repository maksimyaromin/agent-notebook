//! What one working tree keeps under the notebook's `local/state/`: the
//! lock every writing command takes, the current task of the working tree,
//! and one file for each session.

use crate::fs_storage::{create_directory_tree, create_local_directory};
use anb_core::context::CurrentTask;
use anb_core::notebook::Notebook;
use anb_core::record::{Name, Type};
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const STATE: &str = "local/state";

/// Creates `state`, a directory under `local/state/` of the notebook at
/// `notebook`, with `local/` and its `.gitignore` when they are missing.
fn create_state_directory(notebook: &Path, state: &Path) -> io::Result<()> {
    create_local_directory(notebook)?;
    create_directory_tree(state)
}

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
    create_state_directory(notebook, &directory)?;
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

/// The current task: the open task the file of `session` names, else the
/// one `local/state/task` names while its branch is checked out, else the
/// one open task that names the checked-out `branch`. `branch` is
/// `None` on a detached head or without git.
#[must_use]
pub fn current_task(
    directory: &Path,
    notebook: &Notebook,
    session: Option<&str>,
    branch: Option<&str>,
) -> CurrentTask {
    let open = |name: Option<String>| {
        let name = Name::parse(name?.trim()).ok()?;
        notebook
            .find(&name)
            .filter(|file| !file.place.is_archive() && file.record_type == Type::Task)
            .map(|_| name)
    };
    let of_session = session
        .and_then(|session| session_file(directory, session))
        .and_then(|file| fs::read_to_string(file).ok())
        .and_then(|text| open(text.lines().next().map(str::to_owned)));
    if let Some(task) = of_session.or_else(|| open(working_tree_task(directory, branch))) {
        return CurrentTask::One(task);
    }
    let Some(branch) = branch else {
        return CurrentTask::None;
    };
    let mut tasks: Vec<Name> = notebook
        .tasks_on_branch(branch)
        .into_iter()
        .map(|file| file.record.name().clone())
        .collect();
    match tasks.len() {
        0 => CurrentTask::None,
        1 => CurrentTask::One(tasks.remove(0)),
        _ => CurrentTask::Several {
            branch: branch.to_owned(),
            tasks,
        },
    }
}

/// The task `local/state/task` names on its first line, while the branch
/// on its second line, when it names one, is `branch`.
fn working_tree_task(directory: &Path, branch: Option<&str>) -> Option<String> {
    let text = fs::read_to_string(directory.join(STATE).join("task")).ok()?;
    let mut lines = text.lines().map(str::trim);
    let task = lines.next().filter(|task| !task.is_empty())?;
    match lines.next().filter(|recorded| !recorded.is_empty()) {
        Some(recorded) if Some(recorded) != branch => None,
        _ => Some(task.to_owned()),
    }
}

/// Records `task` as the current task of the working tree, with the
/// checked-out `branch`, and of `session` when there is one. The lines
/// of a session's file after the first are kept.
///
/// # Errors
/// The error of creating or writing a file under `local/state/`.
pub fn set_current_task(
    directory: &Path,
    task: &str,
    session: Option<&str>,
    branch: Option<&str>,
) -> io::Result<()> {
    let state = directory.join(STATE);
    create_state_directory(directory, &state)?;
    fs::write(
        state.join("task"),
        format!("{task}\n{}\n", branch.unwrap_or_default()),
    )?;
    let Some(file) = session.and_then(|session| session_file(directory, session)) else {
        return Ok(());
    };
    create_state_directory(directory, &state.join("sessions"))?;
    let rest = fs::read_to_string(&file)
        .ok()
        .and_then(|text| text.split_once('\n').map(|(_, rest)| rest.to_owned()))
        .unwrap_or_default();
    fs::write(file, format!("{task}\n{rest}"))
}

/// Ends `task` as a current task: removes `local/state/task` when it
/// names `task`, and empties the first line of each session's file that
/// names it.
///
/// # Errors
/// The error of reading, writing or removing a file under `local/state/`.
pub fn clear_current_task(directory: &Path, task: &str) -> io::Result<()> {
    let state = directory.join(STATE);
    let names_task = |text: &str| text.lines().next().map(str::trim) == Some(task);
    let working_tree = state.join("task");
    if fs::read_to_string(&working_tree).is_ok_and(|text| names_task(&text)) {
        fs::remove_file(working_tree)?;
    }
    let Ok(sessions) = fs::read_dir(state.join("sessions")) else {
        return Ok(());
    };
    for session in sessions {
        let file = session?.path();
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        if names_task(&text) {
            let rest = text.split_once('\n').map_or("", |(_, rest)| rest);
            fs::write(&file, format!("\n{rest}"))?;
        }
    }
    Ok(())
}

/// The records `session` has received: the names on the lines of its
/// file after the first, which names its current task.
#[must_use]
pub fn delivered(directory: &Path, session: &str) -> BTreeSet<Name> {
    session_file(directory, session)
        .and_then(|file| fs::read_to_string(file).ok())
        .map(|text| {
            text.lines()
                .skip(1)
                .filter_map(|line| Name::parse(line.trim()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Adds `names` to the records `session` has received. A file created
/// here starts with an empty line: the session has no current task of its
/// own.
///
/// # Errors
/// The error of creating or appending to the session's file.
pub fn remember_delivered(directory: &Path, session: &str, names: &[Name]) -> io::Result<()> {
    let Some(file) = session_file(directory, session) else {
        return Ok(());
    };
    if names.is_empty() {
        return Ok(());
    }
    create_state_directory(directory, &directory.join(STATE).join("sessions"))?;
    match OpenOptions::new().write(true).create_new(true).open(&file) {
        Ok(mut created) => created.write_all(b"\n")?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let mut lines = String::new();
    for name in names {
        lines.push_str(name.as_str());
        lines.push('\n');
    }
    OpenOptions::new()
        .append(true)
        .open(file)?
        .write_all(lines.as_bytes())
}

/// Forgets the records `session` has received, and keeps its current
/// task.
///
/// # Errors
/// The error of reading or writing the session's file.
pub fn forget_delivered(directory: &Path, session: &str) -> io::Result<()> {
    let Some(file) = session_file(directory, session) else {
        return Ok(());
    };
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let task = text.lines().next().unwrap_or_default();
    fs::write(file, format!("{task}\n"))
}

/// Removes the files of sessions that have not changed for `days` days. A
/// file that cannot be read or removed is left.
pub fn remove_old_sessions(directory: &Path, days: u32) {
    let kept = Duration::from_hours(u64::from(days) * 24);
    let Ok(sessions) = fs::read_dir(directory.join(STATE).join("sessions")) else {
        return;
    };
    let now = SystemTime::now();
    for session in sessions.flatten() {
        let old = session
            .metadata()
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| now.duration_since(modified).unwrap_or_default() > kept);
        if old {
            let _ = fs::remove_file(session.path());
        }
    }
}

/// The file of the session `session`. An id that is not one plain file
/// name names no file, so that no id reaches outside `sessions/`.
fn session_file(directory: &Path, session: &str) -> Option<PathBuf> {
    let plain = !session.is_empty()
        && session != "."
        && session != ".."
        && !session.contains(['/', '\\'])
        && !session.chars().any(char::is_control);
    plain.then(|| directory.join(STATE).join("sessions").join(session))
}
