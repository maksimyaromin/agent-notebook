//! Running git and anb in a session's repository.

use std::ffi::OsStr;
use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// Git as the bench runs it: with no configuration of this machine's user
/// or system, so that a template, a hook or a signing key of the person who
/// runs the bench never enters a session's repository.
pub fn git(repository: &Path, home: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .current_dir(repository)
        .env("GIT_CONFIG_GLOBAL", home.join(".gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1");
    command
}

/// The anb under test, with the session's own home directory, so that the
/// global notebook of the person who runs the bench never reaches a
/// session.
pub fn anb(binary: &Path, repository: &Path, home: &Path) -> Command {
    let mut command = Command::new(binary);
    command.current_dir(repository).env("HOME", home);
    command
}

/// Runs `command` with its standard output and error in the file
/// `output`, and kills it at `deadline`. Returns its exit status, or
/// `None` when it was killed.
///
/// # Errors
/// It cannot start, or the file cannot be created.
pub fn run_until(
    mut command: Command,
    output: &Path,
    deadline: Duration,
) -> Result<Option<ExitStatus>, String> {
    let file = File::create(output).map_err(|error| format!("{}: {error}", output.display()))?;
    let error = file.try_clone().map_err(|error| error.to_string())?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(file)
        .stderr(error)
        .spawn()
        .map_err(|error| format!("{}: {error}", command.get_program().display()))?;
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Ok(Some(status));
        }
        if started.elapsed() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Runs `command` to its end.
///
/// # Errors
/// It cannot start, or it exits with a failure; the error holds what it
/// printed.
pub fn run<I, S>(mut command: Command, arguments: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = command
        .args(arguments)
        .output()
        .map_err(|error| format!("{}: {error}", command.get_program().display()))?;
    if !output.status.success() {
        return Err(format!(
            "{} {:?} failed: {}{}",
            command.get_program().display(),
            command.get_args().collect::<Vec<_>>(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
