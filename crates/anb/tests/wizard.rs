//! The wizard of `anb setup`: the questions it asks through the scripted
//! prompter, and the plan each set of answers gives. Each test runs in a
//! temporary git repository.

use anb::prompter::{Answer, Asked, Scripted};
use anb::setup::{self, Agent, Forge, Plan, Site};
use anb::wizard;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

struct Repository {
    dir: TempDir,
}

impl Repository {
    /// A git repository with nothing in it.
    fn new() -> Self {
        let repository = Repository {
            dir: TempDir::new().unwrap(),
        };
        let status = Command::new("git")
            .current_dir(repository.root())
            .args(["init", "--quiet", "--initial-branch=main"])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .unwrap();
        assert!(status.success());
        repository
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn site(&self) -> Site {
        Site {
            repository: self.root().to_path_buf(),
            notebook: self.root().join(".agent-notebook"),
            name: ".agent-notebook".to_owned(),
            home: None,
        }
    }

    /// Runs the wizard with `answers`: the plan it returns, and the
    /// prompter with what it was asked and shown.
    fn ask(&self, answers: Vec<Answer>) -> (Option<Plan>, Scripted) {
        let mut prompter = Scripted::new(answers);
        let plan = wizard::ask(&setup::found(self.root()), &self.site(), &mut prompter).unwrap();
        (plan, prompter)
    }

    /// The plan the command line `command` asks for in this repository.
    fn parsed(&self, command: &str) -> Plan {
        let words = shlex::split(command).unwrap();
        assert_eq!(words[..2], ["anb", "setup"], "{command}");
        let options = anb::cli::setup_options(&words[2..]).unwrap();
        setup::plan(&setup::found(self.root()), options)
    }
}

/// A repository that uses Claude Code, whose `CLAUDE.md` imports
/// `AGENTS.md`, Codex and GitHub Actions.
fn with_claude_codex_and_github() -> Repository {
    let repository = Repository::new();
    repository.write(".claude/settings.local.json", "{}\n");
    repository.write("CLAUDE.md", "# The shop\n\nRead @AGENTS.md first.\n");
    repository.write(
        "AGENTS.md",
        "# The shop\n\nRun `npm test` before a commit.\n",
    );
    repository.write(".codex/config.toml", "model = \"gpt-5\"\n");
    repository.write(".github/workflows/ci.yml", "name: CI\n");
    repository
}

const ENTER: Answer = Answer::Enter;

fn choose(positions: &[usize]) -> Answer {
    Answer::Choose(positions.to_vec())
}

mod the_closing_command {
    use super::*;

    #[test]
    fn after_four_presses_of_enter_names_the_agents_and_the_ci_found() {
        let repository = with_claude_codex_and_github();
        let (plan, prompter) = repository.ask(vec![ENTER, ENTER, ENTER, ENTER]);
        let plan = plan.unwrap();
        assert_eq!(plan.agents, [Agent::ClaudeCode, Agent::Codex]);
        assert_eq!(plan.forges, [Forge::Github]);
        assert_eq!(
            prompter.closed.as_deref(),
            Some("anb setup --agent claude-code --agent codex --ci github")
        );
    }

    #[test]
    fn parses_to_the_plan_the_wizard_returns_for_every_set_of_answers() {
        // The positions follow the order of the options: Claude Code, Codex,
        // Pi, another agent; the full level, the session level; GitHub
        // Actions, GitLab CI, the pre-push hook.
        let sets = [
            vec![ENTER, ENTER, ENTER, ENTER],
            vec![choose(&[]), choose(&[]), Answer::Yes],
            vec![choose(&[2]), choose(&[1]), choose(&[1, 2]), Answer::Yes],
            vec![choose(&[3]), choose(&[2]), Answer::Yes],
            vec![
                choose(&[0, 1, 2, 3]),
                choose(&[0]),
                choose(&[0, 1]),
                Answer::Yes,
            ],
        ];
        for answers in sets {
            let repository = with_claude_codex_and_github();
            let (plan, prompter) = repository.ask(answers.clone());
            let command = prompter.closed.expect("a closing command");
            assert_eq!(
                plan,
                Some(repository.parsed(&command)),
                "{answers:?}: {command}"
            );
        }
    }
}

mod the_found_note {
    use super::*;
    use anb::catalog;

    #[test]
    fn names_an_agent_as_the_question_about_agents_does() {
        let repository = Repository::new();
        repository.write("AGENTS.md", "# The shop\n");
        let (_, prompter) = repository.ask(vec![Answer::Cancel]);
        let (_, note) = &prompter.notes[0];
        let (name, _) = catalog::agent_option(Agent::AgentsMd);
        assert!(note.ends_with(name), "{note}");
    }
}

mod the_question_about_what_a_session_receives {
    use super::*;

    #[test]
    fn is_absent_when_the_one_agent_selected_runs_no_hooks() {
        let repository = with_claude_codex_and_github();
        let (_, prompter) = repository.ask(vec![choose(&[3]), ENTER, ENTER]);
        assert!(
            !prompter
                .asked
                .iter()
                .any(|asked| matches!(asked, Asked::One { .. })),
            "{:?}",
            prompter.asked
        );
    }

    #[test]
    fn is_absent_when_no_agent_is_selected() {
        let repository = with_claude_codex_and_github();
        let (plan, prompter) = repository.ask(vec![choose(&[]), ENTER, ENTER]);
        assert_eq!(prompter.asked.len(), 3, "{:?}", prompter.asked);
        assert_eq!(plan.unwrap().level, None);
    }

    #[test]
    fn is_asked_when_an_agent_with_hooks_is_selected() {
        let repository = with_claude_codex_and_github();
        let (_, prompter) = repository.ask(vec![choose(&[1]), ENTER, ENTER, ENTER]);
        assert_eq!(prompter.asked[1], Asked::One { selected: 0 });
    }
}

mod what_is_selected_when_a_question_appears {
    use super::*;

    #[test]
    fn the_agents_and_the_ci_found() {
        let repository = with_claude_codex_and_github();
        let (_, prompter) = repository.ask(vec![ENTER, ENTER, ENTER, ENTER]);
        assert_eq!(
            prompter.asked,
            [
                Asked::Several {
                    selected: vec![0, 1]
                },
                Asked::One { selected: 0 },
                Asked::Several { selected: vec![0] },
                Asked::Confirm,
            ]
        );
    }

    #[test]
    fn pi_and_gitlab_where_the_repository_uses_them() {
        let repository = Repository::new();
        repository.write(".pi/settings.json", "{}\n");
        repository.write(".gitlab-ci.yml", "stages: [test]\n");
        let (_, prompter) = repository.ask(vec![ENTER, ENTER, ENTER, ENTER]);
        assert_eq!(prompter.asked[0], Asked::Several { selected: vec![2] });
        assert_eq!(prompter.asked[2], Asked::Several { selected: vec![1] });
    }

    #[test]
    fn nothing_where_the_repository_uses_no_agent_and_no_ci() {
        let repository = Repository::new();
        let (plan, prompter) = repository.ask(vec![ENTER, ENTER, ENTER]);
        assert_eq!(prompter.asked[0], Asked::Several { selected: vec![] });
        assert_eq!(prompter.asked[1], Asked::Several { selected: vec![] });
        assert_eq!(
            prompter.closed.as_deref(),
            Some("anb setup --agent none --ci none")
        );
        assert!(plan.is_some());
    }

    #[test]
    fn the_session_level_where_the_settings_hold_it() {
        let repository = with_claude_codex_and_github();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[delivery]\nfirst-touch = false\nprompt = false\n",
        );
        let (plan, prompter) = repository.ask(vec![ENTER, ENTER, ENTER, ENTER]);
        assert_eq!(prompter.asked[1], Asked::One { selected: 1 });
        assert_eq!(plan.unwrap().level, None);
    }
}

mod a_level_the_settings_do_not_hold {
    use super::*;

    #[test]
    fn is_named_in_the_closing_command() {
        let repository = with_claude_codex_and_github();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[delivery]\nfirst-touch = false\nprompt = false\n",
        );
        let (plan, prompter) = repository.ask(vec![ENTER, choose(&[0]), ENTER, ENTER]);
        assert_eq!(plan.unwrap().level, Some(setup::Level::Full));
        assert_eq!(
            prompter.closed.as_deref(),
            Some("anb setup --agent claude-code --agent codex --level full --ci github")
        );
    }
}

mod a_cancel {
    use super::*;

    #[test]
    fn at_a_question_returns_no_plan() {
        let repository = with_claude_codex_and_github();
        let (plan, prompter) = repository.ask(vec![ENTER, Answer::Cancel]);
        assert_eq!(plan, None);
        assert_eq!(prompter.closed, None);
    }

    #[test]
    fn as_a_no_to_writing_the_files_returns_no_plan() {
        let repository = with_claude_codex_and_github();
        let (plan, prompter) = repository.ask(vec![ENTER, ENTER, ENTER, Answer::No]);
        assert_eq!(plan, None);
        assert_eq!(prompter.closed, None);
        assert!(prompter.cancelled.is_some());
    }

    #[test]
    fn writes_nothing() {
        let repository = with_claude_codex_and_github();
        repository.ask(vec![ENTER, ENTER, ENTER, Answer::No]);
        assert!(!repository.root().join(".agent-notebook").exists());
        assert!(!repository.root().join(".claude/settings.json").exists());
    }
}

mod without_a_terminal {
    use super::*;

    /// Runs `anb` with `args`, its standard streams pipes: what it printed,
    /// and every file of the repository with its text.
    fn run(args: &[&str]) -> (String, Vec<(String, String)>) {
        let repository = with_claude_codex_and_github();
        let home = TempDir::new().unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_anb"))
            .current_dir(repository.root())
            .args(args)
            .env("HOME", home.path())
            .env("ANB_FORMAT", "2")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("ANB_NOTEBOOK")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let mut files = Vec::new();
        collect(repository.root(), repository.root(), &mut files);
        files.sort();
        (String::from_utf8(output.stdout).unwrap(), files)
    }

    fn collect(root: &Path, directory: &Path, files: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if name == ".git" {
                continue;
            }
            if path.is_dir() {
                collect(root, &path, files);
            } else {
                files.push((name, fs::read_to_string(&path).unwrap()));
            }
        }
    }

    #[test]
    fn setup_installs_the_default_setup_as_yes_does() {
        assert_eq!(run(&["setup"]), run(&["setup", "--yes"]));
    }

    #[test]
    fn the_note_of_what_setup_writes_lists_min_version_as_yes_prints_it() {
        let line = format!("min-version = \"{}\"", env!("CARGO_PKG_VERSION"));
        let (_, prompter) = with_claude_codex_and_github().ask(vec![ENTER, ENTER, ENTER, ENTER]);
        let (title, note) = prompter.notes.last().unwrap();
        assert_eq!(title, "This setup writes");
        let settings = note
            .lines()
            .find(|row| row.starts_with(".agent-notebook/config.toml"))
            .unwrap();
        assert_eq!(
            settings
                .trim_start_matches(".agent-notebook/config.toml")
                .trim(),
            line
        );
        let (printed, _) = run(&["setup", "--yes"]);
        assert!(
            printed.contains(&format!(
                "       Wrote .agent-notebook/config.toml\n             {line}\n"
            )),
            "{printed}"
        );
    }
}

/// The wizard run by the binary in a pseudo-terminal, its screens read
/// through a terminal emulator with colour removed.
#[cfg(unix)]
mod on_a_terminal {
    use super::*;
    use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
    use std::io::{Read, Write};
    use std::num::NonZeroU16;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    const ROWS: u16 = 60;

    /// `anb setup` running in a terminal `columns` wide.
    struct Terminal {
        columns: u16,
        output: Arc<Mutex<Vec<u8>>>,
        input: Box<dyn Write + Send>,
        child: Box<dyn Child + Send + Sync>,
        _master: Box<dyn MasterPty + Send>,
        _home: TempDir,
    }

    impl Terminal {
        fn open(repository: &Repository, columns: u16, no_color: Option<&str>) -> Terminal {
            Terminal::start(
                repository,
                columns,
                no_color,
                &[env!("CARGO_BIN_EXE_anb"), "setup"],
            )
        }

        /// `argv` running in a terminal `columns` wide.
        fn start(
            repository: &Repository,
            columns: u16,
            no_color: Option<&str>,
            argv: &[&str],
        ) -> Terminal {
            let pair = native_pty_system()
                .openpty(PtySize {
                    rows: ROWS,
                    cols: columns,
                    pixel_width: 0,
                    pixel_height: 0,
                })
                .unwrap();
            let home = TempDir::new().unwrap();
            let mut command = CommandBuilder::new(argv[0]);
            command.args(&argv[1..]);
            command.cwd(repository.root());
            command.env("HOME", home.path());
            command.env("TERM", "xterm-256color");
            command.env("ANB_FORMAT", "2");
            command.env("GIT_CONFIG_NOSYSTEM", "1");
            command.env_remove("ANB_NOTEBOOK");
            command.env_remove("CLICOLOR_FORCE");
            match no_color {
                Some(value) => command.env("NO_COLOR", value),
                None => command.env_remove("NO_COLOR"),
            }
            let child = pair.slave.spawn_command(command).unwrap();
            drop(pair.slave);
            let output = Arc::new(Mutex::new(Vec::new()));
            let mut reader = pair.master.try_clone_reader().unwrap();
            let sink = Arc::clone(&output);
            std::thread::spawn(move || {
                let mut buffer = [0; 4096];
                while let Ok(read) = reader.read(&mut buffer) {
                    if read == 0 {
                        break;
                    }
                    sink.lock().unwrap().extend_from_slice(&buffer[..read]);
                }
            });
            Terminal {
                columns,
                output,
                input: pair.master.take_writer().unwrap(),
                child,
                _master: pair.master,
                _home: home,
            }
        }

        fn bytes(&self) -> Vec<u8> {
            self.output.lock().unwrap().clone()
        }

        /// The screen, each row without its trailing spaces, and without
        /// the empty rows below the last.
        fn screen(&self) -> String {
            let mut parser = vt100::Parser::new(
                NonZeroU16::new(ROWS).unwrap(),
                NonZeroU16::new(self.columns).unwrap(),
                0,
            );
            parser.process(&self.bytes());
            let rows: Vec<String> = parser
                .screen()
                .contents()
                .lines()
                .map(|row| row.trim_end().to_owned())
                .collect();
            rows.join("\n").trim_end().to_owned()
        }

        /// Waits until `ready` holds for the screen, for at most ten
        /// seconds, and answers with the screen.
        fn wait_for(&self, ready: impl Fn(&str) -> bool) -> String {
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                let screen = self.screen();
                if ready(&screen) || Instant::now() > deadline {
                    return screen;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }

        /// Whether the terminal broke a line the program wrote because it
        /// ran past the last column.
        fn wrapped(&self) -> bool {
            let mut parser = vt100::Parser::new(
                NonZeroU16::new(ROWS).unwrap(),
                NonZeroU16::new(self.columns).unwrap(),
                0,
            );
            parser.process(&self.bytes());
            (0..ROWS).any(|row| parser.screen().row_wrapped(row))
        }

        fn press(&mut self, keys: &str) {
            self.input.write_all(keys.as_bytes()).unwrap();
            self.input.flush().unwrap();
        }

        /// Waits for the process to end and answers with its exit code.
        fn exit_code(&mut self) -> u32 {
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if let Some(status) = self.child.try_wait().unwrap() {
                    return status.exit_code();
                }
                assert!(Instant::now() < deadline, "{}", self.screen());
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }

    impl Drop for Terminal {
        fn drop(&mut self) {
            let _ = self.child.kill();
        }
    }

    const ENTER: &str = "\r";
    const ESC: &str = "\x1b";
    const CTRL_C: &str = "\x03";

    const FIRST_QUESTION: &str = "\
┌  agent-notebook setup
│
◇  Found in this repository ────────────╮
│                                       │
│  .claude/             Claude Code     │
│  .codex/              Codex           │
│  .github/workflows/   GitHub Actions  │
├───────────────────────────────────────╯
│
◆  Which agents receive the notebook?
│  ◼ Claude Code (hooks, the skill, a block in CLAUDE.md)
│  ◼ Codex
│  ◻ Pi
│  ◻ Another agent that reads AGENTS.md
└";

    /// The screen after four presses of Enter, whose note names the
    /// `min-version` this anb writes.
    fn after_four_presses_of_enter() -> String {
        let min_version = format!("min-version = \"{}\"", env!("CARGO_PKG_VERSION"));
        format!(
            "\
┌  agent-notebook setup
│
◇  Found in this repository ────────────╮
│                                       │
│  .claude/             Claude Code     │
│  .codex/              Codex           │
│  .github/workflows/   GitHub Actions  │
├───────────────────────────────────────╯
│
◇  Which agents receive the notebook?
│  Claude Code
│  Codex
│
◇  What does a session receive?
│  Session start, first touch and prompt
│
◇  Where does the check run?
│  GitHub Actions
│
◇  This setup writes ─────────────────────────────────────────────────────────────────╮
│                                                                                     │
│  .agent-notebook/config.toml            {min_version:<42}  │
│  .agent-notebook/.gitignore                                                         │
│  .claude/settings.json                  3 hook entries; the rest of the file stays  │
│  .claude/skills/anb/                                                                │
│  .codex/hooks.json                      3 hook entries; the rest of the file stays  │
│  .agents/skills/anb/                                                                │
│  AGENTS.md                              one block between two markers               │
│  .github/workflows/agent-notebook.yml                                               │
├─────────────────────────────────────────────────────────────────────────────────────╯
│
◇  Write these files?
│  Yes
│
└  anb setup --agent claude-code --agent codex --ci github"
        )
    }

    const CANCELLED: &str = "\
┌  agent-notebook setup
│
◇  Found in this repository ────────────╮
│                                       │
│  .claude/             Claude Code     │
│  .codex/              Codex           │
│  .github/workflows/   GitHub Actions  │
├───────────────────────────────────────╯
│
■  Which agents receive the notebook?
│  Claude Code
│  Codex
└  Operation cancelled.";

    fn opens_with_what_it_found_and_the_first_question(no_color: bool) {
        let repository = with_claude_codex_and_github();
        let terminal = Terminal::open(&repository, 100, no_color.then_some("1"));
        assert_eq!(
            terminal.wait_for(|screen| screen == FIRST_QUESTION),
            FIRST_QUESTION
        );
    }

    fn after_four_presses_of_enter_closes_with_the_command_then_its_replies(no_color: bool) {
        let repository = with_claude_codex_and_github();
        let mut terminal = Terminal::open(&repository, 100, no_color.then_some("1"));
        for question in [
            "◆  Which agents",
            "◆  What does a session",
            "◆  Where does the check",
            "◆  Write these files?",
        ] {
            terminal.wait_for(|screen| screen.contains(question));
            terminal.press(ENTER);
        }
        assert_eq!(terminal.exit_code(), 0);
        let expected = after_four_presses_of_enter();
        let screen = terminal.screen();
        assert_eq!(
            screen.get(..expected.len()),
            Some(expected.as_str()),
            "{screen}"
        );
        assert!(
            screen.ends_with("       Wrote .github/workflows/agent-notebook.yml"),
            "{screen}"
        );
        assert!(repository.root().join(".claude/settings.json").exists());
    }

    fn a_cancel_at_the_first_question_writes_nothing_and_exits_with_2(no_color: bool) {
        let repository = with_claude_codex_and_github();
        let mut terminal = Terminal::open(&repository, 100, no_color.then_some("1"));
        terminal.wait_for(|screen| screen == FIRST_QUESTION);
        terminal.press(ESC);
        assert_eq!(terminal.exit_code(), 2);
        assert_eq!(terminal.screen(), CANCELLED);
        assert!(!repository.root().join(".agent-notebook").exists());
    }

    #[test]
    fn opens_with_what_it_found_and_the_first_question_selected_as_found() {
        opens_with_what_it_found_and_the_first_question(false);
    }

    #[test]
    fn after_four_presses_of_enter_draws_the_answers_and_the_closing_command() {
        after_four_presses_of_enter_closes_with_the_command_then_its_replies(false);
    }

    #[test]
    fn a_cancel_draws_the_cancelled_question_writes_nothing_and_exits_with_2() {
        a_cancel_at_the_first_question_writes_nothing_and_exits_with_2(false);
    }

    #[test]
    fn ctrl_c_at_a_question_cancels_as_esc_does() {
        let repository = with_claude_codex_and_github();
        let mut terminal = Terminal::open(&repository, 100, None);
        terminal.wait_for(|screen| screen == FIRST_QUESTION);
        terminal.press(CTRL_C);
        assert_eq!(terminal.exit_code(), 2);
        assert_eq!(terminal.screen(), CANCELLED);
        assert!(!repository.root().join(".agent-notebook").exists());
    }

    #[test]
    fn no_to_writing_the_files_writes_nothing_and_exits_with_2() {
        let repository = with_claude_codex_and_github();
        let mut terminal = Terminal::open(&repository, 100, None);
        for question in [
            "◆  Which agents",
            "◆  What does a session",
            "◆  Where does the check",
        ] {
            terminal.wait_for(|screen| screen.contains(question));
            terminal.press(ENTER);
        }
        terminal.wait_for(|screen| screen.contains("◆  Write these files?"));
        terminal.press("n");
        assert_eq!(terminal.exit_code(), 2);
        let screen = terminal.screen();
        assert!(
            screen.ends_with("◇  Write these files?\n│  No\n│\n└  Operation cancelled."),
            "{screen}"
        );
        assert!(!repository.root().join(".agent-notebook").exists());
    }

    /// `anb setup` with these words after it, run by a shell in the
    /// terminal.
    fn shell(repository: &Repository, words: &str) -> Terminal {
        Terminal::start(
            repository,
            100,
            None,
            &[
                "sh",
                "-c",
                &format!("exec \"$0\" setup {words}"),
                env!("CARGO_BIN_EXE_anb"),
            ],
        )
    }

    #[test]
    fn with_standard_error_not_a_terminal_installs_as_yes_does() {
        let repository = with_claude_codex_and_github();
        let mut terminal = shell(&repository, "2>/dev/null");
        assert_eq!(terminal.exit_code(), 0, "{}", terminal.screen());
        assert!(
            terminal
                .screen()
                .starts_with("       Found .claude/, .codex/, .github/workflows/")
        );
    }

    #[test]
    fn with_json_prints_the_reply_and_asks_nothing() {
        let repository = with_claude_codex_and_github();
        let mut terminal = shell(&repository, "--json");
        assert_eq!(terminal.exit_code(), 0, "{}", terminal.screen());
        assert!(terminal.screen().starts_with('{'), "{}", terminal.screen());
    }

    #[test]
    fn enter_with_no_agent_selected_answers_none_and_moves_on() {
        let repository = Repository::new();
        let mut terminal = Terminal::open(&repository, 100, None);
        terminal.wait_for(|screen| screen.contains("◆  Which agents"));
        terminal.press(ENTER);
        let screen = terminal.wait_for(|screen| screen.contains("◆  Where does the check"));
        assert!(screen.contains("◆  Where does the check run?"), "{screen}");
    }

    mod narrower_than_the_widest_note {
        use super::*;

        const COLUMNS: u16 = 60;

        #[test]
        fn keeps_every_line_inside_the_terminal_and_every_file_whole() {
            let repository = with_claude_codex_and_github();
            let mut terminal = Terminal::open(&repository, COLUMNS, None);
            for question in [
                "◆  Which agents",
                "◆  What does a session",
                "◆  Where does the check",
            ] {
                terminal.wait_for(|screen| screen.contains(question));
                terminal.press(ENTER);
            }
            let screen = terminal.wait_for(|screen| screen.contains("◆  Write these files?"));
            assert!(
                screen
                    .lines()
                    .all(|row| row.chars().count() <= usize::from(COLUMNS)),
                "{screen}"
            );
            assert!(!terminal.wrapped(), "{screen}");
            for file in [
                ".agent-notebook/config.toml",
                ".claude/settings.json",
                ".github/workflows/agent-notebook.yml",
            ] {
                assert!(screen.contains(file), "{file}: {screen}");
            }
        }
    }

    mod with_no_color {
        use super::*;

        #[test]
        fn draws_the_same_screens() {
            opens_with_what_it_found_and_the_first_question(true);
            after_four_presses_of_enter_closes_with_the_command_then_its_replies(true);
            a_cancel_at_the_first_question_writes_nothing_and_exits_with_2(true);
        }

        /// Whether `bytes` hold a select graphic rendition sequence, which
        /// sets colour and the other attributes of text.
        fn styled(bytes: &[u8]) -> bool {
            bytes.windows(2).enumerate().any(|(start, pair)| {
                pair == b"\x1b["
                    && bytes[start + 2..]
                        .iter()
                        .find(|byte| !(byte.is_ascii_digit() || **byte == b';'))
                        == Some(&b'm')
            })
        }

        #[test]
        fn writes_no_colour() {
            let repository = with_claude_codex_and_github();
            let terminal = Terminal::open(&repository, 100, Some("1"));
            terminal.wait_for(|screen| screen == FIRST_QUESTION);
            assert!(!styled(&terminal.bytes()));
        }

        #[test]
        fn empty_leaves_the_colour_on_as_in_every_other_output() {
            let repository = with_claude_codex_and_github();
            let terminal = Terminal::open(&repository, 100, Some(""));
            terminal.wait_for(|screen| screen == FIRST_QUESTION);
            assert!(styled(&terminal.bytes()));
        }

        #[test]
        fn and_without_it_the_terminal_gets_colour() {
            let repository = with_claude_codex_and_github();
            let terminal = Terminal::open(&repository, 100, None);
            terminal.wait_for(|screen| screen == FIRST_QUESTION);
            assert!(styled(&terminal.bytes()));
        }
    }
}
