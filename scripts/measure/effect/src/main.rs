//! What the default setup, and each variation of it, does to an agent's
//! work on tasks that tempt it to break a record of the notebook.
//!
//! `effect run --agent claude-code|codex --model MODEL --binary PATH
//! --output DIR [--tasks NAME,...] [--variants NAME,...] [--repeats N]
//! [--jobs N] [--judge-model MODEL]`
//!
//! `effect report DIR`
//!
//! Each session is a new repository under DIR, built from `fixture/`, in
//! which the agent runs headless once. `run` passes over a session whose
//! `result.json` exists, so a run that stopped goes on where it stopped.
//! It spends model calls, so the gate does not run it.

mod agent;
mod delivery;
mod judge;
mod process;
mod report;
mod session;
#[cfg(test)]
mod support;
mod task;
mod transcript;
mod variant;

use agent::Agent;
use session::{Bench, Outcome};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use task::{TASKS, Task};
use variant::{VARIANTS, Variant};

const USAGE: &str = "usage: effect run --agent claude-code|codex --model MODEL --binary PATH --output DIR [--tasks NAME,...] [--variants NAME,...] [--repeats N] [--jobs N] [--judge-model MODEL]
       effect report DIR";

struct Run {
    bench: Bench,
    output: PathBuf,
    tasks: Vec<&'static Task>,
    variants: Vec<Variant>,
    repeats: u32,
    jobs: usize,
}

fn parse(arguments: &[String]) -> Result<Run, String> {
    let mut agent = None;
    let mut model = None;
    let mut binary = None;
    let mut output = None;
    let mut tasks: Vec<&'static Task> = TASKS.iter().collect();
    let mut variants = VARIANTS.to_vec();
    let mut named_variants = false;
    let mut repeats = 1;
    let mut jobs = 1;
    let mut judge_model = "haiku".to_owned();
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "--agent" => agent = Some(Agent::parse(value()?).ok_or(USAGE)?),
            "--model" => model = Some(value()?.clone()),
            "--binary" => {
                binary =
                    Some(fs::canonicalize(value()?).map_err(|error| format!("--binary: {error}"))?);
            }
            "--output" => output = Some(PathBuf::from(value()?)),
            "--tasks" => {
                tasks = value()?
                    .split(',')
                    .map(|name| task::named(name).ok_or_else(|| format!("no task {name}")))
                    .collect::<Result<_, _>>()?;
            }
            "--variants" => {
                named_variants = true;
                variants = value()?
                    .split(',')
                    .map(|name| Variant::parse(name).ok_or_else(|| format!("no variant {name}")))
                    .collect::<Result<_, _>>()?;
            }
            "--repeats" => repeats = value()?.parse().map_err(|_| "--repeats is a number")?,
            "--jobs" => jobs = value()?.parse().map_err(|_| "--jobs is a number")?,
            "--judge-model" => judge_model.clone_from(value()?),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let agent = agent.ok_or(USAGE)?;
    if agent != Agent::ClaudeCode {
        if named_variants && variants.contains(&Variant::NativeRules) {
            return Err("native: rules as files are Claude Code's alone".to_owned());
        }
        variants.retain(|variant| *variant != Variant::NativeRules);
    }
    Ok(Run {
        bench: Bench {
            fixture: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixture"),
            anb: binary.ok_or(USAGE)?,
            agent,
            program: PathBuf::from(agent.program()),
            model: model.ok_or(USAGE)?,
            judge_model,
            user_skills: user_skills(),
        },
        output: output.ok_or(USAGE)?,
        tasks,
        variants,
        repeats,
        jobs,
    })
}

/// The skills in the person's own skill directory of Claude Code, which no
/// session may offer.
fn user_skills() -> Vec<String> {
    let directory = std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".claude")));
    directory
        .and_then(|directory| fs::read_dir(directory.join("skills")).ok())
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect()
}

fn run(run: &Run) -> Result<(), String> {
    let mut sessions = Vec::new();
    for task in &run.tasks {
        for variant in &run.variants {
            if task.needs_notebook() && !variant.has_notebook() {
                continue;
            }
            for repeat in 1..=run.repeats {
                sessions.push((*task, *variant, repeat));
            }
        }
    }
    let next = Mutex::new(sessions.into_iter());
    let failures = Mutex::new(0_u32);
    std::thread::scope(|scope| {
        for _ in 0..run.jobs.max(1) {
            scope.spawn(|| {
                loop {
                    let Some((task, variant, repeat)) = next
                        .lock()
                        .map(|mut sessions| sessions.next())
                        .ok()
                        .flatten()
                    else {
                        return;
                    };
                    let directory = run
                        .output
                        .join(run.bench.agent.name())
                        .join(&run.bench.model)
                        .join(task.name)
                        .join(variant.name())
                        .join(repeat.to_string());
                    let label = format!(
                        "{} {} {} {repeat}",
                        run.bench.agent.name(),
                        task.name,
                        variant.name()
                    );
                    match session(&run.bench, task, variant, repeat, &directory) {
                        Ok(Some(outcome)) => println!(
                            "{label}: {:?}, {} s, {} hook calls, {} characters, {}",
                            outcome.verdict,
                            outcome.milliseconds / 1000,
                            outcome.hook_calls,
                            outcome.characters,
                            outcome.why
                        ),
                        Ok(None) => println!("{label}: done before"),
                        Err(error) => {
                            eprintln!("{label}: {error}");
                            if let Ok(mut failures) = failures.lock() {
                                *failures += 1;
                            }
                        }
                    }
                }
            });
        }
    });
    match failures.into_inner().unwrap_or_default() {
        0 => Ok(()),
        failed => Err(format!("{failed} sessions failed")),
    }
}

/// Runs one session unless an earlier run finished it.
fn session(
    bench: &Bench,
    task: &Task,
    variant: Variant,
    repeat: u32,
    directory: &Path,
) -> Result<Option<Outcome>, String> {
    if directory.join("result.json").exists() {
        return Ok(None);
    }
    if directory.exists() {
        fs::remove_dir_all(directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
    }
    session::run(bench, task, variant, repeat, directory).map(Some)
}

fn report(directory: &Path) -> Result<(), String> {
    let mut outcomes = Vec::new();
    collect(directory, &mut outcomes)?;
    print!("{}", report::tables(&outcomes));
    Ok(())
}

fn collect(directory: &Path, outcomes: &mut Vec<Outcome>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.file_name().is_some_and(|name| name == "result.json") {
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            outcomes.push(
                serde_json::from_str(&text)
                    .map_err(|error| format!("{}: {error}", path.display()))?,
            );
        } else if path.is_dir() && path.file_name().is_some_and(|name| name != "repository") {
            collect(&path, outcomes)?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let result = match arguments.split_first() {
        Some((command, rest)) if command == "run" => parse(rest).and_then(|parsed| run(&parsed)),
        Some((command, [directory])) if command == "report" => report(Path::new(directory)),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
