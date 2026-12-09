//! One timed run of an operation, and the runs of it.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long `program` takes to run `args` in `dir`, from the start of the
/// process to its end, with its output thrown away. `home` is the home
/// directory it sees, so that the machine's own settings and notebooks do
/// not enter the timing.
///
/// # Errors
/// The program not starting, or ending with another exit code than
/// `expected`: a timing of a command that did something else is no timing.
pub fn run_command(
    program: &Path,
    args: &[&str],
    dir: &Path,
    home: &Path,
    expected: i32,
) -> Result<Duration, String> {
    run_with_input(program, args, &[], dir, home, expected)
}

/// [`run_command`] with `input` on the program's standard input, written
/// whole before the program's end is awaited. The variables through which
/// an agent's session reaches the program are removed, so that a hook run
/// from inside a session writes nothing into it.
///
/// # Errors
/// Those of [`run_command`].
pub fn run_with_input(
    program: &Path,
    args: &[&str],
    input: &[u8],
    dir: &Path,
    home: &Path,
    expected: i32,
) -> Result<Duration, String> {
    let started = Instant::now();
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("HOME", home)
        .env_remove("CLAUDE_ENV_FILE")
        .env_remove("ANB_SESSION")
        .env_remove("ANB_AGENT")
        .env_remove("ANB_NOTEBOOK")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("{}: {error}", program.display()))?;
    if let Some(mut stdin) = child.stdin.take() {
        // A program that ends without reading its input closes the pipe;
        // its exit code still decides the run.
        let _ = stdin.write_all(input);
    }
    let status = child
        .wait()
        .map_err(|error| format!("{}: {error}", program.display()))?;
    let elapsed = started.elapsed();
    if status.code() == Some(expected) {
        Ok(elapsed)
    } else {
        Err(format!(
            "{} {}: ended with {status}, not {expected}",
            program.display(),
            args.join(" ")
        ))
    }
}

pub fn time<T>(work: impl FnOnce() -> T) -> Duration {
    let started = Instant::now();
    std::hint::black_box(work());
    started.elapsed()
}

pub fn repeat(
    runs: usize,
    mut once: impl FnMut() -> Result<Duration, String>,
) -> Result<Vec<Duration>, String> {
    (0..runs).map(|_| once()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str, expected: i32) -> Result<Duration, String> {
        let here = std::env::current_dir().unwrap();
        run_command(Path::new("sh"), &["-c", script], &here, &here, expected)
    }

    #[test]
    fn a_command_is_timed_from_its_start_to_its_end() {
        let elapsed = shell("sleep 0.2", 0).unwrap();
        assert!(elapsed >= Duration::from_millis(200), "{elapsed:?}");
        assert!(elapsed < Duration::from_millis(1000), "{elapsed:?}");
    }

    #[test]
    fn a_command_that_ends_with_another_exit_code_is_an_error() {
        assert!(shell("exit 1", 0).is_err());
        assert!(shell("exit 1", 1).is_ok());
    }

    #[test]
    fn the_command_sees_the_home_it_is_given() {
        let here = std::env::current_dir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let script = format!("test \"$HOME\" = {}", home.path().display());
        run_command(Path::new("sh"), &["-c", &script], &here, home.path(), 0).unwrap();
    }

    #[test]
    fn the_command_reads_the_input_it_is_given() {
        let here = std::env::current_dir().unwrap();
        let script = "test \"$(cat)\" = '{\"hook_event_name\":\"SessionStart\"}'";
        run_with_input(
            Path::new("sh"),
            &["-c", script],
            br#"{"hook_event_name":"SessionStart"}"#,
            &here,
            &here,
            0,
        )
        .unwrap();
    }

    #[test]
    fn a_number_of_runs_gives_that_many_timings() {
        let mut calls = 0;
        let timings = repeat(7, || {
            calls += 1;
            Ok(Duration::from_millis(calls))
        })
        .unwrap();
        assert_eq!(timings.len(), 7);
        assert_eq!(timings[6], Duration::from_millis(7));
    }

    #[test]
    fn the_first_failing_run_ends_the_runs() {
        let mut calls = 0;
        let result = repeat(7, || {
            calls += 1;
            if calls == 3 {
                Err("broke".to_owned())
            } else {
                Ok(Duration::ZERO)
            }
        });
        assert_eq!(result, Err("broke".to_owned()));
        assert_eq!(calls, 3);
    }
}
