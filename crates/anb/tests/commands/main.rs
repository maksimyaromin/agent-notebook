//! The commands that write and read records, run as a person or an agent
//! runs them: the binary in a git repository that holds a format 2
//! notebook.

mod add;
mod archive;
mod bind;
mod close;
mod context;
mod current_task;
mod git_fails;
mod global;
mod help;
mod hook;
mod list;
mod lock;
mod log;
mod migrate;
mod r#move;
mod newer_format;
mod notebook;
mod older_format;
mod required_version;
mod show;
mod skill;
mod start;
#[cfg(unix)]
#[path = "../terminal/mod.rs"]
mod terminal;
#[cfg(unix)]
mod update;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// `crates/anb/src/git.rs` at the commit the checksum's conformance
/// vectors were taken from.
const GIT_RS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../anb-core/tests/vectors/git.rs.txt"
));

/// The same file with the deadline raised from two seconds to five.
fn git_rs_five_seconds() -> String {
    GIT_RS.replace("Duration::from_secs(2)", "Duration::from_secs(5)")
}

/// A git repository in a temporary directory whose user is Alice Baker,
/// with the notebook's settings saying format 2.
struct Repository {
    dir: TempDir,
}

impl Repository {
    fn new() -> Self {
        let repository = Repository {
            dir: TempDir::new().unwrap(),
        };
        repository.git(&["init", "--quiet", "--initial-branch=main"]);
        repository.git(&["config", "user.name", "Alice Baker"]);
        repository.write(".agent-notebook/config.toml", "format = 2\n");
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

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path)).unwrap()
    }

    fn exists(&self, path: &str) -> bool {
        self.root().join(path).exists()
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(self.root())
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", self.root())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    /// Commits every change as `author` on `date`.
    fn commit(&self, author: &str, date: &str, subject: &str) {
        self.git(&["add", "--all"]);
        let stamp = format!("{date}T12:00:00+00:00");
        let committed = Command::new("git")
            .current_dir(self.root())
            .args(["commit", "--quiet", "--no-gpg-sign", "--message", subject])
            .env("GIT_AUTHOR_NAME", author)
            .env("GIT_AUTHOR_EMAIL", "author@example.com")
            .env("GIT_AUTHOR_DATE", &stamp)
            .env("GIT_COMMITTER_NAME", author)
            .env("GIT_COMMITTER_EMAIL", "author@example.com")
            .env("GIT_COMMITTER_DATE", &stamp)
            .output()
            .unwrap();
        assert!(committed.status.success(), "{committed:?}");
    }

    /// A record file with the three required fields, `fields` after them and
    /// `body` after the frontmatter.
    fn record(&self, path: &str, title: &str, created: &str, fields: &str, body: &str) {
        self.write(
            path,
            &format!(
                "---\ntitle: {title}\nauthor: Alice Baker\ncreated: {created}\n{fields}---\n{body}"
            ),
        );
    }

    fn command(&self, args: &[&str]) -> Command {
        self.command_of(Path::new(env!("CARGO_BIN_EXE_anb")), args)
    }

    /// The binary at `binary` run with `args` in this repository.
    fn command_of(&self, binary: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(binary);
        command
            .current_dir(self.root())
            .args(args)
            .env("HOME", self.root())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("ANB_NOTEBOOK")
            .env_remove("ANB_AUTHOR")
            .env_remove("ANB_AGENT")
            .env_remove("ANB_SESSION")
            .env_remove("CODEX_THREAD_ID")
            .env_remove("NO_COLOR");
        command
    }

    fn anb(&self, args: &[&str]) -> Output {
        self.command(args).output().expect("the binary runs")
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// The headline of the refusal a command printed, `error[code]: fact`.
fn refusal(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    stderr(output).lines().next().unwrap_or_default().to_owned()
}
