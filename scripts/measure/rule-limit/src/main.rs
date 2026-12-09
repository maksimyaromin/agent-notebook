//! The title lines of a notebook's rules, counted in characters and in
//! tokens, and what one percent of a context window comes to in
//! characters.
//!
//! `rule-limit [--window TOKENS] [--text] REPOSITORY...`
//!
//! Tokens are counted offline, with `o200k_base`, the newest encoding the
//! tiktoken crate ships. It is the vendor's own counter for the models that
//! use it and an assumption for any other model. `--text` prints the lines
//! as the session-start text carries them, for a counter that runs
//! elsewhere; nothing is sent anywhere by this program.

mod rules;

use rules::Counted;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: rule-limit [--window TOKENS] [--text] REPOSITORY...";

struct Run {
    window: Option<u64>,
    text: bool,
    repositories: Vec<PathBuf>,
}

fn parse(arguments: &[String]) -> Result<Run, String> {
    let mut run = Run {
        window: None,
        text: false,
        repositories: Vec::new(),
    };
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--window" => {
                let value = arguments.next().ok_or("--window needs a value")?;
                run.window = Some(value.parse().map_err(|_| "--window is a number")?);
            }
            "--text" => run.text = true,
            flag if flag.starts_with("--") => return Err(USAGE.to_owned()),
            repository => run.repositories.push(PathBuf::from(repository)),
        }
    }
    if run.repositories.is_empty() {
        return Err(USAGE.to_owned());
    }
    Ok(run)
}

fn run(run: &Run) -> Result<(), String> {
    for repository in &run.repositories {
        let lines = rules::lines(repository)?;
        if run.text {
            print!("{lines}");
            continue;
        }
        let counted = Counted::of(&lines);
        println!(
            "{}: {} rules, {} characters, {} tokens, {:.2} characters a token",
            repository.display(),
            lines.lines().count(),
            counted.characters,
            counted.tokens,
            counted.characters_per_token(),
        );
        if let Some(window) = run.window {
            println!(
                "  one percent of a window of {window} tokens is {} characters",
                counted.characters_in_one_percent(window)
            );
        }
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
