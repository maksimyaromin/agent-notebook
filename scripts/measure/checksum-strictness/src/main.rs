//! How often the checksum of a range of lines reports a change that is
//! whitespace only.
//!
//! `checksum-strictness <repo> <dir> <start> [--end REV] [--commits N]
//! [--band MIN-MAX] [--cases N] [--mask] [--lengths]`
//!
//! The ranges are the blocks of the text files of `dir` at `start`. The
//! program follows each range through the first-parent commits that touch
//! `dir` between `start` and `end`, checks it as a binding is checked (the
//! checksum at the mapped place, then a search of the file for the same
//! window), and for each `modified` decides from the two texts whether only
//! whitespace differs. It only reads the repository.

mod blocks;
mod classify;
mod diff;
mod git;
mod lines;
mod report;
mod track;

use std::path::PathBuf;
use std::process::ExitCode;

fn parse(arguments: &[String]) -> Result<track::Run, String> {
    let usage = "usage: checksum-strictness <repo> <dir> <start> [--end REV] [--commits N] [--band MIN-MAX] [--cases N] [--mask] [--lengths]";
    let [repo, dir, start, rest @ ..] = arguments else {
        return Err(usage.to_owned());
    };
    let mut parsed = track::Run {
        repo: PathBuf::from(repo),
        dir: dir.clone(),
        start: start.clone(),
        end: "HEAD".to_owned(),
        commits: None,
        band: None,
        cases: 0,
        mask: false,
        lengths: false,
    };
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        let mut value = || rest.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--end" => parsed.end.clone_from(value()?),
            "--commits" => {
                parsed.commits = Some(value()?.parse().map_err(|_| "--commits is a number")?);
            }
            "--band" => parsed.band = Some(band(value()?)?),
            "--cases" => parsed.cases = value()?.parse().map_err(|_| "--cases is a number")?,
            "--mask" => parsed.mask = true,
            "--lengths" => parsed.lengths = true,
            _ => return Err(usage.to_owned()),
        }
    }
    Ok(parsed)
}

fn band(text: &str) -> Result<(usize, usize), String> {
    let bad = || "--band is MIN-MAX, two numbers".to_owned();
    let (min, max) = text.split_once('-').ok_or_else(bad)?;
    Ok((
        min.parse().map_err(|_| bad())?,
        max.parse().map_err(|_| bad())?,
    ))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let result = parse(&arguments).and_then(|run| track::measure(&run));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
