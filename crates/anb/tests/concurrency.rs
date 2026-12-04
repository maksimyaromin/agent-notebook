//! Several anb processes over one notebook, driven as processes: only a
//! real kernel lock can be observed, and only a real fork can lose a write.

use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use tempfile::TempDir;

/// One command against the notebook at `root`, run to its end.
fn anb(root: &Path, line: &[&str]) -> std::process::Output {
    spawn(root, line)
        .wait_with_output()
        .expect("the binary runs")
}

/// `HOME` is pointed at the notebook's own root: a Status reads the user's
/// notebook behind the project's, and the developer's own must not decide
/// what a case proves. The run stands beside the notebook rather than in
/// the crate, so a verb that emits an artifact beside its caller leaves it
/// in the case's own directory.
fn spawn(root: &Path, line: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_anb"))
        .args(["--notebook", root.to_str().unwrap(), "--json"])
        .args(line)
        .current_dir(root.parent().unwrap_or(root))
        .env("HOME", root)
        .env_remove("ANB_NOTEBOOK")
        .env_remove("ANB_SESSION")
        .env_remove("CODEX_THREAD_ID")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs")
}

mod the_notebooks_own_ignore_file {
    use super::*;

    #[test]
    fn keeps_the_rules_a_notebook_already_states() {
        let dir = TempDir::new().unwrap();
        let root = dir.path().join("nb");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".gitignore"), "mine\n").unwrap();

        anb(&root, &["add", "task", "Fresh"]);
        assert_eq!(
            fs::read_to_string(root.join(".gitignore")).unwrap(),
            "mine\n"
        );
    }
}
