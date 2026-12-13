//! `anb hook --agent claude-code`: what each hook event of a Claude Code
//! session brings, read from the event on standard input and printed in
//! the reply Claude Code reads.

use super::*;
use serde_json::{Value, json};
use std::io::Write as _;
use std::process::Stdio;

mod codex;
mod pi;

/// Events of Claude Code sessions, each naming the working directory
/// `/home/user/my-project`.
const EVENTS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/harness/claude-code"
);

const DOCUMENTED_DIRECTORY: &str = "/home/user/my-project";

/// The event of the fixture `name`, as it reaches a hook run in
/// `repository`.
fn event(repository: &Repository, name: &str) -> Value {
    let text = fs::read_to_string(format!("{EVENTS}/{name}.json")).unwrap();
    let mut event: Value = serde_json::from_str(&text).unwrap();
    let root = repository.root().to_str().unwrap();
    event["cwd"] = json!(root);
    if let Some(path) = event
        .pointer("/tool_input/file_path")
        .and_then(Value::as_str)
    {
        let relative = path.strip_prefix(DOCUMENTED_DIRECTORY).unwrap();
        event["tool_input"]["file_path"] = json!(format!("{root}{relative}"));
    }
    event
}

/// The event of the fixture of `tool`, as if the tool touched `path` in
/// `repository`.
fn touching(repository: &Repository, tool: &str, path: &str) -> Value {
    let mut event = event(repository, &format!("pre-tool-use-{tool}"));
    event["tool_input"]["file_path"] = json!(repository.root().join(path));
    event
}

impl Repository {
    /// Runs the hook on `event` and returns its output.
    fn hook(&self, event: &Value) -> Output {
        self.hook_at_home(event, self.root())
    }

    /// Runs the hook on `event` for a person whose home directory is
    /// `home`.
    fn hook_at_home(&self, event: &Value, home: &Path) -> Output {
        let mut command = self.command(&["hook", "--agent", "claude-code"]);
        command.env_remove("CLAUDE_ENV_FILE").env("HOME", home);
        Self::fed(command, event)
    }

    fn fed(mut command: Command, event: &Value) -> Output {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        // A command that exits without reading its input, as a request for
        // help does, may close the pipe before the event is written.
        let _ = child
            .stdin
            .take()
            .unwrap()
            .write_all(event.to_string().as_bytes());
        child.wait_with_output().unwrap()
    }
}

/// The text a reply adds to the session, after checking that the hook
/// exited 0 and answered the event it was given; empty when it printed
/// nothing.
fn added(output: &Output, event: &Value) -> String {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    if output.stdout.is_empty() {
        return String::new();
    }
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        reply["hookSpecificOutput"]["hookEventName"], event["hook_event_name"],
        "{reply}"
    );
    let fields: Vec<&String> = reply["hookSpecificOutput"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(
        fields,
        ["hookEventName", "additionalContext"],
        "no decision: {reply}"
    );
    assert_eq!(reply.as_object().unwrap().len(), 1, "no decision: {reply}");
    reply["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A repository with two rules that name no path, and a decision bound to
/// `src/index.ts`.
fn with_rules() -> Repository {
    let repository = Repository::new();
    repository.record(
        ".agent-notebook/rules/decision.ship-only-paid-orders.md",
        "Never ship an order before it is paid",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/rules/decision.one-test-file-per-module.md",
        "Test a module in the one test file that carries its name",
        "2026-12-01",
        "",
        "",
    );
    repository.record(
        ".agent-notebook/decisions/decision.index-exports-one-module.md",
        "The index exports one module",
        "2026-12-02",
        "paths:\n  - src/index.ts\n",
        "",
    );
    repository.write("src/index.ts", "export * from './module';\n");
    repository
}

/// Switches the lines beside a message on in the local settings file of
/// `repository`.
fn with_prompt_lines(repository: &Repository) {
    repository.write(
        ".agent-notebook/local/config.toml",
        "[delivery]\nprompt = true\n",
    );
}

/// A repository of `with_rules` whose notebook requires `min_version`.
fn requiring(min_version: &str) -> Repository {
    let repository = with_rules();
    repository.write(
        ".agent-notebook/config.toml",
        &format!("format = 2\nmin-version = \"{min_version}\"\n"),
    );
    repository
}

/// The part a session-start text opens with in a notebook that requires
/// anb 999.0.0, from a binary in no layout anb can place.
fn requirement_part() -> String {
    format!(
        "agent-notebook: this notebook requires anb 999.0.0 or newer; running anb {}
  Leave the files under .agent-notebook/ unchanged until anb is 999.0.0 or newer: 999.0.0 is the oldest anb that may write this notebook. Commands that read it still work.
  Ask the user to install `@supolka/agent-notebook@999.0.0` with their package manager.",
        env!("CARGO_PKG_VERSION")
    )
}

/// The line the person sees at a session start in a notebook that requires
/// anb 999.0.0.
fn notice() -> String {
    format!(
        "agent-notebook: this notebook requires anb 999.0.0 or newer; running anb {}. Install `@supolka/agent-notebook@999.0.0` with your package manager.",
        env!("CARGO_PKG_VERSION")
    )
}

const SESSION_START: &str = "agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Test a module in the one test file that carries its name
  Never ship an order before it is paid";

mod a_session_start {
    use super::*;

    #[test]
    fn of_every_source_gives_the_session_text() {
        let repository = with_rules();
        for source in ["startup", "resume", "clear", "compact", "fork"] {
            let event = event(&repository, &format!("session-start-{source}"));
            assert_eq!(
                added(&repository.hook(&event), &event),
                SESSION_START,
                "{source}"
            );
        }
    }

    #[test]
    fn names_the_task_the_session_of_the_event_started() {
        let repository = with_rules();
        for task in ["task.weigh-every-parcel", "task.weigh-cancelled-orders"] {
            repository.record(
                &format!(".agent-notebook/tasks/{task}.md"),
                "Meter",
                "2026-12-03",
                "",
                "",
            );
        }
        let mut in_session = repository.command(&["start", "task.weigh-cancelled-orders"]);
        assert!(
            in_session
                .env("ANB_SESSION", "abc123")
                .output()
                .unwrap()
                .status
                .success()
        );
        assert!(
            repository
                .anb(&["start", "task.weigh-every-parcel"])
                .status
                .success()
        );
        let event = event(&repository, "session-start-resume");
        let text = added(&repository.hook(&event), &event);
        assert!(
            text.starts_with("agent-notebook: the current task is task.weigh-cancelled-orders\n"),
            "{text}"
        );
    }

    /// Writes the file of the session `session`, last changed `days` days
    /// ago, and returns its path.
    fn session_changed(repository: &Repository, session: &str, days: u32) -> String {
        let path = format!(".agent-notebook/local/state/sessions/{session}");
        repository.write(&path, "\n");
        let file = fs::File::options()
            .write(true)
            .open(repository.root().join(&path))
            .unwrap();
        let ago = std::time::Duration::from_hours(24) * days;
        file.set_modified(std::time::SystemTime::now() - ago)
            .unwrap();
        path
    }

    #[test]
    fn removes_the_files_of_sessions_unchanged_for_more_than_thirty_days() {
        let repository = with_rules();
        let old = session_changed(&repository, "old-session", 31);
        let recent = session_changed(&repository, "recent-session", 29);
        repository.hook(&event(&repository, "session-start-startup"));
        assert!(!repository.exists(&old));
        assert!(repository.exists(&recent));
    }

    #[test]
    fn keeps_the_files_of_sessions_as_many_days_as_the_local_file_sets() {
        let repository = with_rules();
        repository.write(
            ".agent-notebook/local/config.toml",
            "[session]\nforget-after-days = 40\n",
        );
        let old = session_changed(&repository, "old-session", 31);
        repository.hook(&event(&repository, "session-start-startup"));
        assert!(repository.exists(&old));
    }

    #[test]
    fn exports_the_session_and_the_agent_to_the_later_commands_of_the_session() {
        let repository = with_rules();
        let environment = repository.root().join("claude-env");
        fs::write(&environment, "export NODE_ENV=production\n").unwrap();
        let mut command = repository.command(&["hook", "--agent", "claude-code"]);
        command.env("CLAUDE_ENV_FILE", &environment);
        let event = event(&repository, "session-start-startup");
        let session = event["session_id"].as_str().unwrap();
        assert_eq!(Repository::fed(command, &event).status.code(), Some(0));
        assert_eq!(
            fs::read_to_string(&environment).unwrap(),
            format!(
                "export NODE_ENV=production\nexport ANB_SESSION={session}\nexport ANB_AGENT=claude-code\n"
            )
        );
    }
}

mod a_notebook_that_requires_a_newer_anb {
    use super::*;

    #[test]
    fn opens_the_session_start_text_with_the_requirement_and_tells_the_person() {
        let repository = requiring("999.0.0");
        let event = event(&repository, "session-start-startup");
        let output = repository.hook(&event);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(reply["systemMessage"], json!(notice()), "{reply}");
        assert_eq!(
            reply["hookSpecificOutput"]["additionalContext"],
            json!(format!("{}\n\n{SESSION_START}", requirement_part())),
            "{reply}"
        );
    }

    #[test]
    fn tells_the_person_nothing_beside_a_prompt() {
        let repository = requiring("999.0.0");
        with_prompt_lines(&repository);
        let mut event = event(&repository, "user-prompt-submit");
        event["prompt"] = json!("does the index export one module?");
        assert!(!added(&repository.hook(&event), &event).is_empty());
    }

    #[test]
    fn met_by_this_anb_changes_nothing_at_a_session_start() {
        let repository = requiring("0.0.1");
        let event = event(&repository, "session-start-startup");
        assert_eq!(added(&repository.hook(&event), &event), SESSION_START);
    }
}

#[cfg(unix)]
mod a_repository_where_git_fails {
    use super::*;
    use crate::git_fails::{GIT_LINE, failing_git};

    /// The hook with [`failing_git`] the only program on `PATH`, under a
    /// deadline long enough for a machine busy with other tests.
    fn hook_where_git_fails(repository: &Repository, event: &Value) -> Output {
        unhurried(repository);
        let programs = failing_git();
        let mut command = repository.command(&["hook", "--agent", "claude-code"]);
        command
            .env_remove("CLAUDE_ENV_FILE")
            .env("PATH", programs.path());
        Repository::fed(command, event)
    }

    fn unhurried(repository: &Repository) {
        repository.write(
            ".agent-notebook/local/config.toml",
            "[delivery]\ndeadline-ms = 10000\n",
        );
    }

    fn git_failed_part() -> String {
        format!(
            "agent-notebook: git failed in this repository
  Detail: {GIT_LINE}
  Until `git status` succeeds, `anb check` and every anb command that changes this repository's notebook refuse, and commands that only read build their answers from every file, ignored files included. Tell the user."
        )
    }

    fn git_failed_notice() -> String {
        format!(
            "agent-notebook: git failed in this repository. Until `git status` succeeds, `anb check` and every anb command that changes this repository's notebook refuse. Detail: {GIT_LINE}"
        )
    }

    #[test]
    fn closes_the_session_start_text_with_git_s_line_and_tells_the_person() {
        let repository = with_rules();
        let event = event(&repository, "session-start-startup");
        let output = hook_where_git_fails(&repository, &event);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            reply["hookSpecificOutput"]["additionalContext"],
            json!(format!("{SESSION_START}\n\n{}", git_failed_part())),
            "{reply}"
        );
        assert_eq!(
            reply["systemMessage"],
            json!(git_failed_notice()),
            "{reply}"
        );
    }

    #[test]
    fn tells_the_person_of_git_after_the_required_version() {
        let repository = requiring("999.0.0");
        let event = event(&repository, "session-start-startup");
        let reply: Value =
            serde_json::from_slice(&hook_where_git_fails(&repository, &event).stdout).unwrap();
        assert_eq!(
            reply["systemMessage"],
            json!(format!("{}\n{}", notice(), git_failed_notice())),
            "{reply}"
        );
    }

    #[test]
    fn brings_a_file_s_records_on_first_touch_and_no_line_of_git() {
        let with_git = with_rules();
        unhurried(&with_git);
        let without = with_rules();
        let expected = added(
            &with_git.hook(&touching(&with_git, "read", "src/index.ts")),
            &touching(&with_git, "read", "src/index.ts"),
        );
        let event = touching(&without, "read", "src/index.ts");
        let text = added(&hook_where_git_fails(&without, &event), &event);
        assert_eq!(text, expected);
        assert!(!expected.is_empty());
    }
}

mod every_event {
    use super::*;

    const EVENTS: [&str; 3] = [
        "session-start-startup",
        "pre-tool-use-read",
        "user-prompt-submit",
    ];

    #[test]
    fn prints_nothing_when_its_moment_is_switched_off_in_the_settings() {
        for (setting, name) in [
            ("session-start", "session-start-startup"),
            ("first-touch", "pre-tool-use-read"),
            ("prompt", "user-prompt-submit"),
        ] {
            let repository = with_rules();
            repository.write(
                ".agent-notebook/config.toml",
                &format!("format = 2\n\n[delivery]\n{setting} = false\n"),
            );
            let mut event = event(&repository, name);
            event["prompt"] = json!("does the index export one module?");
            let output = repository.hook(&event);
            assert_eq!(output.status.code(), Some(0), "{setting}");
            assert_eq!(stdout(&output), "", "{setting}");
        }
    }

    #[test]
    fn that_brings_no_text_prints_nothing() {
        let repository = with_rules();
        for name in [
            "pre-tool-use-bash",
            "instructions-loaded-session-start",
            "instructions-loaded-compact",
            "pre-compact-manual",
            "post-compact-manual",
        ] {
            let output = repository.hook(&event(&repository, name));
            assert_eq!(output.status.code(), Some(0), "{name}");
            assert_eq!(stdout(&output), "", "{name}");
        }
    }

    #[test]
    fn whose_input_does_not_end_within_the_deadline_gives_up_with_nothing_printed() {
        let repository = with_rules();
        let mut child = repository
            .command(&["hook", "--agent", "claude-code"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        let mut input = child.stdin.take().unwrap();
        input
            .write_all(b"{\"hook_event_name\": \"SessionStart\"")
            .unwrap();
        let waited = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            assert!(
                waited.elapsed() < std::time::Duration::from_secs(10),
                "the hook still waits for its input"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        drop(input);
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    /// A `git` first on `PATH` that delays `git symbolic-ref --quiet --short
    /// HEAD`, the question for the checked-out branch that the hook asks once
    /// it has read the notebook's settings, by `delay` seconds; every call
    /// then runs the real git.
    #[cfg(unix)]
    fn slow_git(delay: &str) -> (TempDir, std::ffi::OsString) {
        git_slow_where("[ \"$1 $4\" = 'symbolic-ref HEAD' ]", delay)
    }

    /// A `git` first on `PATH` that sleeps `delay` seconds when the shell
    /// test `condition` on its arguments holds, then runs the real git.
    #[cfg(unix)]
    fn git_slow_where(condition: &str, delay: &str) -> (TempDir, std::ffi::OsString) {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::var_os("PATH").unwrap();
        let real = std::env::split_paths(&path)
            .map(|directory| directory.join("git"))
            .find(|git| git.is_file())
            .unwrap();
        let tools = TempDir::new().unwrap();
        let git = tools.path().join("git");
        fs::write(
            &git,
            format!(
                "#!/bin/sh\n{condition} && sleep {delay}\nexec '{}' \"$@\"\n",
                real.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
        // The first run of a newly written executable can take most of a
        // second while the system checks it; that run is this one, not the
        // hook's.
        Command::new(&git).arg("--version").output().unwrap();
        let path = std::env::join_paths(
            std::iter::once(tools.path().to_path_buf()).chain(std::env::split_paths(&path)),
        )
        .unwrap();
        (tools, path)
    }

    /// The hook run in `repository` at a session start, with a git that
    /// takes `delay` seconds to name the branch, whose event's input ends
    /// `after` the hook started.
    #[cfg(unix)]
    fn session_start_ending_after(
        repository: &Repository,
        delay: &str,
        after: std::time::Duration,
    ) -> Output {
        let (_tools, path) = slow_git(delay);
        // The first run of a newly built binary can take a second while the
        // system checks it; that run is this one, not the hook's.
        repository.anb(&["--version"]);
        let mut child = repository
            .command(&["hook", "--agent", "claude-code"])
            .env("PATH", path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        let mut input = child.stdin.take().unwrap();
        input
            .write_all(
                event(repository, "session-start-startup")
                    .to_string()
                    .as_bytes(),
            )
            .unwrap();
        std::thread::sleep(after);
        drop(input);
        child.wait_with_output().unwrap()
    }

    /// The first question, whether git reads the repository, gets no answer
    /// by the end of the hook's opening second: git was slow, and nothing
    /// says it failed.
    #[cfg(unix)]
    #[test]
    fn whose_question_to_git_outlasts_the_opening_prints_nothing() {
        let repository = with_rules();
        repository.write(
            ".agent-notebook/local/config.toml",
            "[delivery]\ndeadline-ms = 10000\n",
        );
        let (_tools, path) = git_slow_where("[ \"$1\" = ls-files ]", "1.5");
        repository.anb(&["--version"]);
        let mut command = repository.command(&["hook", "--agent", "claude-code"]);
        command.env("PATH", path);
        let output = Repository::fed(command, &event(&repository, "session-start-startup"));
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[cfg(unix)]
    #[test]
    fn whose_work_ends_within_the_deadline_answers() {
        let output = session_start_ending_after(&with_rules(), "0.1", std::time::Duration::ZERO);
        assert_eq!(output.status.code(), Some(0));
        assert_ne!(stdout(&output), "");
    }

    /// The input ends 0.95 seconds in and the work takes 0.1 seconds more:
    /// past the deadline of 1 second, which the work alone would meet.
    #[cfg(unix)]
    #[test]
    fn counts_the_wait_for_its_input_against_the_deadline_of_its_work() {
        let output =
            session_start_ending_after(&with_rules(), "0.1", std::time::Duration::from_millis(950));
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[cfg(unix)]
    #[test]
    fn whose_work_takes_longer_than_one_second_gives_up_with_nothing_printed() {
        let output = session_start_ending_after(&with_rules(), "1.5", std::time::Duration::ZERO);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[cfg(unix)]
    #[test]
    fn works_for_as_long_as_the_deadline_the_local_file_sets() {
        let repository = with_rules();
        repository.write(
            ".agent-notebook/local/config.toml",
            "[delivery]\ndeadline-ms = 10000\n",
        );
        let output = session_start_ending_after(&repository, "1.5", std::time::Duration::ZERO);
        assert_eq!(output.status.code(), Some(0));
        assert_ne!(stdout(&output), "");
    }

    /// A `git` first on `PATH` that appends its process id to `pids` and
    /// then sleeps for 30 seconds as that same process; `git --version`
    /// alone answers at once.
    #[cfg(unix)]
    fn hanging_git(pids: &Path) -> (TempDir, std::ffi::OsString) {
        use std::os::unix::fs::PermissionsExt;
        let tools = TempDir::new().unwrap();
        let git = tools.path().join("git");
        fs::write(
            &git,
            format!(
                "#!/bin/sh\n[ \"$1\" = --version ] && exit 0\necho $$ >> '{}'\nexec sleep 30\n",
                pids.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
        // The first run of a newly written executable can take most of a
        // second while the system checks it; that run is this one, not the
        // hook's.
        Command::new(&git).arg("--version").output().unwrap();
        let path = std::env::var_os("PATH").unwrap();
        let path = std::env::join_paths(
            std::iter::once(tools.path().to_path_buf()).chain(std::env::split_paths(&path)),
        )
        .unwrap();
        (tools, path)
    }

    #[cfg(unix)]
    #[test]
    fn leaves_no_git_it_started_running_once_it_has_exited() {
        let repository = with_rules();
        let pids = TempDir::new().unwrap();
        let pids = pids.path().join("pids");
        let (_tools, path) = hanging_git(&pids);
        repository.anb(&["--version"]);
        let event = event(&repository, "session-start-startup");
        let mut command = repository.command(&["hook", "--agent", "claude-code"]);
        command.env("PATH", path);
        let started = std::time::Instant::now();
        let output = Repository::fed(command, &event);
        let took = started.elapsed();
        assert_eq!(output.status.code(), Some(0));
        assert!(took < std::time::Duration::from_secs(5), "{took:?}");
        let pids = fs::read_to_string(&pids).unwrap();
        assert_ne!(pids, "");
        for pid in pids.lines() {
            let alive = Command::new("kill")
                .args(["-0", pid])
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success();
            assert!(!alive, "git {pid} outlived the hook");
        }
    }

    #[test]
    fn prints_nothing_when_it_brings_nothing() {
        let repository = with_rules();
        let mut read = touching(&repository, "read", "src/index.ts");
        read["tool_input"]["file_path"] = json!(repository.root().join("README.md"));
        let mut bash = touching(&repository, "read", "src/index.ts");
        bash["tool_name"] = json!("Bash");
        repository.write("README.md", "# The shop\n");
        bash["tool_input"] = json!({ "command": "cat README.md" });
        let mut prompt = event(&repository, "user-prompt-submit");
        prompt["prompt"] = json!("what time is it?");
        let elsewhere = TempDir::new().unwrap();
        let mut no_notebook = event(&repository, "session-start-startup");
        no_notebook["cwd"] = json!(elsewhere.path());
        for event in [read, bash, prompt, no_notebook] {
            let output = repository.hook(&event);
            assert_eq!(output.status.code(), Some(0), "{event}");
            assert_eq!(stdout(&output), "", "{event}");
        }
    }

    #[test]
    fn in_a_notebook_that_cannot_be_read_names_anb_check() {
        let repository = with_rules();
        with_prompt_lines(&repository);
        fs::create_dir_all(repository.root().join(".agent-notebook/notes")).unwrap();
        fs::write(
            repository
                .root()
                .join(".agent-notebook/notes/note.broken.md"),
            b"---\ntitle: \xff\n---\n",
        )
        .unwrap();
        for name in EVENTS {
            let event = event(&repository, name);
            assert_eq!(
                added(&repository.hook(&event), &event),
                "agent-notebook: the notebook could not be read. Run `anb check`.",
                "{name}"
            );
        }
    }
}

mod a_notebook_of_format_1 {
    use super::*;

    /// A repository whose notebook 0.10 wrote: its settings file
    /// `config`, and no `config.toml`.
    fn of_format_1() -> Repository {
        let repository = Repository::new();
        fs::remove_file(repository.root().join(".agent-notebook/config.toml")).unwrap();
        repository.write(".agent-notebook/config", "budget: 2000\n");
        repository
    }

    #[test]
    fn at_session_start_tells_the_agent_to_leave_it_and_the_person_to_migrate() {
        let repository = of_format_1();
        let output = repository.hook(&event(&repository, "session-start-startup"));
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            reply["hookSpecificOutput"]["additionalContext"],
            format!(
                "agent-notebook: this notebook is format 1; this anb reads format 2, so no record reaches this session
  Leave the files under .agent-notebook/ unchanged and tell the user that the notebook is format 1: migrating it is one commit for the whole team, and every teammate needs anb {} or newer after it.
  `anb migrate --dry-run` shows what migration changes.",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert_eq!(
            reply["systemMessage"],
            "agent-notebook: this notebook is format 1, so no record reaches this session. `anb migrate` rewrites it in format 2."
        );
    }

    #[test]
    fn at_a_first_touch_prints_nothing() {
        let repository = of_format_1();
        let output = repository.hook(&touching(&repository, "read", "src/index.ts"));
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(stdout(&output), "");
    }
}

mod a_global_notebook_of_format_1 {
    use super::*;

    #[test]
    fn is_named_at_session_start_after_the_rules() {
        let repository = with_rules();
        let home = TempDir::new().unwrap();
        fs::create_dir_all(home.path().join(".agent-notebook")).unwrap();
        fs::write(home.path().join(".agent-notebook/config"), "budget: 2000\n").unwrap();
        let output =
            repository.hook_at_home(&event(&repository, "session-start-startup"), home.path());
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = reply["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap();
        let rules = text.find("Rules of this repository").expect("the rules");
        let line = text
            .find("\n\nThe global notebook, ~/.agent-notebook/, is format 1, so its rules are not listed. `anb migrate --global --dry-run` shows what migration changes.")
            .expect("the line of the global notebook");
        assert!(rules < line, "{text}");
    }
}

mod a_command_line_this_anb_cannot_parse {
    use super::*;

    /// The hook run with `args` on a session-start event.
    fn hooked(args: &[&str]) -> Output {
        let repository = with_rules();
        let event = event(&repository, "session-start-startup");
        Repository::fed(repository.command(args), &event)
    }

    #[test]
    fn fails_without_blocking_and_says_which_command_setup_writes() {
        let output = hooked(&["hook", "--agent", "claude-code", "--bogus"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(stdout(&output), "");
        assert_eq!(
            stderr(&output).lines().last(),
            Some(
                "agent-notebook: this anb's setup writes `anb hook --agent <agent>`, not this hook command. Correct or remove an entry written by hand in the file that holds it; an entry that a newer anb's setup wrote needs that anb or a newer one. This failure does not block the session."
            ),
            "{output:?}"
        );
    }

    #[test]
    fn a_request_for_help_prints_the_help() {
        for flag in ["--help", "-h"] {
            let output = hooked(&["hook", flag]);
            assert_eq!(output.status.code(), Some(0), "{flag}: {output:?}");
            assert!(stdout(&output).contains("Usage:"), "{flag}: {output:?}");
            assert_eq!(stderr(&output), "", "{flag}");
        }
    }

    #[test]
    fn of_another_command_exits_with_2() {
        let output = Repository::new().anb(&["list", "--bogus"]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
    }
}

mod the_hook_command_of_an_earlier_release {
    use super::*;

    const CODEX_EVENTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/harness/codex");

    /// A repository whose notebook 0.10 wrote: its settings file
    /// `config`, and no `config.toml`.
    fn of_format_1() -> Repository {
        let repository = Repository::new();
        fs::remove_file(repository.root().join(".agent-notebook/config.toml")).unwrap();
        repository.write(".agent-notebook/config", "budget: 2000\n");
        repository
    }

    /// The command line `args` run in `repository` on `input`.
    fn run(repository: &Repository, args: &[&str], input: &[u8]) -> Output {
        let mut child = repository
            .command(args)
            .env_remove("CLAUDE_ENV_FILE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    }

    fn session_start(repository: &Repository) -> Vec<u8> {
        event(repository, "session-start-startup")
            .to_string()
            .into_bytes()
    }

    /// The reply at session start in a notebook of format 1, after checking
    /// that the command exited 0: the text for the agent and the line for the
    /// person.
    fn replied(output: &Output) -> (String, String) {
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        (
            reply["hookSpecificOutput"]["additionalContext"]
                .as_str()
                .unwrap()
                .to_owned(),
            reply["systemMessage"].as_str().unwrap().to_owned(),
        )
    }

    /// Asserts that the command failed without blocking and printed one line
    /// that names the command that rewrites anb's entries.
    fn failed_naming_setup(output: &Output) {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(stdout(output), "");
        let printed = stderr(output);
        assert_eq!(printed.lines().count(), 1, "{printed}");
        assert!(printed.contains("`anb setup`"), "{printed}");
    }

    #[test]
    fn at_session_start_in_a_notebook_of_format_1_names_the_migration() {
        let repository = of_format_1();
        for args in [&["hook"][..], &["status", "--hook"], &["hook", "--global"]] {
            let (text, notice) = replied(&run(&repository, args, &session_start(&repository)));
            assert!(text.contains("`anb migrate --dry-run`"), "{args:?}: {text}");
            assert!(notice.contains("`anb migrate`"), "{args:?}: {notice}");
        }
    }

    #[test]
    fn reads_a_session_start_of_codex_as_well() {
        let repository = of_format_1();
        let mut event: Value = serde_json::from_str(
            &fs::read_to_string(format!("{CODEX_EVENTS}/session-start-startup.json")).unwrap(),
        )
        .unwrap();
        event["cwd"] = json!(repository.root());
        let (text, _) = replied(&run(&repository, &["hook"], event.to_string().as_bytes()));
        assert!(text.contains("`anb migrate --dry-run`"), "{text}");
    }

    #[test]
    fn at_a_first_touch_in_a_notebook_of_format_1_prints_nothing() {
        let repository = of_format_1();
        let event = touching(&repository, "read", "src/index.ts");
        let output = run(&repository, &["hook"], event.to_string().as_bytes());
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(stdout(&output), "");
        assert_eq!(stderr(&output), "");
    }

    #[test]
    fn in_a_notebook_of_format_2_fails_without_blocking_and_names_setup() {
        let repository = with_rules();
        failed_naming_setup(&run(&repository, &["hook"], &session_start(&repository)));
    }

    #[test]
    fn outside_a_notebook_fails_without_blocking_and_names_setup() {
        let repository = Repository::new();
        fs::remove_dir_all(repository.root().join(".agent-notebook")).unwrap();
        failed_naming_setup(&run(&repository, &["hook"], &session_start(&repository)));
    }

    #[test]
    fn on_input_that_is_not_an_event_fails_without_blocking_and_names_setup() {
        let repository = of_format_1();
        failed_naming_setup(&run(&repository, &["hook"], b"not an event"));
    }
}

mod a_prompt {
    use super::*;

    fn asking(repository: &Repository, prompt: &str) -> Value {
        let mut event = event(repository, "user-prompt-submit");
        event["prompt"] = json!(prompt);
        event
    }

    #[test]
    fn gives_nothing_unless_the_settings_switch_the_lines_on() {
        let repository = with_rules();
        let event = asking(&repository, "does the index export one module?");
        let output = repository.hook(&event);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[test]
    fn gives_the_records_whose_names_and_titles_it_shares_words_with_once_in_a_session() {
        let repository = with_rules();
        with_prompt_lines(&repository);
        let event = asking(&repository, "does the index export one module?");
        assert_eq!(
            added(&repository.hook(&event), &event),
            "agent-notebook: 1 record matches this message
  decision.index-exports-one-module: The index exports one module
`anb show <name>` prints a record."
        );
        assert_eq!(added(&repository.hook(&event), &event), "");
    }

    #[test]
    fn leaves_out_a_record_the_first_touch_of_a_file_gave() {
        let repository = with_rules();
        with_prompt_lines(&repository);
        repository.hook(&touching(&repository, "edit", "src/index.ts"));
        let event = asking(&repository, "does the index export one module?");
        assert_eq!(added(&repository.hook(&event), &event), "");
    }
}

const FIRST_TOUCH: &str = "agent-notebook: 1 decision is bound to src/index.ts
  decision  decision.index-exports-one-module: The index exports one module
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.index-exports-one-module.md";

mod a_first_touch {
    use super::*;

    #[test]
    fn by_read_edit_or_write_gives_the_records_bound_to_the_file_once_in_a_session() {
        for tool in ["read", "edit", "write"] {
            let repository = with_rules();
            let event = touching(&repository, tool, "src/index.ts");
            assert_eq!(
                added(&repository.hook(&event), &event),
                FIRST_TOUCH,
                "{tool}"
            );
            assert_eq!(added(&repository.hook(&event), &event), "", "{tool}");
        }
    }

    #[test]
    fn is_given_again_after_the_session_is_cleared_or_compacted() {
        for source in ["clear", "compact"] {
            let repository = with_rules();
            let start = event(&repository, &format!("session-start-{source}"));
            let mut touch = touching(&repository, "read", "src/index.ts");
            touch["session_id"] = start["session_id"].clone();
            repository.hook(&touch);
            repository.hook(&start);
            assert_eq!(
                added(&repository.hook(&touch), &touch),
                FIRST_TOUCH,
                "{source}"
            );
        }
    }

    #[test]
    fn by_notebook_edit_gives_nothing() {
        let repository = with_rules();
        let mut event = touching(&repository, "edit", "src/index.ts");
        event["tool_name"] = json!("NotebookEdit");
        assert_eq!(added(&repository.hook(&event), &event), "");
    }

    #[test]
    fn is_not_given_again_after_the_session_is_resumed() {
        let repository = with_rules();
        let touch = touching(&repository, "read", "src/index.ts");
        repository.hook(&touch);
        repository.hook(&event(&repository, "session-start-resume"));
        assert_eq!(added(&repository.hook(&touch), &touch), "");
    }
}

/// The event of a `tool` that runs `command` in the working directory
/// `directory`.
fn running_in(directory: &Path, tool: &str, command: &str) -> Value {
    json!({
        "session_id": "6f1d2c3b-0a9e-4b8d-a7c6-5e4f3a2b1c0d",
        "transcript_path": "/home/user/.claude/projects/-home-user-my-project/6f1d2c3b-0a9e-4b8d-a7c6-5e4f3a2b1c0d.jsonl",
        "cwd": directory,
        "permission_mode": "default",
        "hook_event_name": "PreToolUse",
        "tool_name": tool,
        "tool_input": { "command": command, "description": "Look at the code" },
        "tool_use_id": "toolu_01Qm7Yh2Vn4Kd8Tr5Wc3Xp9L"
    })
}

/// The event of a Bash call that runs `command` at the root of
/// `repository`.
fn running(repository: &Repository, command: &str) -> Value {
    running_in(repository.root(), "Bash", command)
}

/// The event of a Grep call over `path`, or over the working directory
/// when `path` is `None`.
fn searching(repository: &Repository, path: Option<&Path>) -> Value {
    let mut input = json!({ "pattern": "export", "output_mode": "content" });
    if let Some(path) = path {
        input["path"] = json!(path);
    }
    json!({
        "session_id": "6f1d2c3b-0a9e-4b8d-a7c6-5e4f3a2b1c0d",
        "cwd": repository.root(),
        "hook_event_name": "PreToolUse",
        "tool_name": "Grep",
        "tool_input": input,
        "tool_use_id": "toolu_01Hc5Rb8Zt2Mw6Lq9Nd4Jf7S"
    })
}

/// Makes the notebook of `repository` unreadable with a note that is not
/// UTF-8, so that a hook which opens it prints the line that says so.
fn break_a_note(repository: &Repository) {
    fs::create_dir_all(repository.root().join(".agent-notebook/notes")).unwrap();
    fs::write(
        repository
            .root()
            .join(".agent-notebook/notes/note.broken.md"),
        b"---\ntitle: \xff\n---\n",
    )
    .unwrap();
}

/// Binds a decision to the directory `src` itself, which a hook that
/// took a directory for a file would deliver.
fn bind_to_the_source_directory(repository: &Repository) {
    repository.record(
        ".agent-notebook/decisions/decision.sources-stay-in-typescript.md",
        "Sources stay in TypeScript",
        "2026-12-02",
        "paths:\n  - src\n",
        "",
    );
}

mod a_shell_command {
    use super::*;

    #[test]
    fn gives_the_records_bound_to_a_file_it_names_once_in_a_session() {
        let repository = with_rules();
        let event = running(&repository, "grep -n export src/index.ts");
        assert_eq!(added(&repository.hook(&event), &event), FIRST_TOUCH);
        assert_eq!(added(&repository.hook(&event), &event), "");
    }

    #[test]
    fn names_a_file_in_quotes_and_not_one_that_does_not_exist() {
        let repository = with_rules();
        repository.record(
            ".agent-notebook/decisions/decision.reports-are-written-by-the-job.md",
            "Reports are written by the nightly job",
            "2026-12-02",
            "paths:\n  - out.txt\n",
            "",
        );
        let event = running(&repository, "cat 'src/index.ts' > out.txt");
        assert_eq!(added(&repository.hook(&event), &event), FIRST_TOUCH);
    }

    #[test]
    fn names_the_file_after_the_equals_sign_of_an_option() {
        let repository = with_rules();
        let event = running(&repository, "sed -n 1,5p --file=src/index.ts");
        assert_eq!(added(&repository.hook(&event), &event), FIRST_TOUCH);
    }

    #[test]
    fn naming_a_directory_gives_nothing_for_it_or_the_files_in_it() {
        let repository = with_rules();
        bind_to_the_source_directory(&repository);
        let output = repository.hook(&running(&repository, "grep -rn export src/"));
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[test]
    fn naming_no_file_prints_nothing_without_reading_the_notebook() {
        let repository = with_rules();
        break_a_note(&repository);
        let unreadable = repository.hook(&touching(&repository, "read", "src/index.ts"));
        assert_ne!(stdout(&unreadable), "", "the notebook cannot be read");
        let output = repository.hook(&running(&repository, "cargo test"));
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[test]
    fn reads_a_relative_path_from_the_working_directory_of_the_event() {
        let repository = with_rules();
        let event = running_in(&repository.root().join("src"), "Bash", "cat index.ts");
        assert_eq!(added(&repository.hook(&event), &event), FIRST_TOUCH);
    }

    #[test]
    fn does_not_follow_a_cd_inside_it() {
        let repository = with_rules();
        let event = running(&repository, "cd src && cat index.ts");
        assert_eq!(added(&repository.hook(&event), &event), "");
    }

    #[test]
    fn naming_a_file_outside_the_project_prints_nothing_without_reading_the_notebook() {
        let repository = with_rules();
        break_a_note(&repository);
        let elsewhere = TempDir::new().unwrap();
        fs::write(elsewhere.path().join("index.ts"), "export {};\n").unwrap();
        let named = elsewhere.path().join("index.ts");
        let output = repository.hook(&running(&repository, &format!("cat {}", named.display())));
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
    }

    #[test]
    fn in_powershell_names_a_file_by_a_path_with_backslashes() {
        let repository = with_rules();
        let event = running_in(repository.root(), "PowerShell", r"Get-Content src\index.ts");
        assert_eq!(added(&repository.hook(&event), &event), FIRST_TOUCH);
    }

    #[test]
    fn gives_nothing_when_the_settings_switch_the_first_touch_off() {
        let repository = with_rules();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[delivery]\nfirst-touch = false\n",
        );
        let event = running(&repository, "cat src/index.ts");
        assert_eq!(added(&repository.hook(&event), &event), "");
    }
}

mod a_search {
    use super::*;

    #[test]
    fn of_a_file_gives_the_records_bound_to_it() {
        let repository = with_rules();
        let event = searching(&repository, Some(&repository.root().join("src/index.ts")));
        assert_eq!(added(&repository.hook(&event), &event), FIRST_TOUCH);
    }

    #[test]
    fn of_a_directory_gives_nothing() {
        let repository = with_rules();
        bind_to_the_source_directory(&repository);
        let event = searching(&repository, Some(&repository.root().join("src")));
        assert_eq!(added(&repository.hook(&event), &event), "");
    }

    #[test]
    fn without_a_path_gives_nothing() {
        let repository = with_rules();
        let event = searching(&repository, None);
        assert_eq!(added(&repository.hook(&event), &event), "");
    }
}

/// Rules of the three kinds, each behind its own link in Claude Code: the
/// shared ones, the personal ones of this project, and those of the global
/// notebook in `home/`.
#[cfg(unix)]
mod rules {
    use super::*;
    use std::os::unix::fs::symlink;

    fn with_three_kinds_of_rules() -> Repository {
        let repository = with_rules();
        repository.record(
            ".agent-notebook/rules/decision.index-is-generated.md",
            "The index is generated",
            "2026-12-02",
            "paths:\n  - src/index.ts\n",
            "",
        );
        repository.record(
            ".agent-notebook/local/rules/decision.answer-in-short-sentences.md",
            "Answer in short sentences",
            "2026-12-02",
            "",
            "",
        );
        repository.write("home/.agent-notebook/config.toml", "format = 2\n");
        repository.record(
            "home/.agent-notebook/rules/decision.never-push.md",
            "Never push without a green test run",
            "2026-12-02",
            "",
            "",
        );
        repository
    }

    fn rules_delivered(repository: &Repository, setting: &str) {
        repository.write(
            ".agent-notebook/config.toml",
            &format!("format = 2\n\n[delivery]\nrules = \"{setting}\"\n"),
        );
    }

    fn link_shared(repository: &Repository) {
        fs::create_dir_all(repository.root().join(".claude/rules")).unwrap();
        symlink(
            "../../.agent-notebook/rules",
            repository.root().join(".claude/rules/agent-notebook"),
        )
        .unwrap();
    }

    fn link_local(repository: &Repository) {
        fs::create_dir_all(repository.root().join(".claude/rules")).unwrap();
        symlink(
            "../../.agent-notebook/local/rules",
            repository.root().join(".claude/rules/agent-notebook-local"),
        )
        .unwrap();
    }

    fn link_global(repository: &Repository) {
        let home = repository.root().join("home");
        fs::create_dir_all(home.join(".claude/rules")).unwrap();
        symlink(
            home.join(".agent-notebook/rules"),
            home.join(".claude/rules/agent-notebook"),
        )
        .unwrap();
    }

    /// The session-start text of a Claude Code session whose transcript is
    /// `transcript`, run with the home directory `home` in the repository.
    fn session_text_of(repository: &Repository, transcript: Option<&str>) -> String {
        let mut event = event(repository, "session-start-startup");
        match transcript {
            Some(path) => event["transcript_path"] = json!(path),
            None => {
                event.as_object_mut().unwrap().remove("transcript_path");
            }
        }
        added(
            &repository.hook_at_home(&event, &repository.root().join("home")),
            &event,
        )
    }

    /// The transcript of a session whose configuration directory is
    /// `directory` of the home directory.
    fn transcript_in(repository: &Repository, directory: &str) -> String {
        repository
            .root()
            .join("home")
            .join(directory)
            .join("projects/-home-user-my-project/b77fd00e.jsonl")
            .to_str()
            .unwrap()
            .to_owned()
    }

    fn session_text(repository: &Repository) -> String {
        session_text_of(repository, Some(&transcript_in(repository, ".claude")))
    }

    /// The link to the global notebook's rules in `directory` of the home
    /// directory.
    fn link_global_in(repository: &Repository, directory: &str) {
        let home = repository.root().join("home");
        fs::create_dir_all(home.join(directory).join("rules")).unwrap();
        symlink(
            home.join(".agent-notebook/rules"),
            home.join(directory).join("rules/agent-notebook"),
        )
        .unwrap();
    }

    #[test]
    fn behind_the_global_link_of_the_session_s_configuration_directory_are_left_out() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_local(&repository);
        link_global_in(&repository, "cc");
        assert_eq!(
            session_text_of(&repository, Some(&transcript_in(&repository, "cc"))),
            "agent-notebook: no current task"
        );
    }

    #[test]
    fn behind_a_global_link_in_another_configuration_directory_are_listed_and_both_are_named() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_local(&repository);
        link_global(&repository);
        assert_eq!(
            session_text_of(&repository, Some(&transcript_in(&repository, "cc"))),
            "agent-notebook: no current task

Your rules (1), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Never push without a green test run

1 link for rules is missing.
anb setup links the global notebook's rules into ~/.claude, not into ~/cc, where this session runs.
To link them there, run `anb setup --global --rules native --claude-config-dir ~/cc`."
        );
    }

    #[test]
    fn without_any_link_in_another_configuration_directory_are_listed_and_setup_is_named_for_the_repository_s_links()
     {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        assert_eq!(
            session_text_of(&repository, Some(&transcript_in(&repository, "cc"))),
            format!(
                "agent-notebook: no current task\n\n{SHARED}

Your rules (2), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Answer in short sentences
  Never push without a green test run

3 links for rules are missing. Run `anb setup` for the links in this repository.
anb setup links the global notebook's rules into ~/.claude, not into ~/cc, where this session runs.
To link them there, run `anb setup --global --rules native --claude-config-dir ~/cc`."
            )
        );
    }

    #[test]
    fn of_a_session_whose_configuration_directory_is_unknown_are_listed_and_no_link_is_missing() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_local(&repository);
        link_global(&repository);
        let unknown = [
            None,
            Some("relative/projects/p/s.jsonl".to_owned()),
            Some(
                repository
                    .root()
                    .join("home/.claude/sessions/s.jsonl")
                    .to_str()
                    .unwrap()
                    .to_owned(),
            ),
        ];
        for transcript in unknown {
            assert_eq!(
                session_text_of(&repository, transcript.as_deref()),
                "agent-notebook: no current task

Your rules (1), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Never push without a green test run",
                "{transcript:?}"
            );
        }
    }

    #[test]
    fn of_a_transcript_from_the_home_directory_are_judged_by_its_directory() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_local(&repository);
        link_global_in(&repository, "cc");
        assert_eq!(
            session_text_of(&repository, Some("~/cc/projects/p/s.jsonl")),
            "agent-notebook: no current task"
        );
    }

    const SHARED: &str = "Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Test a module in the one test file that carries its name
  Never ship an order before it is paid";

    #[test]
    fn are_listed_by_default_whoever_they_belong_to() {
        let repository = with_three_kinds_of_rules();
        assert_eq!(
            session_text(&repository),
            format!(
                "agent-notebook: no current task\n\n{SHARED}

Your rules (2), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Answer in short sentences
  Never push without a green test run"
            )
        );
    }

    #[test]
    fn are_left_out_when_the_settings_switch_them_off() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "off");
        assert_eq!(session_text(&repository), "agent-notebook: no current task");
        let event = touching(&repository, "read", "src/index.ts");
        assert_eq!(
            added(&repository.hook(&event), &event),
            "agent-notebook: 1 decision is bound to src/index.ts
  decision.index-exports-one-module: The index exports one module
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.index-exports-one-module.md"
        );
    }

    #[test]
    fn bound_to_a_path_are_left_out_of_what_a_prompt_brings_when_the_settings_switch_them_off() {
        let repository = with_three_kinds_of_rules();
        with_prompt_lines(&repository);
        let mut event = event(&repository, "user-prompt-submit");
        event["prompt"] = json!("is the index generated?");
        let listed = added(&repository.hook(&event), &event);
        assert!(listed.contains("decision.index-is-generated"), "{listed}");
        let repository = with_three_kinds_of_rules();
        with_prompt_lines(&repository);
        rules_delivered(&repository, "off");
        assert!(!added(&repository.hook(&event), &event).contains("decision.index-is-generated"));
    }

    #[test]
    fn behind_every_link_claude_code_loads_are_left_out() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_local(&repository);
        link_global(&repository);
        assert_eq!(session_text(&repository), "agent-notebook: no current task");
    }

    #[test]
    fn behind_the_shared_link_alone_leave_the_personal_ones_listed_and_name_the_missing_links() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        assert_eq!(
            session_text(&repository),
            "agent-notebook: no current task

Your rules (2), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Answer in short sentences
  Never push without a green test run

Run `anb setup`: 2 links for rules are missing.
The link to the global notebook's rules is missing from ~/.claude/rules/."
        );
    }

    #[test]
    fn of_no_kind_behind_a_missing_link_leave_that_link_unnamed() {
        let repository = with_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        assert_eq!(session_text(&repository), "agent-notebook: no current task");
    }

    #[test]
    fn of_a_global_notebook_that_holds_none_leave_its_missing_link_unnamed() {
        let repository = with_rules();
        repository.write("home/.agent-notebook/config.toml", "format = 2\n");
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_global(&repository);
        assert_eq!(
            session_text_of(&repository, Some(&transcript_in(&repository, "cc"))),
            "agent-notebook: no current task"
        );
    }

    #[test]
    fn that_name_a_path_count_behind_a_missing_link_as_the_others_do() {
        let repository = with_rules();
        repository.record(
            ".agent-notebook/local/rules/rule.the-index-is-mine-to-generate.md",
            "The index is mine to generate",
            "2026-12-02",
            "paths:\n  - src/index.ts\n",
            "",
        );
        rules_delivered(&repository, "native");
        link_shared(&repository);
        assert_eq!(
            session_text(&repository),
            "agent-notebook: no current task

Run `anb setup`: 1 link for rules is missing."
        );
    }

    #[test]
    fn behind_the_local_link_alone_leave_the_others_listed() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_local(&repository);
        assert_eq!(
            session_text(&repository),
            format!(
                "agent-notebook: no current task\n\n{SHARED}

Your rules (1), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Never push without a green test run

Run `anb setup`: 2 links for rules are missing.
The link to the global notebook's rules is missing from ~/.claude/rules/."
            )
        );
    }

    #[test]
    fn behind_the_global_link_alone_leave_the_others_listed() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_global(&repository);
        link_shared(&repository);
        assert_eq!(
            session_text(&repository),
            "agent-notebook: no current task

Your rules (1), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Answer in short sentences

Run `anb setup`: 1 link for rules is missing."
        );
    }

    #[test]
    fn behind_a_link_are_left_out_when_the_settings_list_rules() {
        let repository = with_three_kinds_of_rules();
        link_local(&repository);
        link_global(&repository);
        assert_eq!(
            session_text(&repository),
            format!("agent-notebook: no current task\n\n{SHARED}")
        );
    }

    #[test]
    fn bound_to_a_touched_file_are_left_out_behind_the_shared_link_and_the_decisions_stand_alone() {
        let repository = with_three_kinds_of_rules();
        rules_delivered(&repository, "native");
        link_shared(&repository);
        link_local(&repository);
        let event = touching(&repository, "write", "src/index.ts");
        assert_eq!(
            added(&repository.hook(&event), &event),
            "agent-notebook: 1 decision is bound to src/index.ts
  decision.index-exports-one-module: The index exports one module
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.index-exports-one-module.md"
        );
    }

    #[test]
    fn bound_to_a_touched_file_arrive_with_their_type_when_the_hook_lists_rules() {
        let repository = with_three_kinds_of_rules();
        let event = touching(&repository, "write", "src/index.ts");
        assert_eq!(
            added(&repository.hook(&event), &event),
            "agent-notebook: 2 records are bound to src/index.ts
  rule      decision.index-is-generated: The index is generated
  decision  decision.index-exports-one-module: The index exports one module
Read them before you change or explain what they describe: .agent-notebook/rules/decision.index-is-generated.md, .agent-notebook/decisions/decision.index-exports-one-module.md"
        );
    }
}

/// Claude Code's cap on one hook text, in characters.
const CAP: usize = 10_000;

/// `text`'s length as Claude Code counts it, in UTF-16 code units.
fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

mod a_text_over_the_cap {
    use super::*;

    #[test]
    fn gives_way_in_the_task_s_log_from_the_oldest_entry_and_keeps_every_rule() {
        let repository = with_rules();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[delivery]\ndeadline-ms = 10000\n\n[session-start]\nlog-entries = 3\n",
        );
        let entry = |word: &str, times: usize| format!("{word} ").repeat(times);
        repository.record(
            ".agent-notebook/tasks/task.long-log.md",
            "A task with a long log",
            "2026-12-01",
            "",
            &format!(
                "- 2026-12-01 Alice Baker: {}\n- 2026-12-02 Alice Baker: {}\n- 2026-12-03 Alice Baker: {}\n",
                entry("first", 800),
                entry("second", 800),
                entry("third", 2000)
            ),
        );
        assert!(repository.anb(&["start", "task.long-log"]).status.success());
        let event = event(&repository, "session-start-startup");
        let text = added(&repository.hook(&event), &event);
        assert!(length(&text) <= CAP, "{}", length(&text));
        assert!(
            !text.contains("first") && !text.contains("  Log entry"),
            "{text}"
        );
        let last = text
            .lines()
            .find(|line| {
                line.starts_with("  Last log entry (2026-12-03, Alice Baker): third third")
            })
            .expect(&text);
        assert!(last.ends_with('…'), "{last}");
        assert!(
            text.contains("\n  File: .agent-notebook/tasks/task.long-log.md\n"),
            "{text}"
        );
        assert!(
            text.ends_with(SESSION_START.split_once("\n\n").unwrap().1),
            "{text}"
        );
    }

    #[test]
    fn of_rules_lists_the_rules_up_to_the_cap_and_counts_the_rest() {
        let repository = Repository::new();
        let title = "A rule whose title states it in sixty characters, near enough";
        for rule in 0..200 {
            repository.record(
                &format!(".agent-notebook/rules/decision.rule-{rule:03}.md"),
                title,
                "2026-12-01",
                "",
                "",
            );
        }
        let event = event(&repository, "session-start-startup");
        let text = added(&repository.hook(&event), &event);
        assert!(length(&text) <= CAP, "{}", length(&text));
        let shown = text
            .lines()
            .filter(|line| line == &format!("  {title}"))
            .count();
        assert!(shown > 100, "{shown}");
        assert!(
            text.ends_with(&format!(
                "\n{} more rules: `anb list rules`\n\nCheck: 1 error. Run `anb check`.",
                200 - shown
            )),
            "{text}"
        );
    }

    #[test]
    fn of_a_first_touch_names_the_records_up_to_the_cap_and_leaves_the_rest_to_the_next_touch() {
        let repository = with_rules();
        let title = "A decision on the index whose title runs long ".repeat(10);
        for decision in 0..40 {
            repository.record(
                &format!(".agent-notebook/decisions/decision.index-{decision:02}.md"),
                &title,
                "2026-12-01",
                "paths:\n  - src/index.ts\n",
                "",
            );
        }
        let event = touching(&repository, "read", "src/index.ts");
        let first = added(&repository.hook(&event), &event);
        assert!(length(&first) <= CAP, "{}", length(&first));
        assert!(
            first.starts_with("agent-notebook: 41 records are bound to src/index.ts\n"),
            "{first}"
        );
        let named = |text: &str| {
            text.lines()
                .filter(|line| line.starts_with("  decision  "))
                .count()
        };
        let shown = named(&first);
        assert!(
            first.ends_with(&format!(
                "\n{} more records are bound here: `anb list --path src/index.ts`",
                41 - shown
            )),
            "{first}"
        );
        let second = added(&repository.hook(&event), &event);
        assert!(
            second.starts_with(&format!(
                "agent-notebook: {} records are bound to src/index.ts\n",
                41 - shown
            )),
            "{second}"
        );
    }
}
