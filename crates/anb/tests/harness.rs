//! The adapters' own parts in a repository: Claude Code's hook entries in
//! `.claude/settings.json`, beside whatever else the file holds, and Pi's
//! extension in `.pi/extensions/`.

use anb::harness::{ClaudeCode, Edit, Harness, Pi};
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
    fn into_a_repository_without_settings_writes_the_three_hook_entries() {
        let repository = TempDir::new().unwrap();
        assert_eq!(
            ClaudeCode.install(repository.path(), &full()),
            Ok(Edit::Wrote)
        );
        let written: Value = serde_json::from_str(&settings(repository.path())).unwrap();
        assert_eq!(
            written,
            json!({ "hooks": {
                "SessionStart": [entry(None)],
                "UserPromptSubmit": [entry(None)],
                "PreToolUse": [entry(Some("Read|Edit|Write"))],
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
                entry(Some("Read|Edit|Write"))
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
            ClaudeCode.install(repository.path(), &full()),
            Ok(Edit::Unchanged)
        );
        assert_eq!(settings(repository.path()), once);
    }

    #[test]
    fn and_removed_leaves_every_byte_of_a_team_s_settings_as_it_was() {
        let repository = repository_with(TEAM_SETTINGS);
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(ClaudeCode.remove(repository.path()), Ok(Edit::Removed));
        assert_eq!(settings(repository.path()), TEAM_SETTINGS);
    }

    #[test]
    fn and_removed_from_settings_it_created_leaves_an_empty_object() {
        let repository = TempDir::new().unwrap();
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(ClaudeCode.remove(repository.path()), Ok(Edit::Removed));
        assert_eq!(settings(repository.path()), "{}\n");
    }

    #[test]
    fn and_removed_from_empty_settings_of_a_team_leaves_the_file_as_it_was() {
        let repository = repository_with("{}\n");
        ClaudeCode.install(repository.path(), &full()).unwrap();
        assert_eq!(ClaudeCode.remove(repository.path()), Ok(Edit::Removed));
        assert_eq!(settings(repository.path()), "{}\n");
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
        })
    }

    fn link(places: &Places) -> Result<Vec<std::path::PathBuf>, Box<Message>> {
        let (repository, notebook, home) = places.directories();
        ClaudeCode.link_rules(&Directories {
            repository: &repository,
            notebook: &notebook,
            home: Some(&home),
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
                global: false
            })
        );
        assert_eq!(link(&places).unwrap().len(), 3);
        assert_eq!(
            linked(&places),
            Some(RuleLinks {
                shared: true,
                local: true,
                global: true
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
        assert_eq!(linked(&places).map(|links| links.missing()), Some(3));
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
        assert_eq!(Pi.install(repository.path(), &full()), Ok(Edit::Wrote));
        assert_eq!(extension(repository.path()).as_deref(), Some(TEXT));
        assert!(TEXT.starts_with("// managed-by: anb\n"));
    }

    #[test]
    fn installed_again_leaves_the_file_as_it_is() {
        let repository = TempDir::new().unwrap();
        Pi.install(repository.path(), &full()).unwrap();
        assert_eq!(Pi.install(repository.path(), &full()), Ok(Edit::Unchanged));
        assert_eq!(extension(repository.path()).as_deref(), Some(TEXT));
    }

    #[test]
    fn installed_over_an_earlier_extension_of_anb_replaces_it() {
        let repository = repository_with("// managed-by: anb\nexport default function (pi) {}\n");
        assert_eq!(Pi.install(repository.path(), &full()), Ok(Edit::Wrote));
        assert_eq!(extension(repository.path()).as_deref(), Some(TEXT));
    }

    #[test]
    fn installed_with_every_moment_switched_off_writes_nothing() {
        let repository = TempDir::new().unwrap();
        let silent = Delivery {
            session_start: false,
            first_touch: false,
            prompt: false,
            ..full()
        };
        assert_eq!(Pi.install(repository.path(), &silent), Ok(Edit::Unchanged));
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
    fn removed_takes_the_extension_away() {
        let repository = TempDir::new().unwrap();
        Pi.install(repository.path(), &full()).unwrap();
        assert_eq!(Pi.remove(repository.path()), Ok(Edit::Removed));
        assert_eq!(extension(repository.path()), None);
    }

    #[test]
    fn removed_leaves_an_extension_anb_did_not_write() {
        let repository = repository_with(TEAM_EXTENSION);
        assert_eq!(Pi.remove(repository.path()), Ok(Edit::Unchanged));
        assert_eq!(
            extension(repository.path()).as_deref(),
            Some(TEAM_EXTENSION)
        );
    }
}
