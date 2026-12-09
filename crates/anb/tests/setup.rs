//! `anb setup`: what it finds in a repository, what it writes into the
//! files other tools share with it, and how it takes all of it out again.
//! Each test runs in a temporary git repository with a home directory of
//! its own.

use anb::setup::{self, Agent, Forge};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

struct Repository {
    dir: TempDir,
    home: TempDir,
}

impl Repository {
    /// A git repository with no notebook.
    fn new() -> Self {
        let repository = Repository {
            dir: TempDir::new().unwrap(),
            home: TempDir::new().unwrap(),
        };
        repository.git(&["init", "--quiet", "--initial-branch=main"]);
        repository.git(&["config", "user.name", "Alice Baker"]);
        repository.git(&["config", "user.email", "alice@example.com"]);
        repository
    }

    /// A directory with no notebook and no `.git` in it or above it.
    fn outside_git() -> Self {
        Repository {
            dir: TempDir::new().unwrap(),
            home: TempDir::new().unwrap(),
        }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path)).unwrap()
    }

    fn exists(&self, path: &str) -> bool {
        fs::symlink_metadata(self.root().join(path)).is_ok()
    }

    /// Removes the link to a directory at `path` as a person on this
    /// system does: Windows keeps such a link as a directory entry, which
    /// `rmdir` takes out, and Unix as a file, which `rm` takes out.
    fn remove_link(&self, path: &str) {
        let link = self.root().join(path);
        if cfg!(windows) {
            fs::remove_dir(link).unwrap();
        } else {
            fs::remove_file(link).unwrap();
        }
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(self.root())
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", self.home.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    fn anb(&self, args: &[&str]) -> Output {
        self.command(args).output().expect("the binary runs")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_anb"));
        command
            .current_dir(self.root())
            .args(args)
            .env("HOME", self.home.path())
            .env("USERPROFILE", self.home.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("ANB_NOTEBOOK")
            .env_remove("NO_COLOR")
            .env_remove("CLAUDE_CONFIG_DIR");
        command
    }

    /// Makes `directory` of the home directory a configuration directory
    /// of Claude Code: one that holds the `.claude.json` Claude Code
    /// creates when it first starts there.
    fn claude_started_in(&self, directory: &str) {
        let directory = self.home.path().join(directory);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join(".claude.json"), "{}\n").unwrap();
    }

    /// Makes `~/.claude` Claude Code's configuration directory as it is
    /// without `CLAUDE_CONFIG_DIR`: `.claude.json` lies beside it.
    fn claude_started(&self) {
        fs::write(self.home.path().join(".claude.json"), "{}\n").unwrap();
    }

    /// The global notebook's settings file.
    fn global_settings(&self) -> String {
        fs::read_to_string(self.home.path().join(".agent-notebook/config.toml")).unwrap()
    }

    /// Runs `anb` and expects it to succeed.
    fn setup(&self, args: &[&str]) -> String {
        let output = self.anb(args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        stdout(&output)
    }

    /// Commits every change.
    fn commit(&self) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--no-gpg-sign", "--message", "work"]);
    }

    /// Every file under the repository but git's own, with `/` between
    /// the parts of its path.
    fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        collect(self.root(), self.root(), &mut files);
        files.sort();
        files
    }
}

fn collect(root: &Path, directory: &Path, files: &mut Vec<String>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if name == ".git" {
            continue;
        }
        if path.is_dir() && !path.is_symlink() {
            collect(root, &path, files);
        } else {
            files.push(name);
        }
    }
}

/// The version of this anb, which setup writes as `min-version`.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The team's settings as setup writes them into a new notebook, then
/// `rest`.
fn settings(rest: &str) -> String {
    format!("format = 2\nmin-version = \"{VERSION}\"\n{rest}")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// The code of the refusal a command printed, from `error[code]: ...`.
fn refusal(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let headline = stderr(output).lines().next().unwrap_or_default().to_owned();
    headline
        .split_once('[')
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(code, _)| code.to_owned())
        .unwrap_or(headline)
}

mod what_it_finds {
    use super::*;

    fn found_in(files: &[&str]) -> (Vec<Agent>, Vec<Forge>) {
        let repository = Repository::new();
        for file in files {
            repository.write(file, "");
        }
        let found = setup::found(&setup::Site {
            repository: repository.root().to_path_buf(),
            notebook: repository.root().join(".agent-notebook"),
            name: ".agent-notebook".to_owned(),
            home: None,
            claude_config_dir: None,
        });
        (found.agents, found.forges)
    }

    #[test]
    fn a_claude_directory_is_claude_code() {
        assert_eq!(found_in(&[".claude/settings.json"]).0, [Agent::ClaudeCode]);
    }

    #[test]
    fn a_claude_md_is_claude_code() {
        assert_eq!(found_in(&["CLAUDE.md"]).0, [Agent::ClaudeCode]);
    }

    #[test]
    fn a_codex_directory_is_codex() {
        assert_eq!(found_in(&[".codex/config.toml"]).0, [Agent::Codex]);
    }

    #[test]
    fn a_pi_directory_is_pi() {
        assert_eq!(found_in(&[".pi/settings.json"]).0, [Agent::Pi]);
    }

    #[test]
    fn agents_md_alone_is_an_agent_that_reads_it() {
        assert_eq!(found_in(&["AGENTS.md"]).0, [Agent::AgentsMd]);
    }

    #[test]
    fn agents_md_beside_an_agent_s_directory_is_that_agent_alone() {
        assert_eq!(
            found_in(&["AGENTS.md", ".codex/config.toml"]).0,
            [Agent::Codex]
        );
    }

    #[test]
    fn a_github_workflows_directory_is_github_actions() {
        assert_eq!(found_in(&[".github/workflows/ci.yml"]).1, [Forge::Github]);
    }

    #[test]
    fn a_gitlab_ci_file_is_gitlab_ci() {
        assert_eq!(found_in(&[".gitlab-ci.yml"]).1, [Forge::Gitlab]);
    }

    #[test]
    fn nothing_in_an_empty_repository() {
        assert_eq!(found_in(&[]), (vec![], vec![]));
    }
}

mod in_a_repository_with_nothing_to_install_into {
    use super::*;

    #[test]
    fn creates_the_notebook_alone() {
        let repository = Repository::new();
        repository.setup(&["setup", "--yes"]);
        assert_eq!(
            repository.files(),
            [".agent-notebook/.gitignore", ".agent-notebook/config.toml"]
        );
        assert_eq!(repository.read(".agent-notebook/config.toml"), settings(""));
        assert_eq!(repository.read(".agent-notebook/.gitignore"), "local/\n");
    }

    #[test]
    fn prints_one_line_that_names_agent_and_ci() {
        let repository = Repository::new();
        let printed = repository.setup(&["setup", "--yes"]);
        let naming: Vec<&str> = printed
            .lines()
            .filter(|line| line.contains("--agent") && line.contains("--ci"))
            .collect();
        assert_eq!(naming.len(), 1, "{printed}");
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

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

mod the_default_setup {
    use super::*;

    #[test]
    fn prints_what_it_found_and_each_file_it_wrote() {
        let repository = with_claude_codex_and_github();
        assert_eq!(
            repository.setup(&["setup", "--yes"]),
            format!(
                "       Found .claude/, .codex/, .github/workflows/
       Wrote .agent-notebook/config.toml
             min-version = \"{VERSION}\"
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
   Unchanged CLAUDE.md
             it imports AGENTS.md
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
"
            )
        );
    }

    #[test]
    fn installs_the_hooks_the_skill_and_the_block_for_each_agent_found() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        let claude = json(&repository.read(".claude/settings.json"));
        let codex = json(&repository.read(".codex/hooks.json"));
        for (settings, command) in [
            (claude, "anb hook --agent claude-code"),
            (codex, "anb hook --agent codex"),
        ] {
            for event in ["SessionStart", "PreToolUse"] {
                assert_eq!(
                    settings["hooks"][event][0]["hooks"][0]["command"], command,
                    "{event}"
                );
            }
            assert_eq!(settings["hooks"].get("UserPromptSubmit"), None);
        }
        assert!(repository.exists(".claude/skills/anb/SKILL.md"));
        assert!(repository.exists(".agents/skills/anb/SKILL.md"));
        assert!(
            repository
                .read("AGENTS.md")
                .contains("<!-- agent-notebook:begin -->")
        );
        assert_eq!(
            repository.read("CLAUDE.md"),
            "# The shop\n\nRead @AGENTS.md first.\n"
        );
    }

    #[test]
    fn writes_the_github_job_that_runs_the_check_of_this_anb() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        assert_eq!(
            repository.read(".github/workflows/agent-notebook.yml"),
            format!(
                "name: agent-notebook
on: [pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - run: npx --yes @supolka/agent-notebook@{} check --output-format github
",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn run_again_changes_nothing() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        let files: Vec<(String, String)> = repository
            .files()
            .into_iter()
            .map(|file| {
                let text = repository.read(&file);
                (file, text)
            })
            .collect();
        let again = repository.setup(&["setup", "--yes"]);
        for (file, text) in files {
            assert_eq!(repository.read(&file), text, "{file}");
        }
        assert!(
            again.lines().skip(1).all(|line| !line.contains("Wrote")),
            "{again}"
        );
    }

    #[test]
    fn run_again_leaves_out_a_ci_job_the_team_declined() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--ci", "none"]);
        repository.setup(&["setup", "--agent", "codex"]);
        assert!(!repository.exists(".github/workflows/agent-notebook.yml"));
    }

    #[test]
    fn writes_the_gitlab_job_and_names_the_line_the_pipeline_needs() {
        let repository = Repository::new();
        repository.write(".gitlab-ci.yml", "stages: [test]\n");
        let printed = repository.setup(&["setup", "--yes"]);
        assert_eq!(
            repository.read(".gitlab/agent-notebook.yml"),
            format!(
                "agent-notebook:
  image: node:lts
  variables:
    GIT_DEPTH: \"0\"
  script:
    - npx --yes @supolka/agent-notebook@{} check --output-format gitlab --output-file gl-code-quality-report.json
  artifacts:
    when: always
    reports:
      codequality: gl-code-quality-report.json
",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert!(
            printed.contains("include: .gitlab/agent-notebook.yml"),
            "{printed}"
        );
        assert_eq!(repository.read(".gitlab-ci.yml"), "stages: [test]\n");
    }
}

mod the_hook_entries {
    use super::*;

    fn matchers(repository: &Repository) -> [serde_json::Value; 2] {
        [".claude/settings.json", ".codex/hooks.json"]
            .map(|file| json(&repository.read(file))["hooks"]["PreToolUse"][0]["matcher"].clone())
    }

    #[test]
    fn match_the_tools_that_name_a_file_in_each_agent() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        assert_eq!(
            matchers(&repository),
            ["Read|Edit|Write|Grep|Bash|PowerShell", "apply_patch|Bash"]
        );
    }

    #[test]
    fn with_the_matchers_of_an_earlier_setup_are_rewritten_and_their_files_written() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        for (file, current, earlier) in [
            (
                ".claude/settings.json",
                "Read|Edit|Write|Grep|Bash|PowerShell",
                "Read|Edit|Write",
            ),
            (".codex/hooks.json", "apply_patch|Bash", "apply_patch"),
        ] {
            let text = repository.read(file);
            repository.write(file, &text.replace(current, earlier));
        }
        let again = repository.setup(&["setup", "--yes"]);
        for file in [".claude/settings.json", ".codex/hooks.json"] {
            assert!(again.contains(&format!("Wrote {file}\n")), "{again}");
        }
        assert_eq!(
            matchers(&repository),
            ["Read|Edit|Write|Grep|Bash|PowerShell", "apply_patch|Bash"]
        );
    }
}

mod min_version {
    use super::*;

    #[test]
    fn is_this_anb_s_version_in_a_new_notebook() {
        let repository = Repository::new();
        let printed = repository.setup(&["setup", "--yes"]);
        assert_eq!(repository.read(".agent-notebook/config.toml"), settings(""));
        assert!(
            printed.contains(&format!(
                "       Wrote .agent-notebook/config.toml\n             min-version = \"{VERSION}\"\n"
            )),
            "{printed}"
        );
    }

    #[test]
    fn is_raised_from_an_older_version_with_what_it_was() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nmin-version = \"0.0.1\"\n",
        );
        let printed = repository.setup(&["setup", "--yes"]);
        assert_eq!(repository.read(".agent-notebook/config.toml"), settings(""));
        assert!(
            printed.contains(&format!(
                "       Wrote .agent-notebook/config.toml\n             min-version = \"{VERSION}\", was \"0.0.1\": an older anb reads this notebook and does not write it\n"
            )),
            "{printed}"
        );
    }

    #[test]
    fn equal_to_this_anb_s_leaves_the_file_unchanged() {
        let repository = Repository::new();
        repository.write(".agent-notebook/config.toml", &settings(""));
        let printed = repository.setup(&["setup", "--yes"]);
        assert!(
            printed.contains("   Unchanged .agent-notebook/config.toml\n"),
            "{printed}"
        );
    }

    #[test]
    fn newer_than_this_anb_refuses_the_setup_and_writes_nothing() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nmin-version = \"999.0.0\"\n",
        );
        let refused = repository.anb(&["setup", "--yes"]);
        assert_eq!(refusal(&refused), "version-too-old");
        assert_eq!(repository.files(), [".agent-notebook/config.toml"]);
    }

    #[test]
    fn newer_than_this_anb_refuses_the_check_of_the_setup_and_writes_nothing() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\nmin-version = \"999.0.0\"\n",
        );
        let refused = repository.anb(&["setup", "--check"]);
        assert_eq!(refusal(&refused), "version-too-old");
        assert_eq!(repository.files(), [".agent-notebook/config.toml"]);
    }

    #[test]
    fn is_not_written_into_the_global_notebook() {
        let repository = Repository::new();
        repository.setup(&["setup", "--global"]);
        assert_eq!(
            fs::read_to_string(repository.home.path().join(".agent-notebook/config.toml")).unwrap(),
            "format = 2\n"
        );
    }

    #[test]
    fn is_the_version_the_ci_job_runs() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        let settings: toml::Table = repository
            .read(".agent-notebook/config.toml")
            .parse()
            .unwrap();
        let required = settings["min-version"].as_str().unwrap();
        assert!(
            repository
                .read(".github/workflows/agent-notebook.yml")
                .contains(&format!(
                    "npx --yes @supolka/agent-notebook@{required} check"
                )),
        );
    }
}

mod an_option {
    use super::*;

    #[test]
    fn agent_replaces_the_agents_found_and_leaves_the_ci_found() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--agent", "pi"]);
        assert!(repository.exists(".pi/extensions/agent-notebook.ts"));
        assert!(!repository.exists(".claude/settings.json"));
        assert!(!repository.exists(".codex/hooks.json"));
        assert!(repository.exists(".github/workflows/agent-notebook.yml"));
    }

    #[test]
    fn ci_none_leaves_the_agents_found() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--ci", "none"]);
        assert!(repository.exists(".claude/settings.json"));
        assert!(repository.exists(".codex/hooks.json"));
        assert!(!repository.exists(".github/workflows/agent-notebook.yml"));
    }

    #[test]
    fn agent_none_in_an_empty_repository_prints_no_line_about_what_was_found() {
        let repository = Repository::new();
        let printed = repository.setup(&["setup", "--agent", "none"]);
        assert!(!printed.contains("Found"), "{printed}");
    }

    #[test]
    fn agent_none_and_ci_none_write_the_notebook_alone() {
        let repository = with_claude_codex_and_github();
        let before = repository.files();
        let printed = repository.setup(&["setup", "--agent", "none", "--ci", "none"]);
        let mut expected = before;
        expected.extend([
            ".agent-notebook/.gitignore".to_owned(),
            ".agent-notebook/config.toml".to_owned(),
        ]);
        expected.sort();
        assert_eq!(repository.files(), expected);
        assert_eq!(
            printed,
            format!(
                "       Wrote .agent-notebook/config.toml
             min-version = \"{VERSION}\"
       Wrote .agent-notebook/.gitignore
"
            )
        );
    }

    #[test]
    fn with_the_lines_beside_a_message_switched_on_writes_a_hook_entry_for_them() {
        let repository = with_claude_codex_and_github();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[delivery]\nprompt = true\n",
        );
        repository.setup(&["setup", "--yes"]);
        for file in [".claude/settings.json", ".codex/hooks.json"] {
            let hooks = json(&repository.read(file))["hooks"].clone();
            let mut events: Vec<&String> = hooks.as_object().unwrap().keys().collect();
            events.sort();
            assert_eq!(
                events,
                ["PreToolUse", "SessionStart", "UserPromptSubmit"],
                "{file}"
            );
        }
    }

    #[test]
    fn level_session_writes_one_setting_and_one_hook_for_each_agent() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--level", "session"]);
        assert_eq!(
            repository.read(".agent-notebook/config.toml"),
            settings("\n[delivery]\nfirst-touch = false\n")
        );
        let hooks = json(&repository.read(".claude/settings.json"))["hooks"].clone();
        assert_eq!(
            hooks.as_object().unwrap().keys().collect::<Vec<_>>(),
            ["SessionStart"]
        );
    }

    #[test]
    fn level_full_takes_the_setting_out_again() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--level", "session"]);
        repository.setup(&["setup", "--level", "full"]);
        assert_eq!(repository.read(".agent-notebook/config.toml"), settings(""));
        let hooks = json(&repository.read(".claude/settings.json"))["hooks"].clone();
        assert_eq!(hooks.as_object().unwrap().len(), 2);
    }

    #[test]
    fn each_level_takes_out_the_lines_beside_a_message() {
        for (level, delivery) in [
            ("full", ""),
            ("session", "\n[delivery]\nfirst-touch = false\n"),
        ] {
            let repository = with_claude_codex_and_github();
            repository.write(
                ".agent-notebook/config.toml",
                "format = 2\n\n[delivery]\nprompt = true\n",
            );
            repository.setup(&["setup", "--level", level]);
            assert_eq!(
                repository.read(".agent-notebook/config.toml"),
                settings(delivery),
                "{level}"
            );
        }
    }

    #[test]
    fn extends_adds_a_settings_file_that_parses_and_keeps_the_other_keys() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2 # ours\n\n[session-start]\nlog-entries = 3\n",
        );
        repository.write("method/anb.toml", "[fields.priority]\non = [\"task\"]\n");
        repository.setup(&["setup", "--extends", "method/anb.toml"]);
        assert_eq!(
            repository.read(".agent-notebook/config.toml"),
            format!(
                "format = 2 # ours\nmin-version = \"{VERSION}\"\nextends = [\"method/anb.toml\"]\n\n[session-start]\nlog-entries = 3\n"
            )
        );
    }

    #[test]
    fn extends_names_the_fields_the_file_declares() {
        let repository = Repository::new();
        repository.write(
            "method/anb.toml",
            "[fields.priority]\non = [\"task\"]\n\n[fields.review-by]\non = [\"rule\", \"decision\"]\n",
        );
        let printed = repository.setup(&["setup", "--extends", "method/anb.toml"]);
        assert!(
            printed.contains(
                "             extends = [\"method/anb.toml\"]\n             2 fields declared by it: priority, review-by\n"
            ),
            "{printed}"
        );
    }

    #[test]
    fn extends_naming_a_file_that_does_not_exist_is_refused() {
        let repository = Repository::new();
        let refused = repository.anb(&["setup", "--extends", "method/anb.toml"]);
        assert_eq!(refusal(&refused), "bad-config");
        assert!(!repository.exists(".agent-notebook"));
    }
}

/// Files that hold other tools' content before anb comes.
fn with_other_tools() -> Repository {
    let repository = with_claude_codex_and_github();
    repository.write(
        ".claude/settings.json",
        r#"{
  "permissions": { "allow": ["Bash(npm test:*)"] },
  "hooks": {
    "PreToolUse": [
      { "matcher": "Bash", "hooks": [ { "type": "command", "command": "./scripts/guard.sh" } ] }
    ]
  },
  "model": "opus"
}
"#,
    );
    repository.write(
        ".codex/hooks.json",
        "{\n  \"hooks\": {\n    \"Stop\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"./notify.sh\" } ] } ]\n  }\n}\n",
    );
    repository.write(
        ".pi/extensions/lint.ts",
        "export default function (pi) {}\n",
    );
    repository.write(".gitignore", "node_modules/\n");
    repository
}

fn contents(repository: &Repository) -> Vec<(String, String)> {
    repository
        .files()
        .into_iter()
        .filter(|file| !file.starts_with(".agent-notebook/"))
        .map(|file| {
            let text = repository.read(&file);
            (file, text)
        })
        .collect()
}

mod beside_other_tools {
    use super::*;

    #[test]
    fn setup_leaves_every_file_it_owns_no_part_of_as_it_was() {
        let repository = with_other_tools();
        let before = contents(&repository);
        repository.setup(&[
            "setup",
            "--yes",
            "--agent",
            "claude-code",
            "--agent",
            "codex",
            "--agent",
            "pi",
        ]);
        let owned = [".claude/settings.json", ".codex/hooks.json", "AGENTS.md"];
        for (file, text) in before {
            if !owned.contains(&file.as_str()) {
                assert_eq!(repository.read(&file), text, "{file}");
            }
        }
    }

    #[test]
    fn setup_then_remove_leaves_every_byte_as_it_was() {
        let repository = with_other_tools();
        let before = contents(&repository);
        repository.setup(&[
            "setup",
            "--yes",
            "--agent",
            "claude-code",
            "--agent",
            "codex",
            "--agent",
            "pi",
            "--git-hook",
        ]);
        repository.setup(&["setup", "--remove"]);
        assert_eq!(contents(&repository), before);
        assert!(!repository.exists(".git/hooks/pre-push"));
    }
}

mod check {
    use super::*;

    #[test]
    fn passes_and_writes_nothing_where_nothing_is_installed() {
        let repository = with_claude_codex_and_github();
        let before = repository.files();
        let checked = repository.anb(&["setup", "--check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
        assert_eq!(repository.files(), before);
        assert!(
            stdout(&checked).contains("Writing .claude/settings.json"),
            "{checked:?}"
        );
    }

    #[test]
    fn passes_right_after_setup() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        let checked = repository.anb(&["setup", "--check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
    }

    #[test]
    fn fails_on_an_installed_part_that_differs_and_names_it() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        repository.write(
            ".github/workflows/agent-notebook.yml",
            "name: agent-notebook\n",
        );
        let checked = repository.anb(&["setup", "--check"]);
        assert_eq!(checked.status.code(), Some(1), "{checked:?}");
        assert!(
            stdout(&checked).contains("error[setup-differs]: .github/workflows/agent-notebook.yml"),
            "{checked:?}"
        );
        assert_eq!(
            repository.read(".github/workflows/agent-notebook.yml"),
            "name: agent-notebook\n"
        );
    }
}

mod refuses_to_replace {
    use super::*;

    fn refused(repository: &Repository, args: &[&str], file: &str) -> String {
        let before = repository.read(file);
        let output = repository.anb(args);
        assert_eq!(refusal(&output), "not-managed");
        assert_eq!(repository.read(file), before);
        assert!(!repository.exists(".agent-notebook"));
        stderr(&output)
    }

    #[test]
    fn a_pre_push_hook_it_did_not_write_and_names_the_line_to_add() {
        let repository = Repository::new();
        repository.write(".git/hooks/pre-push", "#!/bin/sh\nnpm run lint\n");
        let printed = refused(&repository, &["setup", "--git-hook"], ".git/hooks/pre-push");
        assert!(printed.contains("anb check || exit 1"), "{printed}");
    }

    #[test]
    fn a_skill_directory_it_did_not_write() {
        let repository = Repository::new();
        repository.write(
            ".claude/skills/anb/SKILL.md",
            "---\nname: anb\n---\nOur own.\n",
        );
        refused(
            &repository,
            &["setup", "--yes"],
            ".claude/skills/anb/SKILL.md",
        );
    }

    #[test]
    fn an_extension_it_did_not_write_and_prints_the_extension_to_add() {
        let repository = Repository::new();
        repository.write(
            ".pi/extensions/agent-notebook.ts",
            "export default function (pi) {}\n",
        );
        let printed = refused(
            &repository,
            &["setup", "--yes"],
            ".pi/extensions/agent-notebook.ts",
        );
        assert!(
            printed.contains("anb\", [\"hook\", \"--agent\", \"pi\"]"),
            "{printed}"
        );
    }

    #[test]
    fn a_link_it_did_not_write_and_names_the_link_to_make() {
        let repository = Repository::new();
        repository.write(".claude/rules/agent-notebook/team.md", "Our own rule.\n");
        let printed = refused(
            &repository,
            &["setup", "--rules", "native"],
            ".claude/rules/agent-notebook/team.md",
        );
        assert!(
            printed.contains(".claude/rules/agent-notebook -> ../../.agent-notebook/rules"),
            "{printed}"
        );
    }
}

/// A rule that names no path, and one that names one.
const RULE: &str = "---\ntitle: A refund never exceeds the payment it reverses\nauthor: Alice Baker\ncreated: 2026-12-01\n---\nRefund at most what was paid.\n";
const BOUND_RULE: &str = "---\ntitle: The cart total is computed on the server\nauthor: Bob Carter\ncreated: 2026-12-02\npaths:\n  - src/cart/**\n---\nThe client shows it.\n";

fn with_claude_and_rules() -> Repository {
    let repository = Repository::new();
    repository.claude_started();
    repository.write(".claude/settings.local.json", "{}\n");
    repository.write(".agent-notebook/config.toml", "format = 2\n");
    repository.write(".agent-notebook/.gitignore", "local/\n");
    repository.write(
        ".agent-notebook/rules/decision.refund-at-most-the-payment.md",
        RULE,
    );
    repository.write(
        ".agent-notebook/rules/decision.cart-total-on-the-server.md",
        BOUND_RULE,
    );
    repository
}

mod rules_native {
    use super::*;

    #[test]
    fn writes_the_setting_the_three_links_and_the_exclude_line() {
        let repository = with_claude_and_rules();
        let printed = repository.setup(&["setup", "--rules", "native"]);
        let lines: Vec<&str> = printed
            .lines()
            .filter(|line| {
                !line.trim_start().starts_with("Unchanged")
                    && !line.contains("hook entr")
                    && !line.contains("skills/")
                    && !line.contains("CLAUDE.md")
                    && !line.contains("block")
                    && !line.contains("Found")
            })
            .collect();
        assert_eq!(
            lines.join("\n"),
            format!(
                "       Wrote .agent-notebook/config.toml
             min-version = \"{VERSION}\"
             delivery.rules = \"native\"
       Wrote .claude/settings.json
      Linked .claude/rules/agent-notebook -> ../../.agent-notebook/rules
             1 rule without paths, 132 characters in its file: Claude Code loads it in every session
             1 rule with paths: Claude Code loads each with the files it names
      Linked .claude/rules/agent-notebook-local -> ../../.agent-notebook/local/rules
             no personal rules yet
       Wrote .git/info/exclude
             1 line: /.claude/rules/agent-notebook-local
      Linked ~/.claude/rules/agent-notebook -> ~/.agent-notebook/rules
             no rules yet"
            )
        );
        assert!(
            repository
                .read(".agent-notebook/config.toml")
                .contains("rules = \"native\"")
        );
        assert!(repository.exists(".claude/rules/agent-notebook-local"));
        assert!(
            repository
                .home
                .path()
                .join(".claude/rules/agent-notebook")
                .is_symlink()
        );
        assert!(
            repository
                .read(".git/info/exclude")
                .lines()
                .any(|line| line == "/.claude/rules/agent-notebook-local")
        );
    }

    #[test]
    fn without_claude_code_is_refused() {
        let repository = Repository::new();
        repository.write("AGENTS.md", "# The shop\n");
        let refused = repository.anb(&["setup", "--rules", "native"]);
        assert_eq!(refusal(&refused), "no-claude-code");
        assert!(!repository.exists(".agent-notebook"));
    }

    #[test]
    fn where_git_makes_no_links_is_refused_and_says_why() {
        let repository = with_claude_and_rules();
        repository.git(&["config", "core.symlinks", "false"]);
        let refused = repository.anb(&["setup", "--rules", "native"]);
        assert_eq!(refusal(&refused), "no-links");
        assert!(stderr(&refused).contains("core.symlinks"), "{refused:?}");
        assert!(!repository.exists(".claude/rules"));
    }

    #[test]
    fn rules_list_takes_the_project_s_links_and_the_line_out() {
        let repository = with_claude_and_rules();
        repository.setup(&["setup", "--rules", "native"]);
        repository.setup(&["setup", "--rules", "list"]);
        assert!(!repository.exists(".claude/rules/agent-notebook"));
        assert!(!repository.exists(".claude/rules/agent-notebook-local"));
        assert!(
            !repository
                .read(".git/info/exclude")
                .contains("agent-notebook-local")
        );
        assert!(
            repository
                .home
                .path()
                .join(".claude/rules/agent-notebook")
                .is_symlink()
        );
    }

    #[test]
    fn run_again_on_a_teammate_s_clone_writes_the_link_of_this_machine() {
        let repository = with_claude_and_rules();
        repository.setup(&["setup", "--rules", "native"]);
        repository.remove_link(".claude/rules/agent-notebook-local");
        repository.setup(&["setup", "--yes"]);
        assert!(repository.exists(".claude/rules/agent-notebook-local"));
    }
}

mod global {
    use super::*;

    #[test]
    fn creates_the_global_notebook_and_links_its_rules_and_unlinks_them() {
        let repository = Repository::new();
        repository.claude_started();
        repository.setup(&["setup", "--global", "--rules", "native"]);
        let home = repository.home.path();
        assert_eq!(
            fs::read_to_string(home.join(".agent-notebook/config.toml")).unwrap(),
            "format = 2\n"
        );
        assert!(home.join(".claude/rules/agent-notebook").is_symlink());
        repository.setup(&["setup", "--global", "--rules", "list"]);
        assert!(!home.join(".claude/rules/agent-notebook").exists());
        assert!(!repository.exists(".agent-notebook"));
    }

    #[test]
    fn counts_the_characters_of_each_rule_file_whole() {
        let repository = Repository::new();
        repository.claude_started();
        let notebook = repository.home.path().join(".agent-notebook");
        fs::create_dir_all(notebook.join("rules")).unwrap();
        fs::write(notebook.join("config.toml"), "format = 2\n").unwrap();
        fs::write(
            notebook.join("rules/decision.refund-at-most-the-payment.md"),
            RULE,
        )
        .unwrap();
        fs::write(
            notebook.join("rules/decision.prices-are-integers-in-cents.md"),
            "---\ntitle: Prices are integers in cents\nauthor: Alice Baker\ncreated: 2026-12-01\n---\n",
        )
        .unwrap();
        let printed = repository.setup(&["setup", "--global", "--rules", "native"]);
        // 132 characters in RULE and 84 in the rule that holds only its
        // frontmatter.
        assert!(
            printed.contains(
                "             2 rules without paths, 216 characters in their files: Claude Code loads them in every project on this machine\n"
            ),
            "{printed}"
        );
    }

    #[test]
    fn links_its_rules_by_the_global_notebook_s_full_path() {
        let repository = Repository::new();
        repository.claude_started();
        let printed = repository.setup(&["setup", "--global", "--rules", "native"]);
        let home = repository.home.path();
        assert_eq!(
            fs::read_link(home.join(".claude/rules/agent-notebook")).unwrap(),
            home.join(".agent-notebook/rules")
        );
        assert!(
            printed.contains(
                "      Linked ~/.claude/rules/agent-notebook -> ~/.agent-notebook/rules\n"
            ),
            "{printed}"
        );
    }
}

mod claude_s_configuration_directory {
    use super::*;

    #[test]
    fn named_by_the_flag_receives_the_link_and_is_recorded() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        repository.setup(&[
            "setup",
            "--global",
            "--rules",
            "native",
            "--claude-config-dir",
            "~/cc",
        ]);
        let home = repository.home.path();
        assert_eq!(
            fs::read_link(home.join("cc/rules/agent-notebook")).unwrap(),
            home.join(".agent-notebook/rules")
        );
        assert_eq!(
            repository.global_settings(),
            "format = 2\nclaude-config-dir = \"~/cc\"\n"
        );
        assert!(!home.join(".claude").exists());
    }

    #[test]
    fn recorded_is_where_a_later_global_setup_without_the_flag_links() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        repository.setup(&["setup", "--global", "--claude-config-dir", "~/cc"]);
        repository.setup(&["setup", "--global", "--rules", "native"]);
        let home = repository.home.path();
        assert!(home.join("cc/rules/agent-notebook").is_symlink());
        assert!(!home.join(".claude").exists());
    }

    #[test]
    fn recorded_is_where_global_remove_takes_the_link_out_and_the_record_stays() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        repository.setup(&[
            "setup",
            "--global",
            "--rules",
            "native",
            "--claude-config-dir",
            "~/cc",
        ]);
        let printed = repository.setup(&["setup", "--global", "--remove"]);
        assert_eq!(printed, "     Removed ~/cc/rules/agent-notebook\n");
        assert!(
            !repository
                .home
                .path()
                .join("cc/rules/agent-notebook")
                .exists()
        );
        assert!(
            repository
                .global_settings()
                .contains("claude-config-dir = \"~/cc\"")
        );
    }

    #[test]
    fn named_with_remove_has_its_link_taken_out_and_records_nothing() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        repository.setup(&[
            "setup",
            "--global",
            "--rules",
            "native",
            "--claude-config-dir",
            "~/cc",
        ]);
        repository.setup(&[
            "setup",
            "--global",
            "--remove",
            "--claude-config-dir",
            "~/elsewhere",
        ]);
        assert!(
            repository
                .home
                .path()
                .join("cc/rules/agent-notebook")
                .is_symlink()
        );
        assert!(
            repository
                .global_settings()
                .contains("claude-config-dir = \"~/cc\"")
        );
    }

    #[test]
    fn named_anew_moves_the_link_from_the_recorded_one() {
        for rules in [&["--rules", "native"][..], &[]] {
            let repository = Repository::new();
            repository.claude_started_in("cc1");
            repository.claude_started_in("cc2");
            repository.setup(&[
                "setup",
                "--global",
                "--rules",
                "native",
                "--claude-config-dir",
                "~/cc1",
            ]);
            let mut args = vec!["setup", "--global", "--claude-config-dir", "~/cc2"];
            args.extend(rules);
            let printed = repository.setup(&args);
            let home = repository.home.path();
            assert!(!home.join("cc1/rules/agent-notebook").exists(), "{rules:?}");
            assert_eq!(
                fs::read_link(home.join("cc2/rules/agent-notebook")).unwrap(),
                home.join(".agent-notebook/rules"),
                "{rules:?}"
            );
            assert!(
                repository
                    .global_settings()
                    .contains("claude-config-dir = \"~/cc2\""),
                "{rules:?}"
            );
            assert!(
                printed.contains("Removed ~/cc1/rules/agent-notebook"),
                "{printed}"
            );
            assert!(
                printed.contains("Linked ~/cc2/rules/agent-notebook"),
                "{printed}"
            );
        }
    }

    #[test]
    fn named_anew_without_rules_writes_no_link_where_none_stood() {
        let repository = Repository::new();
        repository.claude_started_in("cc1");
        repository.claude_started_in("cc2");
        repository.setup(&["setup", "--global", "--claude-config-dir", "~/cc1"]);
        repository.setup(&["setup", "--global", "--claude-config-dir", "~/cc2"]);
        assert!(!repository.home.path().join("cc2/rules").exists());
    }

    #[test]
    fn named_as_the_default_takes_the_record_out() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        repository.claude_started();
        repository.setup(&["setup", "--global", "--claude-config-dir", "~/cc"]);
        let printed = repository.setup(&["setup", "--global", "--claude-config-dir", "~/.claude"]);
        assert_eq!(repository.global_settings(), "format = 2\n");
        assert!(
            printed.contains("claude-config-dir removed; its default applies"),
            "{printed}"
        );
    }

    #[test]
    fn named_relative_to_the_working_directory_is_recorded_from_the_home_directory() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        let output = Command::new(env!("CARGO_BIN_EXE_anb"))
            .current_dir(repository.home.path())
            .args(["setup", "--global", "--claude-config-dir", "cc"])
            .env("HOME", repository.home.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("CLAUDE_CONFIG_DIR")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(
            repository
                .global_settings()
                .contains("claude-config-dir = \"~/cc\"")
        );
    }

    #[test]
    fn named_without_global_is_a_usage_error() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        let output = repository.anb(&["setup", "--claude-config-dir", "~/cc"]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(stderr(&output).contains("--global"), "{output:?}");
        assert!(!repository.exists(".agent-notebook"));
    }

    /// A Claude Code project with rules, on a machine whose global notebook
    /// records `~/cc` as Claude Code's configuration directory.
    fn recording_cc() -> Repository {
        let repository = with_claude_and_rules();
        repository.claude_started_in("cc");
        let settings = repository.home.path().join(".agent-notebook/config.toml");
        fs::create_dir_all(settings.parent().unwrap()).unwrap();
        fs::write(settings, "format = 2\nclaude-config-dir = \"~/cc\"\n").unwrap();
        repository
    }

    #[test]
    fn recorded_is_where_a_project_setup_links_the_global_rules() {
        let repository = recording_cc();
        fs::remove_file(repository.home.path().join(".claude.json")).unwrap();
        let printed = repository.setup(&["setup", "--rules", "native"]);
        assert!(
            printed.contains("      Linked ~/cc/rules/agent-notebook -> ~/.agent-notebook/rules\n"),
            "{printed}"
        );
        assert!(!repository.home.path().join(".claude").exists());
    }

    #[test]
    fn recorded_is_where_the_link_a_project_s_remove_keeps_stands() {
        let repository = recording_cc();
        repository.setup(&["setup", "--rules", "native"]);
        let printed = repository.setup(&["setup", "--remove"]);
        assert!(
            printed.ends_with(
                "        Kept ~/cc/rules/agent-notebook, which every project on this machine loads; `anb setup --global --remove` removes it\n"
            ),
            "{printed}"
        );
    }

    /// The line of a `--json` setup reply for `file`.
    fn row(reply: &serde_json::Value, file: &str) -> serde_json::Value {
        reply["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["file"] == file)
            .cloned()
            .unwrap_or_else(|| panic!("no line for {file}: {reply}"))
    }

    #[test]
    fn that_is_not_one_skips_only_the_global_link_of_a_project_setup() {
        let repository = Repository::new();
        repository.write(".claude/settings.local.json", "{}\n");
        let output = repository.anb(&["--json", "setup", "--rules", "native"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(repository.exists(".claude/rules/agent-notebook"));
        assert!(repository.exists(".claude/rules/agent-notebook-local"));
        assert!(!repository.home.path().join(".claude").exists());
        let link = row(&json(&stdout(&output)), "~/.claude/rules/agent-notebook");
        assert_eq!(link["action"], "skipped");
        assert_eq!(
            link["facts"],
            serde_json::json!([{
                "fact": "not-claude-config-dir",
                "directory": "~/.claude",
                "failure": "missing"
            }])
        );
        let checked = repository.anb(&["setup", "--check"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
    }

    /// The facts of the global link's line when `anb setup --global --rules
    /// native` runs with `CLAUDE_CONFIG_DIR` set to `variable`.
    fn facts_with_variable(repository: &Repository, variable: &Path) -> serde_json::Value {
        let output = repository
            .command(&["--json", "setup", "--global", "--rules", "native"])
            .env("CLAUDE_CONFIG_DIR", variable)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        row(&json(&stdout(&output)), "~/.claude/rules/agent-notebook")["facts"].clone()
    }

    #[test]
    fn named_otherwise_by_the_variable_is_not_followed_and_the_reply_says_so() {
        let repository = Repository::new();
        repository.claude_started();
        let other = repository.home.path().join("other");
        let facts = facts_with_variable(&repository, &other);
        assert!(
            repository
                .home
                .path()
                .join(".claude/rules/agent-notebook")
                .is_symlink()
        );
        assert!(!other.exists());
        let variable: Vec<&serde_json::Value> = facts
            .as_array()
            .unwrap()
            .iter()
            .filter(|fact| fact["fact"] == "config-dir-variable")
            .collect();
        assert_eq!(
            variable,
            [&serde_json::json!({
                "fact": "config-dir-variable",
                "value": other.to_str().unwrap()
            })]
        );
    }

    #[test]
    fn named_alike_by_the_variable_adds_nothing_to_the_reply() {
        let repository = Repository::new();
        repository.claude_started();
        let facts = facts_with_variable(&repository, &repository.home.path().join(".claude"));
        assert!(
            facts
                .as_array()
                .unwrap()
                .iter()
                .all(|fact| fact["fact"] != "config-dir-variable"),
            "{facts}"
        );
    }

    /// The global setup `args` names, refused with nothing written and no
    /// directory created.
    fn refused(repository: &Repository, args: &[&str]) {
        let before = fs::read_dir(repository.home.path()).unwrap().count();
        let output = repository.anb(args);
        assert_eq!(refusal(&output), "not-claude-config-dir", "{args:?}");
        assert_eq!(
            fs::read_dir(repository.home.path()).unwrap().count(),
            before,
            "{args:?}"
        );
        assert!(!repository.home.path().join(".agent-notebook").exists());
    }

    #[test]
    fn is_refused_where_the_path_does_not_exist() {
        let repository = Repository::new();
        refused(
            &repository,
            &["setup", "--global", "--claude-config-dir", "~/cc"],
        );
    }

    #[test]
    fn is_refused_where_the_path_is_a_file() {
        let repository = Repository::new();
        fs::write(repository.home.path().join("cc"), "").unwrap();
        refused(
            &repository,
            &["setup", "--global", "--claude-config-dir", "~/cc"],
        );
    }

    #[test]
    fn is_refused_where_the_directory_holds_no_claude_json() {
        let repository = Repository::new();
        fs::create_dir(repository.home.path().join("cc")).unwrap();
        refused(
            &repository,
            &[
                "setup",
                "--global",
                "--rules",
                "native",
                "--claude-config-dir",
                "~/cc",
            ],
        );
        assert!(!repository.home.path().join("cc/rules").exists());
    }

    #[test]
    fn is_refused_by_default_where_claude_code_never_started() {
        let repository = Repository::new();
        refused(&repository, &["setup", "--global", "--rules", "native"]);
        assert!(!repository.home.path().join(".claude").exists());
    }

    #[test]
    fn recorded_and_gone_is_refused_and_names_the_record() {
        let repository = Repository::new();
        repository.claude_started_in("cc");
        repository.setup(&["setup", "--global", "--claude-config-dir", "~/cc"]);
        fs::remove_dir_all(repository.home.path().join("cc")).unwrap();
        let output = repository.anb(&["setup", "--global", "--rules", "native"]);
        assert_eq!(refusal(&output), "not-claude-config-dir");
        assert!(stderr(&output).contains("config.toml"), "{output:?}");
    }
}

mod remove {
    use super::*;

    #[test]
    fn of_one_agent_keeps_the_block_and_the_skill_another_installed_agent_shares() {
        let repository = Repository::new();
        repository.setup(&["setup", "--agent", "codex", "--agent", "pi"]);
        repository.setup(&["setup", "--remove", "--agent", "codex"]);
        assert!(!repository.exists(".codex/hooks.json"));
        assert!(
            repository
                .read("AGENTS.md")
                .contains("<!-- agent-notebook:begin -->")
        );
        assert!(repository.exists(".agents/skills/anb/SKILL.md"));
        assert!(repository.exists(".pi/extensions/agent-notebook.ts"));
    }

    #[test]
    fn of_the_last_agent_takes_the_shared_block_and_skill_out() {
        let repository = Repository::new();
        repository.setup(&["setup", "--agent", "codex", "--agent", "pi"]);
        repository.setup(&["setup", "--remove", "--agent", "codex", "--agent", "pi"]);
        assert!(!repository.exists("AGENTS.md"));
        assert!(!repository.exists(".agents/skills/anb"));
        assert!(!repository.exists(".pi/extensions/agent-notebook.ts"));
    }

    #[test]
    fn leaves_the_notebook_alone() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        repository.setup(&["setup", "--remove"]);
        assert_eq!(repository.read(".agent-notebook/config.toml"), settings(""));
        assert!(!repository.exists(".github/workflows/agent-notebook.yml"));
        assert!(!repository.exists(".claude/skills/anb"));
    }

    #[test]
    fn leaves_a_pre_push_hook_that_names_the_mark_only_inside_a_line() {
        let repository = Repository::new();
        repository.setup(&["setup", "--agent", "none", "--ci", "none"]);
        let hook = "#!/bin/sh\necho 'not # managed-by: anb'\nnpm run lint\n";
        repository.write(".git/hooks/pre-push", hook);
        repository.setup(&["setup", "--remove"]);
        assert_eq!(repository.read(".git/hooks/pre-push"), hook);
    }

    #[test]
    fn of_every_part_leaves_no_directory_it_emptied() {
        let repository = Repository::new();
        repository.claude_started();
        repository.setup(&[
            "setup",
            "--agent",
            "claude-code",
            "--agent",
            "codex",
            "--rules",
            "native",
            "--ci",
            "github",
        ]);
        repository.setup(&["setup", "--remove"]);
        let mut left: Vec<String> = fs::read_dir(repository.root())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, [".agent-notebook", ".git"]);
    }

    #[test]
    fn names_the_line_it_took_from_the_exclude_file_which_stays() {
        let repository = with_claude_and_rules();
        repository.setup(&["setup", "--rules", "native"]);
        let printed = repository.setup(&["setup", "--remove"]);
        assert!(
            printed.contains(
                "     Removed 1 line from .git/info/exclude\n             /.claude/rules/agent-notebook-local\n"
            ),
            "{printed}"
        );
        assert!(repository.exists(".git/info/exclude"));
    }

    #[test]
    fn names_the_part_it_took_from_a_file_that_stays_and_keeps_the_notebook() {
        let repository = Repository::new();
        repository.write("CLAUDE.md", "# The shop\n");
        repository.setup(&["setup", "--agent", "claude-code", "--ci", "none"]);
        let printed = repository.setup(&["setup", "--remove"]);
        assert_eq!(
            printed,
            "     Removed .claude/settings.json\n             \
             it held only anb's 2 hook entries: SessionStart, PreToolUse\n     \
             Removed the agent-notebook block from CLAUDE.md\n     \
             Removed .claude/skills/anb/\n        \
             Kept .agent-notebook/\n"
        );
        assert!(!repository.exists(".claude/settings.json"));
    }

    #[test]
    fn keeps_the_other_keys_of_a_hook_file_it_took_its_entries_from() {
        let repository = Repository::new();
        repository.write(".claude/settings.json", "{\"model\":\"x\"}\n");
        repository.setup(&["setup", "--agent", "claude-code", "--ci", "none"]);
        repository.setup(&["setup", "--remove"]);
        assert_eq!(
            json(&repository.read(".claude/settings.json")),
            json("{\"model\":\"x\"}")
        );
    }

    #[test]
    fn leaves_an_empty_hook_file_that_held_no_entry_of_anb() {
        let repository = Repository::new();
        repository.write(".claude/settings.json", "{}\n");
        repository.setup(&["setup", "--agent", "none", "--ci", "none"]);
        repository.setup(&["setup", "--remove"]);
        assert_eq!(repository.read(".claude/settings.json"), "{}\n");
    }
}

mod the_atlas_skill_of_0_10 {
    use super::*;

    #[test]
    fn is_removed_where_it_is_anb_s() {
        let repository = Repository::new();
        repository.write(
            ".agents/skills/anb-atlas/SKILL.md",
            "---\nname: anb-atlas\nmetadata:\n  managed-by: anb\n---\nDraw the graph.\n",
        );
        repository.write(".agents/skills/anb-atlas/references/drawing.md", "Boxes.\n");
        let printed = repository.setup(&["setup", "--yes"]);
        assert!(!repository.exists(".agents/skills/anb-atlas"));
        assert!(
            printed.contains("Removed .agents/skills/anb-atlas/"),
            "{printed}"
        );
    }

    #[test]
    fn stays_where_it_is_not() {
        let repository = Repository::new();
        repository.write(
            ".agents/skills/anb-atlas/SKILL.md",
            "---\nname: anb-atlas\n---\nOurs.\n",
        );
        repository.setup(&["setup", "--yes"]);
        assert!(repository.exists(".agents/skills/anb-atlas/SKILL.md"));
    }
}

mod after_migrate {
    use super::*;

    /// A repository where 0.10 had installed itself for Claude Code: its
    /// session-start hook, its line in `AGENTS.md`, its skill with a file
    /// the skill no longer has, its atlas, and the receipt.
    fn installed_by_0_10() -> Repository {
        let repository = Repository::new();
        repository.write(".agent-notebook/config", "budget: 2000\n");
        repository.write(
            ".agent-notebook/tasks/task.refund-a-cancelled-order.md",
            "---\nid: task.refund-a-cancelled-order\ntype: task\nstate: open\ntitle: Refund a cancelled order\nby: Alice Baker\ncreated: 2026-11-19\n---\n",
        );
        repository.write(
            ".claude/settings.json",
            "{\n  \"hooks\": {\n    \"SessionStart\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"anb hook\", \"timeout\": 15 } ] } ]\n  }\n}\n",
        );
        repository.write(
            "AGENTS.md",
            "# The shop\n\n<!-- anb:begin -->Project working memory lives in .agent-notebook/.<!-- anb:end -->\n",
        );
        repository.write(
            ".claude/skills/anb/SKILL.md",
            "---\nname: anb\nmetadata:\n  managed-by: anb\n---\nRecall first.\n",
        );
        repository.write(".claude/skills/anb/references/session.md", "Sessions.\n");
        repository.write(
            ".agents/skills/anb-atlas/SKILL.md",
            "---\nname: anb-atlas\nmetadata:\n  managed-by: anb\n---\nDraw.\n",
        );
        repository.write(".anb-setup.json", "{\"instructions\":[\"AGENTS.md\"]}\n");
        repository.write(".agent-notebook/.lock", "");
        repository.commit();
        repository
    }

    /// Every file of the repository with its text.
    fn snapshot(repository: &Repository) -> Vec<(String, String)> {
        repository
            .files()
            .into_iter()
            .map(|file| {
                let text = repository.read(&file);
                (file, text)
            })
            .collect()
    }

    #[test]
    fn dry_run_lists_the_installed_parts_it_rewrites_and_writes_nothing() {
        let repository = installed_by_0_10();
        let before = snapshot(&repository);
        let printed = repository.setup(&["migrate", "--dry-run"]);
        assert!(
            printed.contains(
                "     Writing .claude/settings.json\n             2 hook entries: SessionStart, PreToolUse\n             in place of `anb hook` on SessionStart\n"
            ),
            "{printed}"
        );
        assert!(
            printed.contains(
                "     Writing AGENTS.md\n             the agent-notebook block\n             the line of 0.10 removed\n"
            ),
            "{printed}"
        );
        assert!(
            printed.contains("    Removing .agents/skills/anb-atlas/\n"),
            "{printed}"
        );
        assert_eq!(snapshot(&repository), before);
    }

    #[test]
    fn names_the_entries_and_the_line_of_0_10_it_replaced() {
        let repository = installed_by_0_10();
        let printed = repository.setup(&["migrate"]);
        assert!(
            printed.contains(
                "       Wrote .claude/settings.json\n             2 hook entries: SessionStart, PreToolUse\n             in place of `anb hook` on SessionStart\n"
            ),
            "{printed}"
        );
        assert!(
            printed.contains(
                "       Wrote AGENTS.md\n             the agent-notebook block\n             the line of 0.10 removed\n"
            ),
            "{printed}"
        );
    }

    #[test]
    fn names_each_file_once_reports_the_files_of_0_10_it_removed_and_ends_with_the_check() {
        let repository = installed_by_0_10();
        let printed = repository.setup(&["migrate"]);
        let settings_lines = printed
            .lines()
            .filter(|line| line.contains(".agent-notebook/config.toml"))
            .count();
        assert_eq!(settings_lines, 1, "{printed}");
        assert!(
            printed.contains("     Removed 1 file of 0.10\n             .agent-notebook/.lock\n"),
            "{printed}"
        );
        assert_eq!(
            printed.lines().last(),
            Some("        Next anb check"),
            "{printed}"
        );
    }

    #[test]
    fn rewrites_the_parts_0_10_installed_as_setup_writes_them() {
        let repository = installed_by_0_10();
        repository.setup(&["migrate"]);
        let hooks = json(&repository.read(".claude/settings.json"))["hooks"].clone();
        assert_eq!(hooks.as_object().unwrap().len(), 2);
        assert_eq!(
            hooks["SessionStart"],
            serde_json::json!([{ "hooks": [{ "type": "command", "command": "anb hook --agent claude-code" }] }])
        );
        let agents = repository.read("AGENTS.md");
        assert!(!agents.contains("anb:begin"), "{agents}");
        assert!(
            agents.starts_with("# The shop\n\n<!-- agent-notebook:begin -->"),
            "{agents}"
        );
        assert!(!repository.exists(".claude/skills/anb/references/session.md"));
        assert!(repository.exists(".claude/skills/anb/references/messages.md"));
        assert!(!repository.exists(".agents/skills/anb-atlas"));
        assert!(!repository.exists(".anb-setup.json"));
    }

    #[test]
    fn installs_nothing_0_10_had_not_installed() {
        let repository = installed_by_0_10();
        repository.write(".github/workflows/ci.yml", "name: CI\n");
        repository.write(".codex/config.toml", "model = \"gpt-5\"\n");
        repository.commit();
        repository.setup(&["migrate"]);
        assert!(!repository.exists(".codex/hooks.json"));
        assert!(!repository.exists(".github/workflows/agent-notebook.yml"));
        assert!(!repository.exists(".agents/skills/anb"));
    }
}

#[cfg(unix)]
mod git_hook {
    use super::*;

    /// Runs this clone's pre-push hook as git runs it, with this `anb` on
    /// the path.
    fn push(repository: &Repository) -> Output {
        let binaries = Path::new(env!("CARGO_BIN_EXE_anb")).parent().unwrap();
        let path = format!("{}:{}", binaries.display(), std::env::var("PATH").unwrap());
        Command::new(repository.root().join(".git/hooks/pre-push"))
            .current_dir(repository.root())
            .env("PATH", path)
            .env("HOME", repository.home.path())
            .output()
            .expect("the hook runs")
    }

    #[test]
    fn lets_a_push_through_when_the_check_passes() {
        let repository = Repository::new();
        repository.setup(&["setup", "--git-hook"]);
        let pushed = push(&repository);
        assert_eq!(pushed.status.code(), Some(0), "{pushed:?}");
    }

    #[test]
    fn stops_a_push_when_the_check_finds_an_error() {
        let repository = Repository::new();
        repository.setup(&["setup", "--git-hook"]);
        repository.write(
            ".agent-notebook/rules/decision.refund-at-most-the-payment.md",
            "Refund at most what was paid.\n",
        );
        let pushed = push(&repository);
        assert_eq!(pushed.status.code(), Some(1), "{pushed:?}");
    }

    const SETUP_FOR_CLAUDE_CODE: [&str; 7] = [
        "--json",
        "setup",
        "--yes",
        "--agent",
        "claude-code",
        "--ci",
        "none",
    ];

    /// Runs `command` with `--git-hook`, expects a refusal and answers its
    /// JSON.
    fn refused_with_a_hook(command: &mut Command) -> serde_json::Value {
        let output = command.arg("--git-hook").output().expect("the binary runs");
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    /// Every file of `repository` outside `.git` with its bytes.
    fn contents(repository: &Repository) -> Vec<(String, Vec<u8>)> {
        repository
            .files()
            .into_iter()
            .map(|file| {
                let bytes = fs::read(repository.root().join(&file)).unwrap();
                (file, bytes)
            })
            .collect()
    }

    fn project_directory(repository: &Repository) -> String {
        repository
            .root()
            .canonicalize()
            .unwrap()
            .display()
            .to_string()
    }

    #[test]
    fn refuses_a_hook_outside_a_repository_and_writes_nothing() {
        let project = Repository::outside_git();
        let refusal = refused_with_a_hook(&mut project.command(&SETUP_FOR_CLAUDE_CODE));
        assert_eq!(refusal["code"], "no-repository", "{refusal}");
        assert_eq!(
            refusal["directory"],
            project_directory(&project),
            "{refusal}"
        );
        assert_eq!(fs::read_dir(project.root()).unwrap().count(), 0);
    }

    #[test]
    fn refuses_a_hook_after_a_setup_without_one() {
        let project = Repository::outside_git();
        project.setup(&SETUP_FOR_CLAUDE_CODE);
        let before = contents(&project);
        let refusal = refused_with_a_hook(&mut project.command(&SETUP_FOR_CLAUDE_CODE));
        assert_eq!(refusal["code"], "no-repository", "{refusal}");
        assert_eq!(
            refusal["directory"],
            project_directory(&project),
            "{refusal}"
        );
        assert_eq!(contents(&project), before);
    }

    /// A directory holding one program, `git`, that runs `body`.
    #[cfg(unix)]
    fn git_that_runs(body: &str) -> TempDir {
        use std::os::unix::fs::PermissionsExt as _;
        let programs = TempDir::new().unwrap();
        let git = programs.path().join("git");
        fs::write(&git, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
        programs
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_hook_where_git_fails_in_a_repository() {
        let repository = Repository::new();
        let line = "fatal: detected dubious ownership in repository";
        let programs = git_that_runs(&format!("echo '{line}' >&2\nexit 128"));
        let refusal = refused_with_a_hook(
            repository
                .command(&SETUP_FOR_CLAUDE_CODE)
                .env("PATH", programs.path()),
        );
        assert_eq!(refusal["code"], "git-failed", "{refusal}");
        assert_eq!(
            refusal["directory"],
            project_directory(&repository),
            "{refusal}"
        );
        assert_eq!(refusal["detail"], line, "{refusal}");
        assert!(!repository.exists(".git/hooks/pre-push"));
        assert_eq!(repository.files(), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_hook_where_git_does_not_start() {
        let repository = Repository::new();
        let no_programs = TempDir::new().unwrap();
        let refusal = refused_with_a_hook(
            repository
                .command(&SETUP_FOR_CLAUDE_CODE)
                .env("PATH", no_programs.path()),
        );
        assert_eq!(refusal["code"], "git-failed", "{refusal}");
        assert!(
            refusal["detail"]
                .as_str()
                .is_some_and(|detail| detail.starts_with("git did not start: ")),
            "{refusal}"
        );
        assert_eq!(repository.files(), Vec::<String>::new());
    }
}

/// A settings file whose `SessionStart` entry an earlier release of anb
/// wrote, beside an entry of the team's own.
const WITH_AN_EARLIER_ENTRY: &str = r#"{
  "model": "opus",
  "hooks": {
    "Stop": [ { "hooks": [ { "type": "command", "command": "./notify.sh" } ] } ],
    "SessionStart": [ { "hooks": [ { "type": "command", "command": "anb status --hook --budget 800", "timeout": 5 } ] } ]
  }
}
"#;

/// The same file without the entry anb wrote.
const WITHOUT_IT: &str = r#"{
  "model": "opus",
  "hooks": {
    "Stop": [ { "hooks": [ { "type": "command", "command": "./notify.sh" } ] } ]
  }
}
"#;

mod hook_entries_an_earlier_release_wrote {
    use super::*;

    #[test]
    fn are_replaced_by_the_current_entries() {
        let repository = Repository::new();
        repository.write(".claude/settings.json", WITH_AN_EARLIER_ENTRY);
        repository.setup(&["setup", "--yes"]);
        let settings = json(&repository.read(".claude/settings.json"));
        assert_eq!(
            settings["hooks"]["SessionStart"],
            serde_json::json!([{ "hooks": [{ "type": "command", "command": "anb hook --agent claude-code" }] }])
        );
        repository.setup(&["setup", "--remove"]);
        assert_eq!(repository.read(".claude/settings.json"), WITHOUT_IT);
    }

    #[test]
    fn are_taken_out_where_setup_installs_another_agent() {
        let repository = Repository::new();
        repository.write(".claude/settings.json", WITH_AN_EARLIER_ENTRY);
        repository.setup(&["setup", "--agent", "codex"]);
        assert_eq!(repository.read(".claude/settings.json"), WITHOUT_IT);
    }

    #[test]
    fn are_replaced_after_migrate() {
        let repository = Repository::new();
        repository.write(".agent-notebook/config", "budget: 2000\n");
        repository.write(
            ".codex/hooks.json",
            &WITH_AN_EARLIER_ENTRY.replace("\"model\": \"opus\",\n  ", ""),
        );
        repository.commit();
        repository.setup(&["migrate"]);
        let hooks = json(&repository.read(".codex/hooks.json"))["hooks"].clone();
        assert_eq!(
            hooks["SessionStart"],
            serde_json::json!([{ "hooks": [{ "type": "command", "command": "anb hook --agent codex" }] }])
        );
        assert_eq!(hooks["Stop"][0]["hooks"][0]["command"], "./notify.sh");
    }
}

mod the_home_link {
    use super::*;

    #[test]
    fn stays_after_a_project_s_remove_which_names_the_command_that_takes_it_out() {
        let repository = Repository::new();
        repository.claude_started();
        repository.write(".claude/settings.local.json", "{}\n");
        repository.setup(&["setup", "--rules", "native"]);
        let printed = repository.setup(&["setup", "--remove"]);
        assert!(
            repository
                .home
                .path()
                .join(".claude/rules/agent-notebook")
                .is_symlink()
        );
        assert!(
            printed.ends_with(
                "        Kept ~/.claude/rules/agent-notebook, which every project on this machine loads; `anb setup --global --remove` removes it\n"
            ),
            "{printed}"
        );
    }

    #[test]
    fn goes_with_global_remove() {
        let repository = Repository::new();
        repository.claude_started();
        repository.setup(&["setup", "--global", "--rules", "native"]);
        let printed = repository.setup(&["setup", "--global", "--remove"]);
        let home = repository.home.path();
        assert!(!home.join(".claude/rules/agent-notebook").exists());
        assert_eq!(printed, "     Removed ~/.claude/rules/agent-notebook\n");
        assert_eq!(
            fs::read_to_string(home.join(".agent-notebook/config.toml")).unwrap(),
            "format = 2\n"
        );
    }
}

mod check_with_json {
    use super::*;

    #[test]
    fn prints_the_reply_then_one_object_for_each_part_that_differs() {
        let repository = with_claude_codex_and_github();
        repository.setup(&["setup", "--yes"]);
        repository.write(
            ".github/workflows/agent-notebook.yml",
            "name: agent-notebook\n",
        );
        let checked = repository.anb(&["--json", "setup", "--check"]);
        assert_eq!(checked.status.code(), Some(1), "{checked:?}");
        let objects: Vec<serde_json::Value> = stdout(&checked).lines().map(json).collect();
        assert_eq!(objects.len(), 2, "{checked:?}");
        assert_eq!(objects[0]["check"], true);
        assert!(objects[0]["files"].is_array());
        assert_eq!(
            objects[1],
            serde_json::json!({
                "code": "setup-differs",
                "level": "error",
                "file": ".github/workflows/agent-notebook.yml"
            })
        );
    }
}

mod a_new_notebook_named_by_a_path_through_a_link {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn is_named_from_the_repository_root() {
        let repository = Repository::new();
        let elsewhere = TempDir::new().unwrap();
        let link = elsewhere.path().join("shop");
        std::os::unix::fs::symlink(repository.root(), &link).unwrap();
        let output = repository
            .command(&["setup", "--agent", "none", "--ci", "none"])
            .env("ANB_NOTEBOOK", link.join(".agent-notebook"))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            stdout(&output),
            format!(
                "       Wrote .agent-notebook/config.toml
             min-version = \"{VERSION}\"
       Wrote .agent-notebook/.gitignore
"
            )
        );
    }
}

mod a_project_inside_the_home_directory {
    use super::*;

    #[test]
    fn names_its_files_from_its_root() {
        let repository = Repository::new();
        repository.write("CLAUDE.md", "# The shop\n");
        let output = Command::new(env!("CARGO_BIN_EXE_anb"))
            .current_dir(repository.root())
            .args(["setup", "--yes"])
            .env(
                "HOME",
                repository.root().canonicalize().unwrap().parent().unwrap(),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(
            stdout(&output).contains("       Wrote .claude/settings.json\n"),
            "{output:?}"
        );
    }
}
