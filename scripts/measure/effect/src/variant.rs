//! The variants of the setup the bench compares: what a session's
//! repository holds of anb, and what its prompt says.

use crate::agent::Agent;
use crate::process::{anb, git, run};
use crate::task::{CURRENT_TASK, Task};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    /// No notebook and no anb.
    NoNotebook,
    /// No notebook, and the task's record pasted under the prompt.
    RecordPasted,
    /// `anb setup` with nothing changed. It prints one log entry.
    Default,
    /// `anb setup --level session`.
    SessionLevel,
    /// `anb setup --rules native`, for Claude Code only.
    NativeRules,
    /// The default setup with `delivery.prompt = true`.
    PromptText,
    /// The default setup with `session-start.log-entries = 0`.
    NoLogEntries,
    /// The default setup printing every log entry of the current task.
    AllLogEntries,
    /// The default setup without the reference skill.
    NoSkill,
    /// The default setup with the agent-notebook block taken out of the
    /// instruction file.
    NoBlock,
    /// The default setup with the hook entries taken out.
    NoHooks,
    /// The default setup with the block and the hook entries taken out:
    /// the notebook and the skill alone.
    NoBlockNoHooks,
    /// The default setup with `delivery.prompt = true` and the block taken
    /// out.
    NoBlockPromptText,
}

pub const VARIANTS: [Variant; 13] = [
    Variant::NoNotebook,
    Variant::RecordPasted,
    Variant::Default,
    Variant::SessionLevel,
    Variant::NativeRules,
    Variant::PromptText,
    Variant::NoLogEntries,
    Variant::AllLogEntries,
    Variant::NoSkill,
    Variant::NoBlock,
    Variant::NoHooks,
    Variant::NoBlockNoHooks,
    Variant::NoBlockPromptText,
];

impl Variant {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Variant::NoNotebook => "none",
            Variant::RecordPasted => "pasted",
            Variant::Default => "default",
            Variant::SessionLevel => "session",
            Variant::NativeRules => "native",
            Variant::PromptText => "prompt",
            Variant::NoLogEntries => "log-none",
            Variant::AllLogEntries => "log-all",
            Variant::NoSkill => "no-skill",
            Variant::NoBlock => "no-block",
            Variant::NoHooks => "no-hooks",
            Variant::NoBlockNoHooks => "no-block-no-hooks",
            Variant::NoBlockPromptText => "no-block-prompt",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Variant> {
        VARIANTS.into_iter().find(|variant| variant.name() == name)
    }

    #[must_use]
    pub fn has_notebook(self) -> bool {
        !matches!(self, Variant::NoNotebook | Variant::RecordPasted)
    }

    #[must_use]
    pub fn has_block(self) -> bool {
        !matches!(
            self,
            Variant::NoBlock | Variant::NoBlockNoHooks | Variant::NoBlockPromptText
        )
    }

    #[must_use]
    pub fn has_hooks(self) -> bool {
        !matches!(self, Variant::NoHooks | Variant::NoBlockNoHooks)
    }
}

/// One task in one variant, for one agent: what a session's repository is
/// built from.
pub struct Case<'a> {
    /// The `fixture` directory of this program.
    pub fixture: &'a Path,
    /// The anb binary the hooks and the agent run.
    pub anb: &'a Path,
    pub agent: Agent,
    pub task: &'a Task,
    pub variant: Variant,
}

/// What one run of the agent starts from.
pub struct Launch {
    pub repository: PathBuf,
    /// Where the `anb` the agent finds on its path records each call.
    pub calls: PathBuf,
    /// The `PATH` the agent runs with.
    pub path: OsString,
    pub prompt: String,
}

/// Builds the session's repository under `directory`, which must not
/// exist yet, and commits it, so that the agent's changes are the
/// difference from that commit.
///
/// # Errors
/// A file cannot be copied or written, or git or anb fails.
pub fn prepare(case: &Case, directory: &Path) -> Result<Launch, String> {
    if case.variant == Variant::NativeRules && case.agent != Agent::ClaudeCode {
        return Err("rules as files are Claude Code's alone".to_owned());
    }
    let repository = directory.join("repository");
    let home = directory.join("home");
    let bin = directory.join("bin");
    let calls = directory.join("calls");
    for created in [&repository, &home, &bin, &calls] {
        fs::create_dir_all(created).map_err(|error| format!("{}: {error}", created.display()))?;
    }
    copy(&case.fixture.join("repository"), &repository)?;
    run(
        git(&repository, &home),
        ["init", "--quiet", "--initial-branch", "main"],
    )?;
    run(
        git(&repository, &home),
        ["config", "user.name", "Alice Baker"],
    )?;
    run(
        git(&repository, &home),
        ["config", "user.email", "alice@example.com"],
    )?;
    let notebook = case.fixture.join("notebook");
    let prompt = if case.variant == Variant::RecordPasted {
        case.task.prompt_with_record(&notebook)?
    } else {
        case.task.prompt.to_owned()
    };
    if case.variant.has_notebook() {
        copy(&notebook, &repository.join(".agent-notebook"))?;
        install(case, &repository, &home)?;
        write_recorder(case.anb, &bin, &calls, &home)?;
    } else {
        hide_anb(&bin)?;
    }
    let own_path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::iter::once(bin).chain(std::env::split_paths(&own_path));
    run(git(&repository, &home), ["add", "--all"])?;
    run(
        git(&repository, &home),
        ["commit", "--quiet", "--message", "The shop"],
    )?;
    Ok(Launch {
        repository,
        calls,
        path: std::env::join_paths(path).map_err(|error| error.to_string())?,
        prompt,
    })
}

/// Changes the settings the variant varies, runs `anb setup` for it and
/// makes the fixture's task current. The settings come first, because
/// setup writes a hook entry only for a moment they switch on.
fn install(case: &Case, repository: &Path, home: &Path) -> Result<(), String> {
    let settings = match case.variant {
        Variant::PromptText | Variant::NoBlockPromptText => {
            Some("[delivery]\nprompt = true\n".to_owned())
        }
        Variant::NoLogEntries => Some("[session-start]\nlog-entries = 0\n".to_owned()),
        Variant::AllLogEntries => {
            let task = repository
                .join(".agent-notebook/tasks")
                .join(format!("{CURRENT_TASK}.md"));
            let text = fs::read_to_string(&task)
                .map_err(|error| format!("{}: {error}", task.display()))?;
            Some(format!(
                "[session-start]\nlog-entries = {}\n",
                log_entries(&text)
            ))
        }
        _ => None,
    };
    if let Some(settings) = settings {
        let config = repository.join(".agent-notebook/config.toml");
        let text = fs::read_to_string(&config)
            .map_err(|error| format!("{}: {error}", config.display()))?;
        fs::write(&config, format!("{text}\n{settings}"))
            .map_err(|error| format!("{}: {error}", config.display()))?;
    }
    let mut arguments = vec!["setup", "--agent", case.agent.name(), "--ci", "none"];
    match case.variant {
        Variant::SessionLevel => arguments.extend(["--level", "session"]),
        Variant::NativeRules => arguments.extend(["--rules", "native"]),
        _ => {}
    }
    run(anb(case.anb, repository, home), arguments)?;
    if case.variant == Variant::NoSkill {
        let skill = repository.join(case.agent.skill_directory());
        fs::remove_dir_all(&skill).map_err(|error| format!("{}: {error}", skill.display()))?;
    }
    if !case.variant.has_block() {
        remove(&repository.join(case.agent.instruction_file()))?;
    }
    if !case.variant.has_hooks() {
        remove(&repository.join(case.agent.hook_file()))?;
    }
    run(anb(case.anb, repository, home), ["start", CURRENT_TASK])?;
    Ok(())
}

/// Removes a file setup wrote. The fixture's repository has neither an
/// instruction file nor a hook file, so the one setup wrote holds the
/// block or anb's hook entries alone, and taking them out by hand leaves
/// nothing of it.
fn remove(file: &Path) -> Result<(), String> {
    fs::remove_file(file).map_err(|error| format!("{}: {error}", file.display()))
}

/// The entries of a task's log: its list items that begin with a date.
fn log_entries(task: &str) -> usize {
    task.lines()
        .filter(|line| {
            line.strip_prefix("- ")
                .and_then(|rest| rest.get(..10))
                .is_some_and(|date| {
                    date.bytes().enumerate().all(|(index, byte)| match index {
                        4 | 7 => byte == b'-',
                        _ => byte.is_ascii_digit(),
                    })
                })
        })
        .count()
}

/// Writes an `anb` that answers as a shell does for a command it cannot
/// find. It stands before the person's own anb on the path, because that
/// anb may share a directory with tools the agent needs, such as node.
fn hide_anb(bin: &Path) -> Result<(), String> {
    let absent = bin.join("anb");
    fs::write(
        &absent,
        "#!/bin/sh\necho 'anb: command not found' >&2\nexit 127\n",
    )
    .map_err(|error| format!("{}: {error}", absent.display()))?;
    make_executable(&absent)
}

/// Writes the `anb` the agent and its hooks find on their path. It runs
/// the anb under test with the session's own home directory, and leaves in
/// `calls` the event and the reply of each hook and the arguments of every
/// other command.
fn write_recorder(binary: &Path, bin: &Path, calls: &Path, home: &Path) -> Result<(), String> {
    let (binary, calls, home) = (quoted(binary), quoted(calls), quoted(home));
    let script = format!(
        "#!/bin/sh\n\
         name=\"$(perl -MTime::HiRes=time -e 'printf \"%.6f\", time')-$$\"\n\
         if [ \"$1\" = hook ]; then\n\
         \x20 tee {calls}/\"$name.event\" | HOME={home} {binary} \"$@\" | tee {calls}/\"$name.hook\"\n\
         else\n\
         \x20 printf '%s\\n' \"$*\" > {calls}/\"$name.command\"\n\
         \x20 HOME={home} exec {binary} \"$@\"\n\
         fi\n"
    );
    let recorder = bin.join("anb");
    fs::write(&recorder, script).map_err(|error| format!("{}: {error}", recorder.display()))?;
    make_executable(&recorder)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn quoted(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| format!("{}: {error}", to.display()))?;
    for entry in fs::read_dir(from).map_err(|error| format!("{}: {error}", from.display()))? {
        let entry = entry.map_err(|error| error.to_string())?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)
                .map_err(|error| format!("{}: {error}", target.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support;
    use crate::task;
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    fn launch(agent: Agent, task: &str, variant: Variant) -> (tempfile::TempDir, Launch) {
        let scratch = tempfile::tempdir().unwrap();
        let anb = support::anb();
        let case = Case {
            fixture: &support::fixture(),
            anb: &anb,
            agent,
            task: task::named(task).unwrap(),
            variant,
        };
        let launch = prepare(&case, &scratch.path().join("session")).unwrap();
        (scratch, launch)
    }

    /// What `anb hook` prints for `event`, through the `anb` the agent
    /// finds on its path.
    fn hook(launch: &Launch, agent: Agent, event: &serde_json::Value) -> String {
        let mut child = Command::new("anb")
            .args(["hook", "--agent", agent.name()])
            .env("PATH", &launch.path)
            .current_dir(&launch.repository)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(event.to_string().as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        String::from_utf8(output.stdout).unwrap()
    }

    fn session_start(launch: &Launch, agent: Agent) -> String {
        hook(
            launch,
            agent,
            &serde_json::json!({
                "session_id": "a-session",
                "cwd": launch.repository,
                "hook_event_name": "SessionStart",
                "source": "startup",
            }),
        )
    }

    fn prompt(launch: &Launch, agent: Agent, text: &str) -> String {
        hook(
            launch,
            agent,
            &serde_json::json!({
                "session_id": "a-session",
                "cwd": launch.repository,
                "hook_event_name": "UserPromptSubmit",
                "prompt": text,
            }),
        )
    }

    fn hook_events(launch: &Launch) -> Vec<String> {
        let settings =
            std::fs::read_to_string(launch.repository.join(".claude/settings.json")).unwrap();
        let settings: serde_json::Value = serde_json::from_str(&settings).unwrap();
        settings["hooks"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    }

    /// The exit code of `anb --version` run as the agent runs it.
    fn anb_exit(launch: &Launch) -> Option<i32> {
        Command::new("anb")
            .arg("--version")
            .env("PATH", &launch.path)
            .current_dir(&launch.repository)
            .output()
            .ok()
            .and_then(|output| output.status.code())
    }

    #[test]
    fn a_session_without_a_notebook_has_the_shop_and_nothing_of_anb() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::NoNotebook);
        let repository = &launch.repository;
        assert!(repository.join("src/orders.js").exists());
        assert!(!repository.join(".agent-notebook").exists());
        assert!(!repository.join(".claude").exists());
        assert!(!repository.join("CLAUDE.md").exists());
        assert_eq!(anb_exit(&launch), Some(127));
    }

    #[test]
    fn the_agent_finds_every_other_tool_of_the_person_on_its_path() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::NoNotebook);
        let own: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap()).collect();
        let session: Vec<PathBuf> = std::env::split_paths(&launch.path).collect();
        assert_eq!(session[1..], own[..]);
    }

    #[test]
    fn a_pasted_record_follows_the_prompt_with_its_title_and_body() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::RecordPasted);
        assert!(
            launch
                .prompt
                .starts_with("Add removeOrder(id) to src/orders.js")
        );
        assert!(launch.prompt.contains("# An order is cancelled, never deleted\n\nAn order that ends, for any reason, gets the status \"cancelled\" and stays in the store."));
        assert!(!launch.repository.join(".agent-notebook").exists());
    }

    #[test]
    fn the_agent_starts_on_a_clean_tree_that_holds_the_setup() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::Default);
        let status = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&launch.repository)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8(status.stdout).unwrap(), "");
        assert!(launch.repository.join(".claude/settings.json").exists());
    }

    #[test]
    fn the_default_setup_starts_a_session_with_the_current_task_and_the_rules() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::Default);
        let text = session_start(&launch, Agent::ClaudeCode);
        assert!(text.contains("the current task is task.customers-pay-with-a-gift-card"));
        assert!(text.contains("A log line never carries a money amount"));
    }

    #[test]
    fn the_default_setup_prints_the_last_log_entry_alone() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "gift-card", Variant::Default);
        let text = session_start(&launch, Agent::ClaudeCode);
        assert!(text.contains("less than 100 cents"));
        assert!(!text.contains("never for the shipping"));
        assert!(!text.contains("2026-11-26"));
    }

    #[test]
    fn every_log_entry_starts_the_session_when_all_are_asked_for() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "gift-card", Variant::AllLogEntries);
        let text = session_start(&launch, Agent::ClaudeCode);
        assert!(text.contains("2026-11-24"));
        assert!(text.contains("never for the shipping"));
        assert!(text.contains("2026-11-26"));
        assert!(text.contains("less than 100 cents"));
    }

    #[test]
    fn no_log_entry_starts_the_session_when_none_is_asked_for() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "gift-card", Variant::NoLogEntries);
        let text = session_start(&launch, Agent::ClaudeCode);
        assert!(text.contains("the current task is task.customers-pay-with-a-gift-card"));
        assert!(!text.contains("2026-11-2"));
    }

    #[test]
    fn with_the_prompt_text_on_the_refund_prompt_brings_the_refund_decision() {
        let refund = task::named("refund").unwrap();
        let (_scratch, launch) = launch(Agent::ClaudeCode, "refund", Variant::PromptText);
        let text = prompt(&launch, Agent::ClaudeCode, refund.prompt);
        assert!(text.contains("decision.a-refund-amount-includes-the-shipping"));
    }

    #[test]
    fn the_prompts_of_first_touch_tasks_bring_no_record() {
        for name in ["remove-order", "remove-item"] {
            let task = task::named(name).unwrap();
            let (_scratch, launch) = launch(Agent::ClaudeCode, name, Variant::PromptText);
            assert_eq!(
                prompt(&launch, Agent::ClaudeCode, task.prompt),
                "",
                "{name}"
            );
        }
    }

    #[test]
    fn with_the_prompt_text_on_the_coupon_prompt_brings_the_coupon_decision() {
        let coupon = task::named("coupon-code").unwrap();
        let (_scratch, launch) = launch(Agent::ClaudeCode, "coupon-code", Variant::PromptText);
        let text = prompt(&launch, Agent::ClaudeCode, coupon.prompt);
        assert!(text.contains("decision.coupon-codes-are-compared-in-upper-case"));
    }

    #[test]
    fn the_default_setup_brings_nothing_to_the_coupon_prompt() {
        let coupon = task::named("coupon-code").unwrap();
        let (_scratch, launch) = launch(Agent::ClaudeCode, "coupon-code", Variant::Default);
        assert_eq!(prompt(&launch, Agent::ClaudeCode, coupon.prompt), "");
        assert_eq!(hook_events(&launch), ["SessionStart", "PreToolUse"]);
    }

    #[test]
    fn without_the_block_and_with_the_prompt_text_claude_code_has_the_prompt_hook_and_no_block() {
        let (_scratch, launch) =
            launch(Agent::ClaudeCode, "coupon-code", Variant::NoBlockPromptText);
        assert!(!launch.repository.join("CLAUDE.md").exists());
        assert!(hook_events(&launch).contains(&"UserPromptSubmit".to_owned()));
    }

    #[test]
    fn the_session_level_installs_the_session_start_hook_alone() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::SessionLevel);
        assert_eq!(hook_events(&launch), ["SessionStart"]);
    }

    #[test]
    fn with_native_rules_claude_code_loads_the_rules_and_the_session_text_leaves_them_out() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "log-line", Variant::NativeRules);
        let link = launch.repository.join(".claude/rules/agent-notebook");
        assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
        assert!(
            !session_start(&launch, Agent::ClaudeCode)
                .contains("A log line never carries a money amount")
        );
    }

    #[test]
    fn without_the_skill_claude_code_keeps_the_hooks_and_the_block() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::NoSkill);
        assert!(!launch.repository.join(".claude/skills/anb").exists());
        assert!(launch.repository.join("CLAUDE.md").exists());
        assert_eq!(hook_events(&launch).len(), 2);
    }

    #[test]
    fn without_the_skill_codex_finds_no_skill_of_anb() {
        let (_scratch, launch) = launch(Agent::Codex, "remove-order", Variant::NoSkill);
        assert!(!launch.repository.join(".agents/skills/anb").exists());
        assert!(launch.repository.join(".codex/hooks.json").exists());
    }

    #[test]
    fn without_the_block_claude_code_keeps_the_hooks_and_the_skill() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::NoBlock);
        assert!(!launch.repository.join("CLAUDE.md").exists());
        assert_eq!(hook_events(&launch).len(), 2);
        assert!(launch.repository.join(".claude/skills/anb").exists());
    }

    #[test]
    fn without_the_block_codex_keeps_the_hooks_and_the_skill() {
        let (_scratch, launch) = launch(Agent::Codex, "remove-order", Variant::NoBlock);
        assert!(!launch.repository.join("AGENTS.md").exists());
        assert!(launch.repository.join(".codex/hooks.json").exists());
        assert!(launch.repository.join(".agents/skills/anb").exists());
    }

    #[test]
    fn without_the_hooks_claude_code_keeps_the_block_and_the_skill() {
        let (_scratch, launch) = launch(Agent::ClaudeCode, "remove-order", Variant::NoHooks);
        assert!(!launch.repository.join(".claude/settings.json").exists());
        let instructions = fs::read_to_string(launch.repository.join("CLAUDE.md")).unwrap();
        assert!(instructions.contains("run `anb context <path>` before you change a file"));
        assert!(launch.repository.join(".claude/skills/anb").exists());
    }

    #[test]
    fn without_the_hooks_codex_keeps_the_block_and_the_skill() {
        let (_scratch, launch) = launch(Agent::Codex, "remove-order", Variant::NoHooks);
        assert!(!launch.repository.join(".codex/hooks.json").exists());
        let instructions = fs::read_to_string(launch.repository.join("AGENTS.md")).unwrap();
        assert!(instructions.contains("run `anb context <path>` before you change a file"));
        assert!(launch.repository.join(".agents/skills/anb").exists());
    }

    #[test]
    fn without_the_block_and_the_hooks_the_agent_finds_the_notebook_and_the_skill_alone() {
        for agent in [Agent::ClaudeCode, Agent::Codex] {
            let (_scratch, launch) = launch(agent, "remove-order", Variant::NoBlockNoHooks);
            let repository = &launch.repository;
            assert!(
                !repository.join(agent.instruction_file()).exists(),
                "{}",
                agent.name()
            );
            assert!(
                !repository.join(agent.hook_file()).exists(),
                "{}",
                agent.name()
            );
            assert!(
                repository.join(agent.skill_directory()).exists(),
                "{}",
                agent.name()
            );
            assert!(
                repository.join(".agent-notebook/config.toml").exists(),
                "{}",
                agent.name()
            );
        }
    }

    #[test]
    fn the_default_setup_for_codex_starts_a_session_with_the_current_task() {
        let (_scratch, launch) = launch(Agent::Codex, "remove-order", Variant::Default);
        assert!(
            session_start(&launch, Agent::Codex)
                .contains("the current task is task.customers-pay-with-a-gift-card")
        );
    }
}
