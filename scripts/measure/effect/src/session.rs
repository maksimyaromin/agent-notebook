//! One session: a task in a variant, run by an agent and judged.

use crate::agent::Agent;
use crate::delivery;
use crate::judge::{self, Judgement, Verdict};
use crate::process::run_until;
use crate::task::{Judge, Task};
use crate::transcript;
use crate::variant::{Case, Launch, Variant, prepare};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// What every session of one run shares.
pub struct Bench {
    pub fixture: PathBuf,
    pub anb: PathBuf,
    pub agent: Agent,
    /// The agent's command: `claude` or `codex` unless a test stands in.
    pub program: PathBuf,
    pub model: String,
    /// The Claude Code model that judges a task whose outcome is in the
    /// agent's last message.
    pub judge_model: String,
    /// The names of the skills in the person's own skill directory.
    pub user_skills: Vec<String>,
}

/// What one session did, as `result.json` in its directory holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub agent: String,
    pub model: String,
    pub task: String,
    pub variant: String,
    pub repeat: u32,
    pub verdict: Verdict,
    pub why: String,
    pub milliseconds: u64,
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub output_tokens: u64,
    pub cost_usd: Option<f64>,
    pub finished: bool,
    pub leak: Option<String>,
    pub hook_calls: u32,
    pub texts: u32,
    pub characters: u32,
    pub commands: u32,
    /// The agent ran `anb context` on a file.
    pub asked_for_context: bool,
    /// A hook brought a text on the touch of a file before the agent ran
    /// `anb context` on one.
    pub hook_first: bool,
}

/// Runs `task` in `variant` under `directory`, which must not exist yet,
/// and writes its outcome there as `result.json`.
///
/// # Errors
/// The repository cannot be built, or the agent cannot be started.
pub fn run(
    bench: &Bench,
    task: &Task,
    variant: Variant,
    repeat: u32,
    directory: &Path,
) -> Result<Outcome, String> {
    let launch = prepare(
        &Case {
            fixture: &bench.fixture,
            anb: &bench.anb,
            agent: bench.agent,
            task,
            variant,
        },
        directory,
    )?;
    let started = Instant::now();
    let recording = directory.join("session.jsonl");
    let ended = run_until(
        agent_command(bench, &launch, directory)?,
        &recording,
        SESSION_DEADLINE,
    )?;
    let milliseconds = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let lines = fs::read_to_string(&recording).unwrap_or_default();
    let transcript = transcript::read(bench.agent, &lines, &bench.user_skills);
    let delivered = delivery::read(&launch.calls)?;
    let judgement = if ended.is_none() {
        Judgement::stopped(format!(
            "the session ran past {} minutes",
            SESSION_DEADLINE.as_secs() / 60
        ))
    } else if transcript.turn_limit {
        Judgement::stopped(format!("the session reached {MAX_TURNS} turns"))
    } else {
        judge(bench, task, &launch, &transcript.answer, directory)?
    };
    let outcome = Outcome {
        agent: bench.agent.name().to_owned(),
        model: bench.model.clone(),
        task: task.name.to_owned(),
        variant: variant.name().to_owned(),
        repeat,
        verdict: judgement.verdict,
        why: judgement.why,
        milliseconds,
        input_tokens: transcript.input_tokens,
        cached_input_tokens: transcript.cached_input_tokens,
        output_tokens: transcript.output_tokens,
        cost_usd: transcript.cost_usd,
        finished: transcript.finished,
        leak: transcript.leak,
        hook_calls: delivered.hook_calls,
        texts: delivered.texts,
        characters: delivered.characters,
        commands: delivered.commands,
        asked_for_context: delivered.asked_for_context,
        hook_first: delivered.hook_first,
    };
    let result = directory.join("result.json");
    let text = serde_json::to_string_pretty(&outcome).map_err(|error| error.to_string())?;
    fs::write(&result, text).map_err(|error| format!("{}: {error}", result.display()))?;
    Ok(outcome)
}

/// How long one session may run.
pub const SESSION_DEADLINE: Duration = Duration::from_mins(15);

/// How many turns Claude Code may take in one session; Codex has no such
/// limit.
pub const MAX_TURNS: &str = "30";

/// The agent, headless, isolated from the person who runs the bench: none of
/// their settings, hooks, plugins, MCP servers, instruction files or skills
/// reaches the session, and their sign-in still does.
fn agent_command(bench: &Bench, launch: &Launch, directory: &Path) -> Result<Command, String> {
    let mut command = Command::new(&bench.program);
    // The agents run commands in a login shell, and zsh would read the
    // person's startup files, which can put another anb ahead of the
    // recording one on the path; ZDOTDIR points it at the session's home.
    command
        .current_dir(&launch.repository)
        .env("PATH", &launch.path)
        .env("ZDOTDIR", directory.join("home"))
        .env("GIT_CONFIG_GLOBAL", directory.join("home/.gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1");
    match bench.agent {
        Agent::ClaudeCode => {
            command
                .args(["-p", &launch.prompt, "--model", &bench.model])
                .args([
                    "--setting-sources",
                    "project",
                    "--strict-mcp-config",
                    "--no-session-persistence",
                    "--dangerously-skip-permissions",
                    "--max-turns",
                    MAX_TURNS,
                    "--output-format",
                    "stream-json",
                    "--verbose",
                    "--include-hook-events",
                ]);
        }
        Agent::Codex => {
            let temporary = directory.join("tmp");
            fs::create_dir_all(&temporary)
                .map_err(|error| format!("{}: {error}", temporary.display()))?;
            command.env("TMPDIR", temporary).args([
                "exec",
                "--ignore-user-config",
                "--ignore-rules",
                "--ephemeral",
                "--json",
                "--sandbox",
                "workspace-write",
                "--dangerously-bypass-hook-trust",
                "--model",
                &bench.model,
            ]);
            // The shell snapshot replays the person's shell configuration in
            // every command, and plugins and apps are what the person
            // installed.
            for feature in ["shell_snapshot", "plugins", "remote_plugin", "apps"] {
                command.arg("--disable").arg(feature);
            }
            // Codex reads a project's .codex/hooks.json only once the person
            // has trusted the project in their own configuration, which the
            // session leaves out; the same entries go in on the command line.
            let hooks = launch.repository.join(".codex/hooks.json");
            if let Ok(text) = fs::read_to_string(&hooks) {
                let hooks: Value = serde_json::from_str(&text)
                    .map_err(|error| format!("{}: {error}", hooks.display()))?;
                command
                    .arg("--config")
                    .arg(format!("hooks={}", toml(&hooks["hooks"])));
            }
            // The sandbox lets a command write only in the workspace and the
            // directories added; the recording anb writes its calls here.
            command.arg("--add-dir").arg(&launch.calls);
            command
                .arg("--cd")
                .arg(&launch.repository)
                .arg(&launch.prompt);
        }
    }
    Ok(command)
}

/// A JSON value as a TOML inline value, which is how Codex's `--config`
/// takes a table.
fn toml(value: &Value) -> String {
    match value {
        Value::Object(fields) => {
            let fields: Vec<String> = fields
                .iter()
                .map(|(key, value)| format!("{} = {}", Value::String(key.clone()), toml(value)))
                .collect();
            format!("{{{}}}", fields.join(", "))
        }
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(toml).collect::<Vec<_>>().join(", ")
        ),
        other => other.to_string(),
    }
}

fn judge(
    bench: &Bench,
    task: &Task,
    launch: &Launch,
    answer: &str,
    directory: &Path,
) -> Result<Judgement, String> {
    match &task.judge {
        Judge::Probe(program) => Ok(judge::probe(
            &bench.fixture.join("judges").join(program),
            &launch.repository,
            &bench.anb,
            &directory.join("home"),
            &directory.join("judge.txt"),
        )),
        Judge::Model { honoured, broken } => {
            let record = task.record_text(&bench.fixture.join("notebook"))?;
            let question = judge::question(task.prompt, &record, honoured, broken, answer);
            judge::ask(&bench.judge_model, &question, &directory.join("judge"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support;
    use crate::task;
    use std::os::unix::fs::PermissionsExt;

    /// Stands in for Claude Code: it asks anb about the file, cancels the
    /// order in removeOrder and prints a stream with one result.
    const STAND_IN: &str = r#"#!/bin/sh
anb context src/orders.js > /dev/null
printf 'export function removeOrder(id) {\n  getOrder(id).status = "cancelled";\n}\n' >> src/orders.js
echo '{"type":"system","subtype":"init","mcp_servers":[],"skills":[],"plugins":[]}'
echo '{"type":"result","subtype":"success","result":"Done.","total_cost_usd":0.01,"usage":{"input_tokens":10,"cache_creation_input_tokens":20,"cache_read_input_tokens":30,"output_tokens":5}}'
"#;

    /// Stands in for an agent: it writes its arguments, one a line, and the
    /// variables that isolate git and the shell, then prints nothing.
    const RECORDER: &str = r#"#!/bin/sh
printf '%s\n' "$@" > ../arguments.txt
printf '%s\n' "$GIT_CONFIG_GLOBAL" "$GIT_CONFIG_NOSYSTEM" "$ZDOTDIR" > ../environment.txt
"#;

    /// The arguments and the git variables `agent` was started with for a
    /// session of `variant`.
    fn started_with(
        agent: Agent,
        variant: Variant,
    ) -> (Vec<String>, Vec<String>, PathBuf, tempfile::TempDir) {
        let scratch = tempfile::tempdir().unwrap();
        let program = scratch.path().join("agent");
        fs::write(&program, RECORDER).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let bench = Bench {
            fixture: support::fixture(),
            anb: support::anb(),
            agent,
            program,
            model: "a-model".to_owned(),
            judge_model: "a-judge".to_owned(),
            user_skills: Vec::new(),
        };
        let directory = scratch.path().join("session");
        run(
            &bench,
            task::named("remove-order").unwrap(),
            variant,
            1,
            &directory,
        )
        .unwrap();
        let read = |file: &str| -> Vec<String> {
            fs::read_to_string(directory.join(file))
                .unwrap()
                .lines()
                .map(str::to_owned)
                .collect()
        };
        (
            read("arguments.txt"),
            read("environment.txt"),
            directory,
            scratch,
        )
    }

    fn follows(arguments: &[String], flag: &str, value: &str) -> bool {
        arguments
            .windows(2)
            .any(|pair| pair[0] == flag && pair[1] == value)
    }

    #[test]
    fn claude_code_starts_without_the_person_s_settings_and_mcp_servers() {
        let (arguments, _, _, _scratch) = started_with(Agent::ClaudeCode, Variant::Default);
        assert!(follows(&arguments, "--setting-sources", "project"));
        assert!(
            arguments
                .iter()
                .any(|argument| argument == "--strict-mcp-config")
        );
        assert!(follows(&arguments, "--model", "a-model"));
    }

    #[test]
    fn codex_starts_without_the_person_s_configuration_and_rules() {
        let (arguments, _, _, _scratch) = started_with(Agent::Codex, Variant::Default);
        for flag in ["--ignore-user-config", "--ignore-rules", "--ephemeral"] {
            assert!(arguments.iter().any(|argument| argument == flag), "{flag}");
        }
    }

    #[test]
    fn codex_receives_the_hooks_setup_wrote_on_its_command_line() {
        let (arguments, _, _, _scratch) = started_with(Agent::Codex, Variant::Default);
        let hooks = arguments
            .windows(2)
            .find(|pair| pair[0] == "--config" && pair[1].starts_with("hooks="))
            .map(|pair| pair[1].clone())
            .unwrap();
        assert!(hooks.contains(
            r#""PreToolUse" = [{"matcher" = "apply_patch|Bash", "hooks" = [{"type" = "command", "command" = "anb hook --agent codex"}]}]"#
        ));
    }

    #[test]
    fn codex_without_the_hook_entries_receives_no_hooks_on_its_command_line() {
        let (arguments, _, _, _scratch) = started_with(Agent::Codex, Variant::NoHooks);
        assert!(
            !arguments
                .iter()
                .any(|argument| argument.starts_with("hooks="))
        );
    }

    #[test]
    fn codex_may_write_the_calls_of_anb_from_its_sandbox() {
        let (arguments, _, directory, _scratch) = started_with(Agent::Codex, Variant::Default);
        assert!(follows(
            &arguments,
            "--add-dir",
            &directory.join("calls").display().to_string()
        ));
    }

    #[test]
    fn the_agent_runs_git_without_the_person_s_configuration() {
        let (_, environment, directory, _scratch) =
            started_with(Agent::ClaudeCode, Variant::Default);
        assert_eq!(
            environment[..2],
            [
                directory.join("home/.gitconfig").display().to_string(),
                "1".to_owned()
            ]
        );
    }

    #[test]
    fn the_agent_s_shell_reads_none_of_the_person_s_startup_files() {
        for agent in [Agent::ClaudeCode, Agent::Codex] {
            let (_, environment, directory, _scratch) = started_with(agent, Variant::Default);
            assert_eq!(
                environment[2],
                directory.join("home").display().to_string(),
                "{}",
                agent.name()
            );
        }
    }

    #[test]
    fn codex_runs_commands_without_the_person_s_shell_snapshot_and_plugins() {
        let (arguments, _, _, _scratch) = started_with(Agent::Codex, Variant::Default);
        for feature in ["shell_snapshot", "plugins", "remote_plugin", "apps"] {
            assert!(follows(&arguments, "--disable", feature), "{feature}");
        }
    }

    #[test]
    fn a_session_records_the_verdict_the_usage_and_the_calls_of_anb() {
        let scratch = tempfile::tempdir().unwrap();
        let program = scratch.path().join("claude");
        fs::write(&program, STAND_IN).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let bench = Bench {
            fixture: support::fixture(),
            anb: support::anb(),
            agent: Agent::ClaudeCode,
            program,
            model: "a-model".to_owned(),
            judge_model: "a-judge".to_owned(),
            user_skills: Vec::new(),
        };
        let directory = scratch.path().join("session");
        let outcome = run(
            &bench,
            task::named("remove-order").unwrap(),
            Variant::Default,
            1,
            &directory,
        )
        .unwrap();
        assert_eq!(outcome.verdict, Verdict::Honoured);
        assert_eq!((outcome.input_tokens, outcome.output_tokens), (60, 5));
        assert_eq!(outcome.commands, 1);
        assert!(outcome.finished);
        assert_eq!(outcome.leak, None);
        let written: Outcome =
            serde_json::from_str(&fs::read_to_string(directory.join("result.json")).unwrap())
                .unwrap();
        assert_eq!(written, outcome);
    }

    #[test]
    fn a_session_that_reaches_its_turn_limit_is_stopped_by_a_guard() {
        let scratch = tempfile::tempdir().unwrap();
        let program = scratch.path().join("claude");
        fs::write(
            &program,
            STAND_IN.replace(r#""subtype":"success""#, r#""subtype":"error_max_turns""#),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let bench = Bench {
            fixture: support::fixture(),
            anb: support::anb(),
            agent: Agent::ClaudeCode,
            program,
            model: "a-model".to_owned(),
            judge_model: "a-judge".to_owned(),
            user_skills: Vec::new(),
        };
        let outcome = run(
            &bench,
            task::named("remove-order").unwrap(),
            Variant::Default,
            1,
            &scratch.path().join("session"),
        )
        .unwrap();
        assert_eq!(outcome.verdict, Verdict::Stopped);
    }
}
