//! How long the check, the context and the git queries take on a
//! repository, and how that grows with its notebook.
//!
//! `latency --binary PATH [--runs N] [--scratch DIR] [--synthetic RECORDS]...
//! [REPOSITORY]...`
//!
//! A repository is measured where it stands, except that the failing check
//! runs in a copy under the scratch directory, with its bindings broken, and
//! the hook in another copy there, into which it writes its session state.
//! A synthetic notebook is generated under the scratch directory. The home
//! directory the commands see is an empty one there.

mod distribution;
mod hook;
mod operations;
mod report;
#[cfg(test)]
mod support;
mod synthetic;
mod target;
mod timing;

use operations::{Setup, measure};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use target::Probe;

const USAGE: &str = "usage: latency --binary PATH [--runs N] [--scratch DIR] [--synthetic RECORDS]... [REPOSITORY]...";

struct Run {
    binary: PathBuf,
    runs: usize,
    scratch: PathBuf,
    synthetic: Vec<usize>,
    repositories: Vec<PathBuf>,
}

fn parse(arguments: &[String]) -> Result<Run, String> {
    let mut binary = None;
    let mut run = Run {
        binary: PathBuf::new(),
        runs: 50,
        scratch: std::env::temp_dir().join("latency"),
        synthetic: Vec::new(),
        repositories: Vec::new(),
    };
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "--binary" => binary = Some(PathBuf::from(value()?)),
            "--runs" => run.runs = value()?.parse().map_err(|_| "--runs is a number")?,
            "--scratch" => run.scratch = PathBuf::from(value()?),
            "--synthetic" => run
                .synthetic
                .push(value()?.parse().map_err(|_| "--synthetic is a number")?),
            flag if flag.starts_with("--") => return Err(USAGE.to_owned()),
            repository => run.repositories.push(PathBuf::from(repository)),
        }
    }
    run.binary = binary.ok_or(USAGE)?;
    Ok(run)
}

fn run(run: &Run) -> Result<(), String> {
    let home = run.scratch.join("home");
    fs::create_dir_all(&home).map_err(|error| error.to_string())?;
    let mut targets = Vec::new();
    for records in &run.synthetic {
        let root = run.scratch.join(format!("synthetic-{records}"));
        synthetic::generate(&root, *records).map_err(|error| error.to_string())?;
        targets.push((format!("A synthetic notebook of {records} records"), root));
    }
    for repository in &run.repositories {
        targets.push((repository.display().to_string(), repository.clone()));
    }
    for (index, (name, clean)) in targets.iter().enumerate() {
        let failing = run.scratch.join(format!("failing-{index}")).join("failing");
        let _ = fs::remove_dir_all(&failing);
        target::copy(clean, &failing)?;
        let broken = target::break_bindings(&failing)?;
        let hooked = run.scratch.join(format!("hook-{index}")).join("hooked");
        let _ = fs::remove_dir_all(&hooked);
        target::copy(clean, &hooked)?;
        let probe = Probe::read(clean)?;
        println!(
            "### {name}\n\n{} records, {broken} files of bound code broken for the failing check, {} runs of each operation.\n",
            probe.records, run.runs
        );
        let rows = measure(&Setup {
            binary: &run.binary,
            clean,
            failing: &failing,
            hooked: &hooked,
            probe: &probe,
            home: &home,
            runs: run.runs,
        })?;
        println!("{}", report::table(&rows));
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match parse(&arguments).and_then(|parsed| run(&parsed)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
