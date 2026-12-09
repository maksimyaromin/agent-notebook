//! A notebook written in a format newer than this build reads: every
//! command answers with that one fact and leaves the notebook as it found
//! it, and the session hook passes the fact on to the agent.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

/// A project whose notebook a later anb migrated: the old settings file
/// names format 2, the new one beside it says the same, and the record has
/// no `id` field.
struct Project {
    _directory: TempDir,
    root: PathBuf,
    home: PathBuf,
}

impl Project {
    fn new() -> Self {
        let directory = TempDir::new().unwrap();
        let root = directory.path().join("project");
        let home = directory.path().join("home");
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(&home).unwrap();
        Project {
            _directory: directory,
            root,
            home,
        }
    }

    fn migrated() -> Self {
        let project = Project::new();
        project.write(".agent-notebook/config", "format: 2\n");
        project.write(".agent-notebook/config.toml", "format = 2\n");
        project.write(".agent-notebook/.gitignore", "local/\n");
        project.write(
            ".agent-notebook/tasks/task.search-is-cached.md",
            "---\ntitle: Search is cached\ncreated: 2026-12-02\n---\n",
        );
        project
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_anb"));
        command
            .current_dir(&self.root)
            .env("HOME", &self.home)
            .env("ANB_BY", "Ada")
            .env_remove("ANB_NOTEBOOK")
            .env_remove("ANB_SESSION")
            .env_remove("CODEX_THREAD_ID")
            .env_remove("CLAUDE_ENV_FILE");
        command
    }

    fn anb(&self, line: &[&str]) -> Output {
        self.command().arg("--json").args(line).output().unwrap()
    }

    /// Every file and directory under the project, with each file's bytes.
    fn tree(&self) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        let mut tree = BTreeMap::new();
        collect(&self.root, &self.root, &mut tree);
        tree
    }
}

fn collect(root: &Path, directory: &Path, tree: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let relative = path.strip_prefix(root).unwrap().to_path_buf();
        if path.is_dir() {
            tree.insert(relative, None);
            collect(root, &path, tree);
        } else {
            tree.insert(relative, Some(fs::read(&path).unwrap()));
        }
    }
}

/// The refusal a command printed, read from the stream refusals use.
fn refusal(output: &Output) -> Value {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stderr).unwrap()
}

#[test]
fn add_is_refused_as_a_newer_format_and_writes_nothing() {
    let project = Project::migrated();
    let before = project.tree();
    let added = project.anb(&["add", "task", "Search costs credits"]);
    assert_eq!(refusal(&added)["error"], "newer-format");
    assert_eq!(project.tree(), before);
}

/// The version `anb --version` reports, which a refusal names.
fn installed_version(project: &Project) -> String {
    let output = project.command().arg("--version").output().unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    printed.split_whitespace().last().unwrap().to_owned()
}

#[test]
fn a_notebook_with_the_format_2_settings_file_alone_is_refused() {
    let project = Project::migrated();
    fs::remove_file(project.root.join(".agent-notebook/config")).unwrap();
    let before = project.tree();
    let added = project.anb(&["add", "task", "Search costs credits"]);
    assert_eq!(refusal(&added)["error"], "newer-format");
    assert_eq!(project.tree(), before);
}

/// A migration writes the old settings line first and the new settings
/// file last, so a run that stopped between them leaves the line alone.
#[test]
fn a_notebook_whose_old_settings_name_format_2_alone_is_refused() {
    let project = Project::migrated();
    fs::remove_file(project.root.join(".agent-notebook/config.toml")).unwrap();
    let before = project.tree();
    let added = project.anb(&["add", "task", "Search costs credits"]);
    assert_eq!(refusal(&added)["error"], "newer-format");
    assert_eq!(project.tree(), before);
}

#[test]
fn every_command_answers_with_the_newer_format_and_changes_no_file() {
    let project = Project::migrated();
    let before = project.tree();
    let lines: &[&[&str]] = &[
        &["recall"],
        &["add", "task", "Search costs credits"],
        &["start", "task.search-is-cached"],
        &["submit", "task.search-is-cached"],
        &["close", "task.search-is-cached", "--body", "Metered."],
        &["reopen", "task.search-is-cached"],
        &["hold", "task.search-is-cached", "--reason", "waits"],
        &["unhold", "task.search-is-cached"],
        &["block", "task.search-is-cached", "task.other"],
        &["unblock", "task.search-is-cached", "task.other"],
        &["comment", "task.search-is-cached", "--body", "Seen."],
        &["retire", "note.search"],
        &["ready"],
        &["list"],
        &["show", "task.search-is-cached"],
        &["status"],
        &["check"],
        &["import", "elsewhere"],
        &["migrate"],
        &["debt"],
        &["archive", "task.search-is-cached"],
        &["restore", "task.search-is-cached"],
        &["delete", "task.search-is-cached"],
        &[
            "edit",
            "task.search-is-cached",
            "--title",
            "Search is billed",
        ],
        &["graph"],
        &["setup", "--agent", "claude-code"],
        &["skill", ".agents/skills/anb"],
    ];
    for line in lines {
        let answered = project.anb(line);
        assert_eq!(refusal(&answered)["error"], "newer-format", "on {line:?}");
    }
    assert_eq!(project.tree(), before);
}

#[test]
fn the_refusal_names_the_installed_version() {
    let project = Project::migrated();
    let listed = project.anb(&["list"]);
    let message = refusal(&listed)["message"].as_str().unwrap().to_owned();
    assert!(message.contains(&installed_version(&project)), "{message}");
}

#[test]
fn a_recall_refuses_when_the_global_notebook_is_in_a_newer_format() {
    let project = Project::new();
    let global = project.home.join(".agent-notebook");
    fs::create_dir_all(&global).unwrap();
    fs::write(global.join("config.toml"), "format = 2\n").unwrap();
    let recalled = refusal(&project.anb(&["recall"]));
    assert_eq!(recalled["error"], "newer-format");
    let message = recalled["message"].as_str().unwrap();
    assert!(message.contains(&global.display().to_string()), "{message}");
}

/// A later anb moved this project's personal records under its own
/// notebook, so the personal store 0.10 writes is one nothing reads.
#[test]
fn a_personal_write_is_refused_when_the_projects_notebook_is_newer() {
    let project = Project::migrated();
    let home = project.home.clone();
    let before = (project.tree(), listing(&home));
    let added = project.anb(&["--personal", "add", "note", "Search costs credits"]);
    assert_eq!(refusal(&added)["error"], "newer-format");
    assert_eq!((project.tree(), listing(&home)), before);
}

fn listing(directory: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut tree = BTreeMap::new();
    collect(directory, directory, &mut tree);
    tree
}

#[test]
fn a_notebook_whose_settings_name_format_1_takes_writes() {
    let project = Project::new();
    project.write(".agent-notebook/config", "format: 1\n");
    let added = project.anb(&["add", "task", "Search costs credits"]);
    assert_eq!(added.status.code(), Some(0), "{added:?}");
}

mod hook {
    use super::*;

    fn context(output: &Output) -> String {
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            payload["hookSpecificOutput"]["hookEventName"],
            "SessionStart"
        );
        payload["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    #[test]
    fn the_session_start_asks_the_agent_to_have_anb_updated_and_changes_no_file() {
        let project = Project::migrated();
        let before = project.tree();
        let hooked = project.command().arg("hook").output().unwrap();
        let context = context(&hooked);
        assert!(context.contains(&installed_version(&project)), "{context}");
        assert!(context.contains("update"), "{context}");
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn the_session_start_carries_the_fact_without_the_refusal_document() {
        let project = Project::migrated();
        let hooked = project.command().arg("hook").output().unwrap();
        let context = context(&hooked);
        assert!(!context.contains("newer-format"), "{context}");
    }

    /// The hooks a later anb installs name their agent, and each agent's
    /// harness passes its own event on standard input.
    mod with_an_agent {
        use super::*;
        use serde_json::json;
        use std::io::Write;
        use std::process::Stdio;

        fn hooked(project: &Project, agent: Option<&str>, event: &Value) -> Output {
            let mut command = project.command();
            command.arg("hook");
            if let Some(agent) = agent {
                command.args(["--agent", agent]);
            }
            let mut child = command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let written = child
                .stdin
                .take()
                .unwrap()
                .write_all(event.to_string().as_bytes());
            if let Err(error) = written {
                assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
            }
            child.wait_with_output().unwrap()
        }

        fn silent(output: &Output) {
            assert!(output.status.success(), "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
        }

        fn session_start() -> Value {
            json!({
                "session_id": "a7f3",
                "hook_event_name": "SessionStart",
                "source": "startup",
                "cwd": "/work/project",
            })
        }

        #[test]
        fn a_claude_code_session_start_gets_what_the_hook_prints_without_an_agent() {
            let project = Project::migrated();
            let before = project.tree();
            let event = session_start();
            let with_agent = hooked(&project, Some("claude-code"), &event);
            assert!(context(&with_agent).contains("update"));
            assert_eq!(with_agent.stdout, hooked(&project, None, &event).stdout);
            assert_eq!(project.tree(), before);
        }

        #[test]
        fn a_codex_session_start_gets_what_the_hook_prints_without_an_agent() {
            let project = Project::migrated();
            let event = session_start();
            let with_agent = hooked(&project, Some("codex"), &event);
            assert!(context(&with_agent).contains("update"));
            assert_eq!(with_agent.stdout, hooked(&project, None, &event).stdout);
        }

        #[test]
        fn claude_code_gets_nothing_before_it_reads_a_file() {
            let project = Project::migrated();
            let event = json!({
                "session_id": "a7f3",
                "hook_event_name": "PreToolUse",
                "tool_name": "Read",
                "tool_input": {"file_path": "/work/project/src/search.rs"},
            });
            silent(&hooked(&project, Some("claude-code"), &event));
        }

        #[test]
        fn claude_code_gets_nothing_before_it_writes_a_large_file() {
            let project = Project::migrated();
            let event = json!({
                "session_id": "a7f3",
                "hook_event_name": "PreToolUse",
                "tool_name": "Write",
                "tool_input": {
                    "file_path": "/work/project/fixtures/catalog.json",
                    "content": "{\"sku\": \"A-1\"}\n".repeat(20_000),
                },
            });
            silent(&hooked(&project, Some("claude-code"), &event));
        }

        #[test]
        fn codex_gets_nothing_before_it_applies_a_patch() {
            let project = Project::migrated();
            let event = json!({
                "session_id": "a7f3",
                "hook_event_name": "PreToolUse",
                "tool_name": "apply_patch",
                "tool_input": {"command": "*** Begin Patch\n*** Update File: src/search.rs\n*** End Patch"},
            });
            silent(&hooked(&project, Some("codex"), &event));
        }

        #[test]
        fn codex_gets_nothing_when_a_prompt_is_submitted() {
            let project = Project::migrated();
            let event = json!({
                "session_id": "a7f3",
                "hook_event_name": "UserPromptSubmit",
                "prompt": "Why is search slow?",
            });
            silent(&hooked(&project, Some("codex"), &event));
        }

        #[test]
        fn a_pi_session_start_gets_the_session_start_context_as_its_text() {
            let project = Project::migrated();
            let event = json!({"event": "session_start", "source": "startup", "session": "a7f3", "cwd": "/work/project"});
            let replied = hooked(&project, Some("pi"), &event);
            assert!(replied.status.success(), "{replied:?}");
            assert!(replied.stderr.is_empty(), "{replied:?}");
            let reply: Value = serde_json::from_slice(&replied.stdout).unwrap();
            let expected = context(&hooked(&project, None, &session_start()));
            assert_eq!(reply, json!({"text": expected}));
        }

        #[test]
        fn pi_gets_an_empty_reply_at_any_other_event() {
            let project = Project::migrated();
            for event in [
                json!({"event": "prompt", "prompt": "Why is search slow?", "session": "a7f3"}),
                json!({"event": "tool", "tool": "read", "input": {"path": "src/search.rs"}, "session": "a7f3"}),
            ] {
                let replied = hooked(&project, Some("pi"), &event);
                assert!(replied.status.success(), "{replied:?}");
                assert!(replied.stderr.is_empty(), "{replied:?}");
                let reply: Value = serde_json::from_slice(&replied.stdout).unwrap();
                assert_eq!(reply, json!({}), "on {event}");
            }
        }

        #[test]
        fn an_agent_this_version_does_not_know_gets_nothing() {
            let project = Project::migrated();
            silent(&hooked(&project, Some("opencode"), &session_start()));
        }

        #[test]
        fn input_that_is_no_event_ends_the_hook_successfully() {
            let project = Project::migrated();
            for agent in ["claude-code", "codex", "pi"] {
                let mut command = project.command();
                command.args(["hook", "--agent", agent]);
                let mut child = command
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap();
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(b"{\"session")
                    .unwrap();
                let output = child.wait_with_output().unwrap();
                assert!(output.status.success(), "{agent}: {output:?}");
                assert!(output.stderr.is_empty(), "{agent}: {output:?}");
                if agent == "pi" {
                    let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
                    assert_eq!(reply, json!({}));
                } else {
                    assert!(output.stdout.is_empty(), "{agent}: {output:?}");
                }
            }
        }
    }
}
