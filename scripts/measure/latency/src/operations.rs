//! What is timed, and on what: the commands the hooks and the gate run,
//! and the three questions the check puts to git.

use crate::distribution::Distribution;
use crate::target::Probe;
use crate::timing::{repeat, run_command, time};
use anb::git::GitHistory;
use anb_core::history::History;
use std::path::Path;

pub struct Setup<'a> {
    pub binary: &'a Path,
    pub clean: &'a Path,
    pub failing: &'a Path,
    pub probe: &'a Probe,
    pub home: &'a Path,
    pub runs: usize,
}

pub fn measure(setup: &Setup) -> Result<Vec<(String, Distribution)>, String> {
    let command = |name: &str, dir: &Path, args: &[&str], expected: i32| {
        let timings = repeat(setup.runs, || {
            run_command(setup.binary, args, dir, setup.home, expected)
        })?;
        Ok::<_, String>((name.to_owned(), shape(&timings)?))
    };
    let probe = setup.probe;
    let clean = setup.clean;
    let mut rows = vec![
        command("check, clean", clean, &["check"], 0)?,
        command("check, failing", setup.failing, &["check"], 1)?,
        command("context, session start", clean, &["context"], 0)?,
        command(
            "context, first touch of a file",
            clean,
            &["context", &probe.bound],
            0,
        )?,
        command(
            "context, prompt",
            clean,
            &["context", "--prompt", &probe.title],
            0,
        )?,
    ];
    let history = GitHistory::open(clean).ok_or("the repository has no usable history")?;
    let git = |name: &str, ask: &dyn Fn() -> usize| {
        let timings = repeat(setup.runs, || Ok(time(ask)))?;
        Ok::<_, String>((name.to_owned(), shape(&timings)?))
    };
    rows.push(git("git, last commit of a path", &|| {
        usize::from(history.last_commit(&probe.bound).is_some())
    })?);
    rows.push(git("git, commits since a commit", &|| {
        history.commits_since(&probe.bound, &probe.since).len()
    })?);
    rows.push(git("git, removal of a path", &|| {
        usize::from(history.removal(&probe.deleted).is_some())
    })?);
    Ok(rows)
}

fn shape(timings: &[std::time::Duration]) -> Result<Distribution, String> {
    Distribution::of(timings).ok_or_else(|| "no runs".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{synthetic, target};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    /// A program that answers like `anb` on a notebook: the check fails in
    /// a directory called `failing` and passes elsewhere.
    fn stand_in(directory: &Path) -> std::path::PathBuf {
        let program = directory.join("anb");
        fs::write(
            &program,
            "#!/bin/sh\nif [ \"$1\" = check ] && [ \"$(basename \"$PWD\")\" = failing ]; then exit 1; fi\nexit 0\n",
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        program
    }

    #[test]
    fn every_operation_is_run_the_asked_number_of_times_in_the_reported_order() {
        let scratch = tempfile::tempdir().unwrap();
        let clean = scratch.path().join("clean");
        let failing = scratch.path().join("failing");
        synthetic::generate(&clean, 100).unwrap();
        target::copy(&clean, &failing).unwrap();
        let probe = Probe::read(&clean).unwrap();
        let rows = measure(&Setup {
            binary: &stand_in(scratch.path()),
            clean: &clean,
            failing: &failing,
            probe: &probe,
            home: scratch.path(),
            runs: 3,
        })
        .unwrap();
        let names: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "check, clean",
                "check, failing",
                "context, session start",
                "context, first touch of a file",
                "context, prompt",
                "git, last commit of a path",
                "git, commits since a commit",
                "git, removal of a path",
            ]
        );
        assert!(rows.iter().all(|(_, shape)| shape.runs == 3));
    }
}
