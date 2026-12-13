//! What each adapter installs in a repository: hook entries in the
//! harness's settings, Pi's extension, and the instruction block in the
//! file its agent reads, beside whatever else those files hold.

use anb::harness::{AgentsMd, ClaudeCode, Codex, Edit, Edits, Harness, Pi};
use anb_core::config::{Config, Delivery};
use anb_core::message::Message;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

const SETTINGS: &str = ".claude/settings.json";

/// A settings file a team keeps by hand: permissions, a hook of its own on
/// one of the events anb uses, and keys after `hooks`.
const TEAM_SETTINGS: &str = r#"{
  "permissions": {
    "allow": ["Bash(npm test:*)"],
    "deny": ["Read(./.env)"]
  },
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [ { "type": "command", "command": "./scripts/guard.sh" } ]
      }
    ]
  },
  "model": "opus"
}
"#;

fn repository_with(settings: &str) -> TempDir {
    let repository = TempDir::new().unwrap();
    fs::create_dir_all(repository.path().join(".claude")).unwrap();
    fs::write(repository.path().join(SETTINGS), settings).unwrap();
    repository
}

fn settings(repository: &Path) -> String {
    fs::read_to_string(repository.join(SETTINGS)).unwrap()
}

fn full() -> Delivery {
    Config::default().delivery
}

/// What an installation or a removal did to `file`.
fn edit_of(edits: Result<Edits, Box<Message>>, file: &str) -> Result<Edit, Box<Message>> {
    edits.map(|edits| {
        edits
            .into_iter()
            .find(|(path, _)| path == Path::new(file))
            .map_or_else(|| panic!("{file} is not among the files"), |(_, edit)| edit)
    })
}

/// The entry anb writes for one hook event, with the matcher it needs.
fn entry(matcher: Option<&str>) -> Value {
    let hooks = json!([{ "type": "command", "command": "anb hook --agent claude-code" }]);
    match matcher {
        Some(matcher) => json!({ "matcher": matcher, "hooks": hooks }),
        None => json!({ "hooks": hooks }),
    }
}

mod installed {
    use super::*;

    #[test]
    fn into_a_repository_without_settings_writes_the_two_hook_entries_of_the_defaults() {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            edit_of(ClaudeCode.install(repository.path(), &full()), SETTINGS),
            Ok(Edit::Wrote)
        );
        let written: Value = serde_json::from_str(&settings(repository.path())).unwrap();
        assert_eq!(
            written,
            json!({ "hooks": {
                "SessionStart": [entry(None)],
                "PreToolUse": [entry(Some("Read|Edit|Write|Grep|Bash|PowerShell"))],
            } })
        );
    }

    #[test]
    fn writes_an_entry_only_for_a_moment_that_is_switched_on() {
        let repository = TempDir::new().unwrap();
        let session_only = Delivery {
            first_touch: false,
            prompt: false,
            ..full()
        };
        ClaudeCode
            .install(repository.path(), &session_only)
            .unwrap();
        let written: Value = serde_json::from_str(&settings(repository.path())).unwrap();
        assert_eq!(
            written,
            json!({ "hooks": { "SessionStart": [entry(None)] } })
        );
    }

    #[test]
    fn beside_a_team_s_settings_keeps_their_keys_in_order_their_hooks_and_permissions() {
        let repository = repository_with(TEAM_SETTINGS);
        ClaudeCode.install(repository.path(), &full()).unwrap();
        let written: Value = serde_json::from_str(&settings(repository.path())).unwrap();
        let keys: Vec<&String> = written.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["permissions", "hooks", "model"]);
        let team: Value = serde_json::from_str(TEAM_SETTINGS).unwrap();
        assert_eq!(written["permissions"], team["permissions"]);
        assert_eq!(written["model"], team["model"]);
        assert_eq!(
            written["hooks"]["PreToolUse"],
            json!([
                team["hooks"]["PreToolUse"][0],
                entry(Some("Read|Edit|Write|Grep|Bash|PowerShell"))
            ])
        );
        assert_eq!(written["hooks"]["SessionStart"], json!([entry(None)]));
    }

    #[test]
    fn again_leaves_the_file_as_it_is() {
        let repository = repository_with(TEAM_SETTINGS);
        ClaudeCode.install(repository.path(), &full()).unwrap();
        let once = settings(repository.path());
        assert_eq!(
            edit_of(ClaudeCode.install(repository.path(), &full()), SETTINGS),
            Ok(Edit::Unchanged)
        );
        assert_eq!(settings(repository.path()), once);
    }

    #[test]
    fn and_removed_leaves_every_byte_of_a_team_s_settings_as_it_was() {
        let repository = repository_with(TEAM_SETTINGS);
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(
            edit_of(ClaudeCode.remove(repository.path()), SETTINGS),
            Ok(Edit::Removed)
        );
        assert_eq!(settings(repository.path()), TEAM_SETTINGS);
    }

    #[test]
    fn and_removed_from_settings_it_created_deletes_the_file() {
        let repository = TempDir::new().unwrap();
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(
            edit_of(ClaudeCode.remove(repository.path()), SETTINGS),
            Ok(Edit::Removed)
        );
        assert!(!repository.path().join(SETTINGS).exists());
    }

    #[test]
    fn and_removed_from_empty_settings_of_a_team_deletes_the_file_that_held_only_its_entries() {
        let repository = repository_with("{}\n");
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(
            edit_of(ClaudeCode.remove(repository.path()), SETTINGS),
            Ok(Edit::Removed)
        );
        assert!(!repository.path().join(SETTINGS).exists());
    }

    #[test]
    fn into_hooks_of_another_shape_is_refused_with_the_entry_to_add_by_hand() {
        let odd = "{ \"hooks\": [\"./scripts/guard.sh\"] }\n";
        let repository = repository_with(odd);
        let refusal = ClaudeCode.install(repository.path(), &full()).unwrap_err();
        assert!(matches!(*refusal, Message::BadHooks { .. }), "{refusal:?}");
        assert_eq!(settings(repository.path()), odd);
    }

    #[test]
    fn into_settings_that_are_not_json_is_refused_with_the_entry_to_add_by_hand() {
        let broken = "{ \"permissions\": { \"allow\": [ }\n";
        let repository = repository_with(broken);
        let refusal = ClaudeCode.install(repository.path(), &full()).unwrap_err();
        let Message::NotJson { file, entry } = *refusal else {
            panic!("{refusal:?}");
        };
        assert_eq!(file, SETTINGS);
        let entry: Value = serde_json::from_str(&entry).unwrap();
        assert_eq!(entry["hooks"]["SessionStart"], json!([super::entry(None)]));
        assert_eq!(settings(repository.path()), broken);
    }
}

/// Hook entries a person wrote around anb's command, so that a machine
/// without anb runs nothing and reports no failed hook.
mod entries_that_wrap_the_hook_command {
    use super::*;

    const GUARDED: &str =
        "if command -v anb >/dev/null 2>&1; then anb hook --agent claude-code; fi";
    const TOUCH: &str = "Read|Edit|Write|Grep|Bash|PowerShell";

    fn group(matcher: Option<&str>, command: &str) -> Value {
        let hooks = json!([{ "type": "command", "command": command }]);
        match matcher {
            Some(matcher) => json!({ "matcher": matcher, "hooks": hooks }),
            None => json!({ "hooks": hooks }),
        }
    }

    /// Settings whose entry for each moment of the defaults runs `command`.
    fn settings_running(command: &str) -> String {
        let settings = json!({ "hooks": {
            "SessionStart": [group(None, command)],
            "PreToolUse": [group(Some(TOUCH), command)],
        } });
        format!("{}\n", serde_json::to_string_pretty(&settings).unwrap())
    }

    fn written(repository: &Path) -> Value {
        serde_json::from_str(&settings(repository)).unwrap()
    }

    #[test]
    fn are_anb_s_own_and_an_installation_leaves_them_as_they_are() {
        for command in [
            GUARDED,
            "command -v anb >/dev/null 2>&1 && anb hook --agent claude-code",
            "anb hook --agent claude-code 2>/dev/null || true",
            "pnpm exec anb hook --agent claude-code",
            "\"$HOME/.local/bin/anb\" hook --agent claude-code",
            "if (Get-Command anb -ErrorAction SilentlyContinue) { anb hook --agent claude-code }",
        ] {
            let before = settings_running(command);
            let repository = repository_with(&before);
            assert_eq!(
                edit_of(ClaudeCode.install(repository.path(), &full()), SETTINGS),
                Ok(Edit::Unchanged),
                "{command}"
            );
            assert_eq!(settings(repository.path()), before, "{command}");
        }
    }

    #[test]
    fn are_removed_with_everything_else_anb_installed() {
        let repository = repository_with(&settings_running(GUARDED));
        assert_eq!(
            edit_of(ClaudeCode.remove(repository.path()), SETTINGS),
            Ok(Edit::Removed)
        );
        assert!(!repository.path().join(SETTINGS).exists());
    }

    #[test]
    fn stay_when_an_installation_adds_the_entry_of_a_moment_they_lack() {
        let session_start_alone = json!({ "hooks": { "SessionStart": [group(None, GUARDED)] } });
        let repository = repository_with(&session_start_alone.to_string());
        assert_eq!(
            edit_of(ClaudeCode.install(repository.path(), &full()), SETTINGS),
            Ok(Edit::Wrote)
        );
        assert_eq!(
            written(repository.path()),
            json!({ "hooks": {
                "SessionStart": [group(None, GUARDED)],
                "PreToolUse": [entry(Some(TOUCH))],
            } })
        );
    }

    #[test]
    fn stay_and_a_second_entry_for_the_same_moment_goes() {
        let doubled = json!({ "hooks": {
            "SessionStart": [group(None, GUARDED), entry(None)],
            "PreToolUse": [group(Some(TOUCH), GUARDED), entry(Some(TOUCH))],
        } });
        let repository = repository_with(&doubled.to_string());
        assert_eq!(
            edit_of(ClaudeCode.install(repository.path(), &full()), SETTINGS),
            Ok(Edit::Wrote)
        );
        assert_eq!(
            written(repository.path()),
            serde_json::from_str::<Value>(&settings_running(GUARDED)).unwrap()
        );
    }

    #[test]
    fn around_the_command_of_an_earlier_release_are_replaced_by_this_release_s_entries() {
        let earlier = "if command -v anb >/dev/null 2>&1; then anb hook; fi";
        let repository = repository_with(&settings_running(earlier));
        assert_eq!(
            edit_of(ClaudeCode.install(repository.path(), &full()), SETTINGS),
            Ok(Edit::Wrote)
        );
        assert_eq!(
            written(repository.path()),
            json!({ "hooks": {
                "SessionStart": [entry(None)],
                "PreToolUse": [entry(Some(TOUCH))],
            } })
        );
    }

    #[test]
    fn are_not_what_a_command_is_that_only_quotes_the_hook_command() {
        let quoting = "echo 'run anb hook --agent claude-code by hand'";
        let before = settings_running(quoting);
        let repository = repository_with(&before);
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(
            written(repository.path()),
            json!({ "hooks": {
                "SessionStart": [group(None, quoting), entry(None)],
                "PreToolUse": [group(Some(TOUCH), quoting), entry(Some(TOUCH))],
            } })
        );
        ClaudeCode.remove(repository.path()).unwrap();
        assert_eq!(settings(repository.path()), before);
    }
}

/// The three links that hand the notebook's rule directories to Claude
/// Code, which loads rule files from `.claude/rules/` itself.
#[cfg(unix)]
mod rule_links {
    use super::*;
    use anb::harness::{Directories, RuleLinks};

    struct Places {
        _directory: TempDir,
        repository: std::path::PathBuf,
        home: std::path::PathBuf,
    }

    impl Places {
        fn new() -> Self {
            let directory = TempDir::new().unwrap();
            let repository = directory.path().join("project");
            let home = directory.path().join("home");
            fs::create_dir_all(repository.join(".agent-notebook/rules")).unwrap();
            fs::create_dir_all(home.join(".agent-notebook/rules")).unwrap();
            Self {
                _directory: directory,
                repository,
                home,
            }
        }

        fn notebook(&self) -> std::path::PathBuf {
            self.repository.join(".agent-notebook")
        }

        fn directories(&self) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
            (self.repository.clone(), self.notebook(), self.home.clone())
        }
    }

    fn linked(places: &Places) -> Option<RuleLinks> {
        let (repository, notebook, home) = places.directories();
        ClaudeCode.rule_links(&Directories {
            repository: &repository,
            notebook: &notebook,
            home: Some(&home),
            config_dir: Some(&home.join(".claude")),
        })
    }

    fn link(places: &Places) -> Result<Vec<std::path::PathBuf>, Box<Message>> {
        let (repository, notebook, home) = places.directories();
        ClaudeCode.link_rules(&Directories {
            repository: &repository,
            notebook: &notebook,
            home: Some(&home),
            config_dir: Some(&home.join(".claude")),
        })
    }

    #[test]
    fn are_written_where_claude_code_loads_rules_and_the_project_s_stay_inside_the_project() {
        let places = Places::new();
        assert_eq!(
            linked(&places),
            Some(RuleLinks {
                shared: false,
                local: false,
                global: Some(false)
            })
        );
        assert_eq!(link(&places).unwrap().len(), 3);
        assert_eq!(
            linked(&places),
            Some(RuleLinks {
                shared: true,
                local: true,
                global: Some(true)
            })
        );
        assert_eq!(
            fs::read_link(places.repository.join(".claude/rules/agent-notebook")).unwrap(),
            Path::new("../../.agent-notebook/rules")
        );
        assert_eq!(
            fs::read_link(places.repository.join(".claude/rules/agent-notebook-local")).unwrap(),
            Path::new("../../.agent-notebook/local/rules")
        );
    }

    #[test]
    fn already_there_are_left_as_they_are() {
        let places = Places::new();
        link(&places).unwrap();
        assert_eq!(link(&places).unwrap(), Vec::<std::path::PathBuf>::new());
    }

    #[test]
    fn are_refused_where_something_anb_did_not_write_stands() {
        let places = Places::new();
        fs::create_dir_all(places.repository.join(".claude/rules/agent-notebook")).unwrap();
        let refusal = link(&places).unwrap_err();
        let Message::NotManaged { file, entry } = *refusal else {
            panic!("{refusal:?}");
        };
        assert_eq!(file, ".claude/rules/agent-notebook");
        assert_eq!(
            entry,
            ".claude/rules/agent-notebook -> ../../.agent-notebook/rules"
        );
        assert_eq!(
            linked(&places),
            Some(RuleLinks {
                shared: false,
                local: false,
                global: Some(false)
            })
        );
    }
}

/// The instruction block as an agent that reads AGENTS.md finds it.
const BLOCK: &str = "<!-- agent-notebook:begin -->
This repository keeps what the team knows in `.agent-notebook/`, one Markdown file per record: `rules/`, `decisions/`, `notes/` and `tasks/`. `archive/` holds records that have ended.
Before you decide how something should work, look for a record: `anb list <text>` searches names and titles, and the files are plain Markdown.
If no line beginning `agent-notebook:` was printed when this session started, run `anb context` now, and run `anb context <path>` before you change a file.
`anb --help` lists the commands.
<!-- agent-notebook:end -->
";

fn read(repository: &Path, file: &str) -> String {
    fs::read_to_string(repository.join(file)).unwrap()
}

mod the_instruction_block {
    use super::*;

    #[test]
    fn written_into_a_repository_without_agents_md_is_the_file() {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            AgentsMd.install(repository.path(), &full()),
            Ok(vec![("AGENTS.md".into(), Edit::Wrote)])
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), BLOCK);
    }

    #[test]
    fn leaves_out_the_line_on_anb_context_when_nothing_is_delivered_at_session_start() {
        let repository = TempDir::new().unwrap();
        let without = Delivery {
            session_start: false,
            ..full()
        };
        AgentsMd.install(repository.path(), &without).unwrap();
        let line = BLOCK.lines().nth(3).unwrap();
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            BLOCK.replace(&format!("{line}\n"), "")
        );
    }

    /// An AGENTS.md a team keeps by hand.
    const TEAM_AGENTS_MD: &str = "# Agents\n\nRun `pnpm test` before you push.\n";

    fn repository_with_agents_md(text: &str) -> TempDir {
        let repository = TempDir::new().unwrap();
        fs::write(repository.path().join("AGENTS.md"), text).unwrap();
        repository
    }

    #[test]
    fn written_into_a_team_s_file_follows_its_text_after_a_blank_line() {
        let repository = repository_with_agents_md(TEAM_AGENTS_MD);
        AgentsMd.install(repository.path(), &full()).unwrap();
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            format!("{TEAM_AGENTS_MD}\n{BLOCK}")
        );
    }

    #[test]
    fn written_again_leaves_the_file_as_it_is() {
        let repository = repository_with_agents_md(TEAM_AGENTS_MD);
        AgentsMd.install(repository.path(), &full()).unwrap();
        assert_eq!(
            AgentsMd.install(repository.path(), &full()),
            Ok(vec![("AGENTS.md".into(), Edit::Unchanged)])
        );
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            format!("{TEAM_AGENTS_MD}\n{BLOCK}")
        );
    }

    #[test]
    fn updated_changes_no_byte_outside_its_markers() {
        let before = "# Agents\n\n";
        let after = "\n## Releases\n\nTag from main only.";
        let old = "<!-- agent-notebook:begin -->\nAn older text of the block.\n<!-- agent-notebook:end -->\n";
        let repository = repository_with_agents_md(&format!("{before}{old}{after}"));
        assert_eq!(
            AgentsMd.install(repository.path(), &full()),
            Ok(vec![("AGENTS.md".into(), Edit::Wrote)])
        );
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            format!("{before}{BLOCK}{after}")
        );
    }

    #[test]
    fn removed_leaves_every_byte_of_a_team_s_file_as_it_was() {
        let repository = repository_with_agents_md(TEAM_AGENTS_MD);
        AgentsMd.install(repository.path(), &full()).unwrap();
        assert_eq!(
            AgentsMd.remove(repository.path()),
            Ok(vec![("AGENTS.md".into(), Edit::Removed)])
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), TEAM_AGENTS_MD);
    }

    #[test]
    fn removed_from_between_a_team_s_sections_leaves_both_sections_as_they_were() {
        let before = "# Agents\n\n";
        let after = "\n## Releases\n\nTag from main only.\n";
        let repository = repository_with_agents_md(&format!("{before}{BLOCK}{after}"));
        AgentsMd.remove(repository.path()).unwrap();
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            format!("{before}{after}")
        );
    }

    #[test]
    fn removed_from_the_file_it_created_takes_the_file_away() {
        let repository = TempDir::new().unwrap();
        AgentsMd.install(repository.path(), &full()).unwrap();
        assert_eq!(
            AgentsMd.remove(repository.path()),
            Ok(vec![("AGENTS.md".into(), Edit::Removed)])
        );
        assert!(!repository.path().join("AGENTS.md").exists());
    }

    #[test]
    fn removed_from_a_file_without_it_leaves_the_file_as_it_is() {
        let repository = repository_with_agents_md(TEAM_AGENTS_MD);
        assert_eq!(
            AgentsMd.remove(repository.path()),
            Ok(vec![("AGENTS.md".into(), Edit::Unchanged)])
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), TEAM_AGENTS_MD);
    }

    #[test]
    fn opened_and_never_closed_is_refused_and_the_file_left_as_it_is() {
        let unclosed = "# Agents\n\n<!-- agent-notebook:begin -->\nA block someone cut short.\n";
        let repository = repository_with_agents_md(unclosed);
        let refusal = AgentsMd.install(repository.path(), &full()).unwrap_err();
        assert!(
            matches!(*refusal, Message::UnclosedBlock { ref file } if file == "AGENTS.md"),
            "{refusal:?}"
        );
        assert!(AgentsMd.remove(repository.path()).is_err());
        assert_eq!(read(repository.path(), "AGENTS.md"), unclosed);
    }
}

/// Claude Code reads `CLAUDE.md`; it reads `AGENTS.md` where no
/// `CLAUDE.md` exists, and through a `CLAUDE.md` that imports it.
mod claude_code_s_instruction_block {
    use super::*;

    const IMPORTING: &str = "# Claude\n\nSee @AGENTS.md for the project's instructions.\n";

    fn repository_with(files: &[(&str, &str)]) -> TempDir {
        let repository = TempDir::new().unwrap();
        for (file, text) in files {
            fs::write(repository.path().join(file), text).unwrap();
        }
        repository
    }

    #[test]
    fn goes_into_a_new_claude_md_where_neither_file_exists() {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            edit_of(ClaudeCode.install(repository.path(), &full()), "CLAUDE.md"),
            Ok(Edit::Wrote)
        );
        assert_eq!(read(repository.path(), "CLAUDE.md"), BLOCK);
        assert!(!repository.path().join("AGENTS.md").exists());
    }

    #[test]
    fn goes_into_agents_md_when_claude_md_imports_it_and_claude_md_is_unchanged() {
        let repository = repository_with(&[("CLAUDE.md", IMPORTING), ("AGENTS.md", "# Agents\n")]);
        let edits = ClaudeCode.install(repository.path(), &full());
        assert_eq!(edit_of(edits.clone(), "CLAUDE.md"), Ok(Edit::Unchanged));
        assert_eq!(edit_of(edits, "AGENTS.md"), Ok(Edit::Wrote));
        assert_eq!(read(repository.path(), "CLAUDE.md"), IMPORTING);
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            format!("# Agents\n\n{BLOCK}")
        );
    }

    #[cfg(unix)]
    #[test]
    fn goes_into_agents_md_when_claude_md_is_a_link_to_it() {
        let repository = repository_with(&[("AGENTS.md", "# Agents\n")]);
        std::os::unix::fs::symlink("AGENTS.md", repository.path().join("CLAUDE.md")).unwrap();
        let edits = ClaudeCode.install(repository.path(), &full());
        assert_eq!(edit_of(edits.clone(), "CLAUDE.md"), Ok(Edit::Unchanged));
        assert_eq!(edit_of(edits, "AGENTS.md"), Ok(Edit::Wrote));
        assert_eq!(
            read(repository.path(), "AGENTS.md"),
            format!("# Agents\n\n{BLOCK}")
        );
    }

    #[test]
    fn goes_into_claude_md_when_it_only_quotes_the_import_in_code() {
        let quoting = "# Claude\n\nWrite `@AGENTS.md` to import the file.\n";
        let repository = repository_with(&[("CLAUDE.md", quoting), ("AGENTS.md", "# Agents\n")]);
        let edits = ClaudeCode.install(repository.path(), &full());
        assert_eq!(edit_of(edits.clone(), "CLAUDE.md"), Ok(Edit::Wrote));
        assert_eq!(
            read(repository.path(), "CLAUDE.md"),
            format!("{quoting}\n{BLOCK}")
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), "# Agents\n");
    }

    #[test]
    fn goes_into_agents_md_where_no_claude_md_exists_and_creates_none() {
        let repository = repository_with(&[("AGENTS.md", "# Agents\n")]);
        let edits = ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(
            edits,
            vec![
                (SETTINGS.into(), Edit::Wrote),
                ("AGENTS.md".into(), Edit::Wrote)
            ]
        );
        assert!(!repository.path().join("CLAUDE.md").exists());
    }

    #[test]
    fn goes_into_the_claude_md_a_project_keeps_under_dot_claude() {
        let repository = TempDir::new().unwrap();
        fs::create_dir_all(repository.path().join(".claude")).unwrap();
        fs::write(repository.path().join(".claude/CLAUDE.md"), "# Claude\n").unwrap();
        fs::write(repository.path().join("AGENTS.md"), "# Agents\n").unwrap();
        let edits = ClaudeCode.install(repository.path(), &full());
        assert_eq!(edit_of(edits, ".claude/CLAUDE.md"), Ok(Edit::Wrote));
        assert_eq!(
            read(repository.path(), ".claude/CLAUDE.md"),
            format!("# Claude\n\n{BLOCK}")
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), "# Agents\n");
    }

    #[test]
    fn goes_into_agents_md_when_the_claude_md_under_dot_claude_imports_it() {
        let repository = TempDir::new().unwrap();
        fs::create_dir_all(repository.path().join(".claude")).unwrap();
        fs::write(
            repository.path().join(".claude/CLAUDE.md"),
            "@../AGENTS.md\n",
        )
        .unwrap();
        fs::write(repository.path().join("AGENTS.md"), "# Agents\n").unwrap();
        let edits = ClaudeCode.install(repository.path(), &full());
        assert_eq!(
            edit_of(edits.clone(), ".claude/CLAUDE.md"),
            Ok(Edit::Unchanged)
        );
        assert_eq!(edit_of(edits, "AGENTS.md"), Ok(Edit::Wrote));
    }

    #[test]
    fn is_removed_from_the_file_it_was_written_into() {
        let repository = repository_with(&[("CLAUDE.md", IMPORTING), ("AGENTS.md", "# Agents\n")]);
        ClaudeCode.install(repository.path(), &full()).unwrap();
        let edits = ClaudeCode.remove(repository.path());
        assert_eq!(edit_of(edits, "AGENTS.md"), Ok(Edit::Removed));
        assert_eq!(read(repository.path(), "AGENTS.md"), "# Agents\n");
        assert_eq!(read(repository.path(), "CLAUDE.md"), IMPORTING);
    }
}

/// Codex reads hooks from `.codex/hooks.json` and its instructions from
/// `AGENTS.md`.
mod codex {
    use super::*;

    const HOOKS_JSON: &str = ".codex/hooks.json";

    fn entry(matcher: Option<&str>) -> Value {
        let hooks = json!([{ "type": "command", "command": "anb hook --agent codex" }]);
        match matcher {
            Some(matcher) => json!({ "matcher": matcher, "hooks": hooks }),
            None => json!({ "hooks": hooks }),
        }
    }

    #[test]
    fn installed_into_a_repository_without_hooks_writes_the_two_entries_of_the_defaults_and_the_block()
     {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            Codex.install(repository.path(), &full()),
            Ok(vec![
                (HOOKS_JSON.into(), Edit::Wrote),
                ("AGENTS.md".into(), Edit::Wrote)
            ])
        );
        let written: Value = serde_json::from_str(&read(repository.path(), HOOKS_JSON)).unwrap();
        assert_eq!(
            written,
            json!({ "hooks": {
                "SessionStart": [entry(None)],
                "PreToolUse": [entry(Some("apply_patch|Bash"))],
            } })
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), BLOCK);
    }

    #[test]
    fn removed_leaves_every_byte_of_a_team_s_hooks_and_agents_md_as_they_were() {
        let team_hooks = "{\n  \"hooks\": {\n    \"Stop\": [\n      { \"hooks\": [ { \"type\": \"command\", \"command\": \"./scripts/notify.sh\" } ] }\n    ]\n  }\n}\n";
        let repository = TempDir::new().unwrap();
        fs::create_dir_all(repository.path().join(".codex")).unwrap();
        fs::write(repository.path().join(HOOKS_JSON), team_hooks).unwrap();
        fs::write(repository.path().join("AGENTS.md"), "# Agents\n").unwrap();
        Codex.install(repository.path(), &full()).unwrap();
        assert_eq!(
            Codex.remove(repository.path()),
            Ok(vec![
                (HOOKS_JSON.into(), Edit::Removed),
                ("AGENTS.md".into(), Edit::Removed)
            ])
        );
        assert_eq!(read(repository.path(), HOOKS_JSON), team_hooks);
        assert_eq!(read(repository.path(), "AGENTS.md"), "# Agents\n");
    }
}

/// The extension anb writes for Pi: a file of its own, which nothing but
/// anb edits.
mod pi_extension {
    use super::*;

    const EXTENSION: &str = ".pi/extensions/agent-notebook.ts";

    /// The extension as the repository keeps it, which an installation
    /// writes byte for byte.
    const TEXT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/harness/pi/agent-notebook.ts"
    ));

    fn extension(repository: &Path) -> Option<String> {
        fs::read_to_string(repository.join(EXTENSION)).ok()
    }

    fn repository_with(extension: &str) -> TempDir {
        let repository = TempDir::new().unwrap();
        fs::create_dir_all(repository.path().join(".pi/extensions")).unwrap();
        fs::write(repository.path().join(EXTENSION), extension).unwrap();
        repository
    }

    /// An extension of the same name that a team wrote itself.
    const TEAM_EXTENSION: &str = "export default function (pi) {}\n";

    #[test]
    fn installed_into_a_repository_writes_the_extension_byte_for_byte() {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            edit_of(Pi.install(repository.path(), &full()), EXTENSION),
            Ok(Edit::Wrote)
        );
        assert_eq!(extension(repository.path()).as_deref(), Some(TEXT));
        assert!(TEXT.starts_with("// managed-by: anb\n"));
    }

    #[test]
    fn installed_again_leaves_the_file_as_it_is() {
        let repository = TempDir::new().unwrap();
        Pi.install(repository.path(), &full()).unwrap();
        assert_eq!(
            edit_of(Pi.install(repository.path(), &full()), EXTENSION),
            Ok(Edit::Unchanged)
        );
        assert_eq!(extension(repository.path()).as_deref(), Some(TEXT));
    }

    #[test]
    fn installed_over_an_earlier_extension_of_anb_replaces_it() {
        let repository = repository_with("// managed-by: anb\nexport default function (pi) {}\n");
        assert_eq!(
            edit_of(Pi.install(repository.path(), &full()), EXTENSION),
            Ok(Edit::Wrote)
        );
        assert_eq!(extension(repository.path()).as_deref(), Some(TEXT));
    }

    #[test]
    fn installed_with_every_moment_switched_off_writes_no_extension() {
        let repository = TempDir::new().unwrap();
        let silent = Delivery {
            session_start: false,
            first_touch: false,
            prompt: false,
            ..full()
        };
        assert_eq!(
            edit_of(Pi.install(repository.path(), &silent), EXTENSION),
            Ok(Edit::Unchanged)
        );
        assert_eq!(extension(repository.path()), None);
    }

    #[test]
    fn installed_over_an_extension_anb_did_not_write_is_refused_and_leaves_it() {
        let repository = repository_with(TEAM_EXTENSION);
        let refusal = Pi.install(repository.path(), &full()).unwrap_err();
        let Message::NotManaged { file, .. } = *refusal else {
            panic!("{refusal:?}");
        };
        assert_eq!(file, EXTENSION);
        assert_eq!(
            extension(repository.path()).as_deref(),
            Some(TEAM_EXTENSION)
        );
    }

    #[test]
    fn installed_writes_the_instruction_block_into_agents_md_as_well() {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            edit_of(Pi.install(repository.path(), &full()), "AGENTS.md"),
            Ok(Edit::Wrote)
        );
        assert_eq!(read(repository.path(), "AGENTS.md"), BLOCK);
        assert_eq!(
            edit_of(Pi.remove(repository.path()), "AGENTS.md"),
            Ok(Edit::Removed)
        );
    }

    #[test]
    fn removed_takes_the_extension_away() {
        let repository = TempDir::new().unwrap();
        Pi.install(repository.path(), &full()).unwrap();
        assert_eq!(
            edit_of(Pi.remove(repository.path()), EXTENSION),
            Ok(Edit::Removed)
        );
        assert_eq!(extension(repository.path()), None);
    }

    #[test]
    fn removed_leaves_an_extension_anb_did_not_write() {
        let repository = repository_with(TEAM_EXTENSION);
        assert_eq!(
            edit_of(Pi.remove(repository.path()), EXTENSION),
            Ok(Edit::Unchanged)
        );
        assert_eq!(
            extension(repository.path()).as_deref(),
            Some(TEAM_EXTENSION)
        );
    }
}

/// What the Claude Code adapter reads from a recorded hook event.
mod claude_code_event {
    use super::*;
    use anb::harness::Hooks;

    const SESSION_START: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/harness/claude-code/session-start-startup.json"
    ));

    #[test]
    fn names_the_configuration_directory_that_holds_the_session_s_transcript() {
        let event = ClaudeCode.event(SESSION_START.as_bytes()).unwrap();
        assert_eq!(
            event.config_dir.as_deref(),
            Some(Path::new("/home/user/.claude"))
        );
    }
}
