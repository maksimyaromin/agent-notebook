//! `anb update`, run by the binary linked where a global install of npm
//! or pnpm puts it. A fake package manager and a fake anb stand on `PATH`:
//! nothing here runs a real package manager.

use super::*;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// A package manager that installs anb globally, as the fakes here play it.
#[derive(Clone, Copy)]
enum Manager {
    Npm,
    Pnpm,
    Npx,
}

impl Manager {
    fn program(self) -> &'static str {
        match self {
            Manager::Npm => "npm",
            Manager::Pnpm => "pnpm",
            Manager::Npx => "npx",
        }
    }

    /// Where its global install puts the binary, from the machine's root.
    fn binary(self) -> &'static str {
        match self {
            Manager::Npm => {
                "prefix/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
            }
            Manager::Pnpm => {
                "pnpm-home/store/v11/links/@supolka/agent-notebook-darwin-arm64/0.10.0/5f0c1d2e/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
            }
            Manager::Npx => {
                "npm-cache/_npx/3f9a1c/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
            }
        }
    }

    /// Where it links the command `anb`, from the machine's root: the
    /// global prefix's `bin` for npm, the `bin` of `PNPM_HOME` for pnpm
    /// 11 and 12. npx links none, so its fake links nothing anb finds.
    fn bin(self) -> &'static str {
        match self {
            Manager::Npm => "prefix/bin",
            Manager::Pnpm => "pnpm-home/bin",
            Manager::Npx => "npx-bin",
        }
    }
}

/// A machine of its own: the binary linked where a package manager's global
/// install puts it, a fake of that package manager in `tools`, and the file
/// where the fake writes its working directory and its arguments.
struct Machine {
    _dir: TempDir,
    /// The temporary directory with its links resolved, as the binary
    /// finds its own path.
    root: PathBuf,
    manager: Manager,
}

impl Machine {
    /// A machine whose npm exits with `code`.
    fn npm(code: i32) -> Machine {
        Machine::new(Manager::Npm, code)
    }

    /// A machine whose package manager exits with `code` and, when it
    /// succeeds, prints a line of its own and links an anb that prints the
    /// version it installed.
    fn new(manager: Manager, code: i32) -> Machine {
        // A hard link needs the binary's file system: the target directory's.
        let dir = TempDir::new_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let machine = Machine {
            root: dir.path().canonicalize().unwrap(),
            _dir: dir,
            manager,
        };
        let binary = machine.binary();
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        // A hard link, not a copy: macOS checks a newly written executable
        // file before its first run, which takes seconds and longer on a busy
        // machine; the built binary has passed that check already.
        fs::hard_link(env!("CARGO_BIN_EXE_anb"), &binary).unwrap();
        let bin = machine.bin();
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(machine.tools()).unwrap();
        executable(
            &machine.tools().join(manager.program()),
            &format!(
                "#!/bin/sh\n{{ pwd -P; printf '%s\\n' \"$@\"; }} > '{log}'\n\
                 [ {code} -eq 0 ] || exit {code}\n\
                 printf '#!/bin/sh\\necho \"anb %s\"\\n' \"${{3##*@}}\" > '{anb}'\n\
                 chmod +x '{anb}'\n\
                 echo 'changed 2 packages in 3s'\n",
                log = machine.log().display(),
                anb = bin.join("anb").display(),
            ),
        );
        machine
    }

    fn root(&self) -> &Path {
        &self.root
    }

    /// The binary, where the global install put it.
    fn binary(&self) -> PathBuf {
        self.root().join(self.manager.binary())
    }

    /// The directory where the package manager links `anb`.
    fn bin(&self) -> PathBuf {
        self.root().join(self.manager.bin())
    }

    /// The directory of the fake package manager.
    fn tools(&self) -> PathBuf {
        self.root().join("tools")
    }

    fn log(&self) -> PathBuf {
        self.root().join("manager.log")
    }

    /// What the package manager was run with: its working directory, then
    /// its arguments; empty when it did not run.
    fn manager_run(&self) -> Vec<String> {
        fs::read_to_string(self.log())
            .map(|log| log.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    /// An anb that prints `version`, in a directory that comes before the
    /// package manager's on `PATH`.
    fn shadow(&self, version: &str) -> PathBuf {
        let directory = self.root().join("usr/local/bin");
        fs::create_dir_all(&directory).unwrap();
        executable(
            &directory.join("anb"),
            &format!("#!/bin/sh\necho \"anb {version}\"\n"),
        );
        directory
    }

    /// `directories`, then the directory where the package manager links
    /// `anb`, the fake package manager's and the system's: the `PATH` of
    /// a run.
    fn path(&self, directories: &[PathBuf]) -> std::ffi::OsString {
        std::env::join_paths(directories.iter().cloned().chain([
            self.bin(),
            self.tools(),
            PathBuf::from("/usr/bin"),
            PathBuf::from("/bin"),
        ]))
        .unwrap()
    }

    /// The binary run with `args` in `repository`, with `path` as `PATH`
    /// and no terminal.
    fn run(&self, repository: &Repository, path: &std::ffi::OsStr, args: &[&str]) -> Output {
        repository
            .command_of(&self.binary(), args)
            .env("PATH", path)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("the binary runs")
    }

    /// The binary run with `args` in `repository`, with `directories`
    /// first on `PATH`.
    fn update(&self, repository: &Repository, directories: &[PathBuf], args: &[&str]) -> Output {
        self.run(repository, &self.path(directories), args)
    }
}

fn executable(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A repository whose notebook requires `min_version`.
fn requiring(min_version: &str) -> Repository {
    let repository = Repository::new();
    repository.write(
        ".agent-notebook/config.toml",
        &format!("format = 2\nmin-version = \"{min_version}\"\n"),
    );
    repository
}

/// A git repository with no notebook.
fn without_notebook() -> Repository {
    let repository = Repository::new();
    fs::remove_dir_all(repository.root().join(".agent-notebook")).unwrap();
    repository
}

/// The lines of `text` without their indentation.
fn trimmed(text: &str) -> Vec<String> {
    text.lines().map(|line| line.trim().to_owned()).collect()
}

mod with_yes {
    use super::*;

    #[test]
    fn runs_npm_from_the_root_and_reports_the_anb_on_path() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("999.0.0"), &[], &["update", "--yes"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            machine.manager_run(),
            [
                "/",
                "install",
                "--global",
                "@supolka/agent-notebook@999.0.0"
            ]
        );
        assert_eq!(
            trimmed(&stdout(&output)),
            [
                "changed 2 packages in 3s".to_owned(),
                "Installed anb 999.0.0".to_owned(),
                format!("path: {}", machine.bin().join("anb").display()),
            ]
        );
    }

    #[test]
    fn runs_pnpm_for_a_global_pnpm_install() {
        let machine = Machine::new(Manager::Pnpm, 0);
        let output = machine.update(&requiring("999.0.0"), &[], &["update", "--yes"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            machine.manager_run(),
            ["/", "add", "--global", "@supolka/agent-notebook@999.0.0"]
        );
    }

    #[test]
    fn names_where_the_package_manager_linked_anb_when_path_finds_none() {
        let machine = Machine::npm(0);
        let path = std::env::join_paths([
            machine.tools(),
            PathBuf::from("/usr/bin"),
            PathBuf::from("/bin"),
        ])
        .unwrap();
        let output = machine.run(&requiring("999.0.0"), &path, &["update", "--yes"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            trimmed(&stdout(&output))[1..],
            [
                "Installed anb 999.0.0".to_owned(),
                format!("path: {}", machine.bin().join("anb").display()),
            ]
        );
    }

    #[test]
    fn names_where_pnpm_linked_anb_when_path_finds_none() {
        let machine = Machine::new(Manager::Pnpm, 0);
        let path = std::env::join_paths([
            machine.tools(),
            PathBuf::from("/usr/bin"),
            PathBuf::from("/bin"),
        ])
        .unwrap();
        let output = machine.run(&requiring("999.0.0"), &path, &["update", "--yes"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            trimmed(&stdout(&output))[1..],
            [
                "Installed anb 999.0.0".to_owned(),
                format!(
                    "path: {}",
                    machine.root().join("pnpm-home/bin/anb").display()
                ),
            ]
        );
    }

    #[test]
    fn refuses_a_cached_install_and_runs_nothing() {
        let machine = Machine::new(Manager::Npx, 0);
        let output = machine.update(&requiring("999.0.0"), &[], &["update", "--yes"]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert_eq!(
            trimmed(&stderr(&output)),
            [
                "error[unsupported-update]: anb update does not update cached installs".to_owned(),
                "|".to_owned(),
                format!("= note: this anb is {}", machine.binary().display()),
                "= help: run `npx --yes @supolka/agent-notebook@999.0.0`".to_owned(),
            ]
        );
        assert!(machine.manager_run().is_empty());
    }

    #[test]
    fn with_json_prints_the_reply_alone_on_standard_output() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("999.0.0"), &[], &["update", "--yes", "--json"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let reply: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
        assert_eq!(reply["code"], "installed");
        assert_eq!(reply["version"], "999.0.0");
        assert!(stderr(&output).contains("changed 2 packages in 3s"));
    }

    #[test]
    fn reports_update_failed_when_npm_fails() {
        let machine = Machine::npm(1);
        let output = machine.update(&requiring("999.0.0"), &[], &["update", "--yes"]);
        assert_eq!(
            trimmed(&stderr(&output)),
            [
                "Running npm install --global @supolka/agent-notebook@999.0.0".to_owned(),
                "error[update-failed]: `npm install --global @supolka/agent-notebook@999.0.0` exited with code 1".to_owned(),
            ]
        );
        assert_eq!(output.status.code(), Some(2));
    }

    #[test]
    fn reports_shadowed_when_an_older_anb_comes_first_on_path() {
        let machine = Machine::npm(0);
        let older = machine.shadow("0.11.4");
        let output = machine.update(
            &requiring("999.0.0"),
            std::slice::from_ref(&older),
            &["update", "--yes"],
        );
        assert_eq!(output.status.code(), Some(2));
        let first = older.join("anb");
        assert_eq!(
            trimmed(&stderr(&output))[1..],
            [
                format!(
                    "error[shadowed]: `{} --version` does not print anb 999.0.0",
                    first.display()
                ),
                "|".to_owned(),
                format!("= note: {} is the first anb on PATH", first.display()),
            ]
        );
    }

    #[test]
    fn installs_the_version_named_where_no_notebook_is() {
        let machine = Machine::npm(0);
        let output = machine.update(&without_notebook(), &[], &["update", "1.2.3", "--yes"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            machine.manager_run()[1..],
            ["install", "--global", "@supolka/agent-notebook@1.2.3"]
        );
    }

    #[test]
    fn refuses_an_install_it_cannot_place_and_runs_nothing() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let output = repository
            .command(&["update", "--yes"])
            .env("PATH", machine.path(&[]))
            .output()
            .unwrap();
        assert_eq!(
            trimmed(&stderr(&output)),
            [
                "error[unknown-install]: anb update does not recognize this install".to_owned(),
                "|".to_owned(),
                format!(
                    "= note: this anb is {}",
                    Path::new(env!("CARGO_BIN_EXE_anb"))
                        .canonicalize()
                        .unwrap()
                        .display()
                ),
                "= help: install `@supolka/agent-notebook@999.0.0` with your package manager"
                    .to_owned(),
            ]
        );
        assert!(machine.manager_run().is_empty());
    }
}

mod without_yes_and_without_a_terminal {
    use super::*;

    #[test]
    fn refuses_with_no_consent_and_runs_nothing() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("999.0.0"), &[], &["update"]);
        assert_eq!(
            trimmed(&stderr(&output)),
            [
                "error[no-consent]: anb update requires `--yes` without a terminal or with `--json`",
                "|",
                "= help: run it at a terminal to be asked, or add `--yes` with a person's consent",
            ]
        );
        assert_eq!(output.status.code(), Some(2));
        assert!(machine.manager_run().is_empty());
    }
}

mod its_help {
    use super::*;

    #[test]
    fn says_what_it_installs_and_when_yes_may_be_given() {
        let output = Repository::new().anb(&["update", "--help"]);
        let help = stdout(&output);
        let lines = trimmed(&help);
        assert_eq!(lines[0], "Install the version the notebook requires");
        assert!(
            lines.iter().any(|line| line.starts_with("--yes ")
                && line.ends_with(" Install without asking; use only with a person's consent")),
            "{help}"
        );
    }
}

mod a_write_refused_for_the_required_version {
    use super::*;

    #[test]
    fn names_the_update_where_anb_can_install_the_version() {
        let machine = Machine::npm(0);
        let output = machine.update(
            &requiring("999.0.0"),
            &[],
            &["add", "note", "Retries reuse the invoice key"],
        );
        assert_eq!(
            trimmed(&stderr(&output)),
            [
                format!(
                    "error[version-too-old]: this notebook requires anb 999.0.0 or newer; running anb {}",
                    env!("CARGO_PKG_VERSION")
                ),
                "--> .agent-notebook/config.toml:2".to_owned(),
                "= help: run `anb update 999.0.0`".to_owned(),
            ]
        );
    }
}

mod a_check_by_an_older_anb {
    use super::*;

    #[test]
    fn names_the_update_where_anb_can_install_the_version() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("999.0.0"), &[], &["check"]);
        assert!(
            trimmed(&stdout(&output))
                .contains(&"= help: run `anb update 999.0.0`, then repeat the check".to_owned()),
            "{output:?}"
        );
    }
}

mod a_session_in_a_notebook_this_anb_does_not_meet {
    use super::*;

    #[test]
    fn asks_the_agent_to_get_consent_to_the_update() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("999.0.0"), &[], &["context"]);
        assert!(
            stdout(&output).starts_with(&format!(
                "\
agent-notebook: this notebook requires anb 999.0.0 or newer; running anb {}
  Leave the files under .agent-notebook/ unchanged until anb is 999.0.0 or newer: 999.0.0 is the oldest anb that may write this notebook. Commands that read it still work.
  Ask the user to consent to the update; if they do, run `anb update 999.0.0 --yes`.

",
                env!("CARGO_PKG_VERSION")
            )),
            "{output:?}"
        );
    }
}

mod a_requirement_this_anb_meets {
    use super::*;

    #[test]
    fn installs_nothing_and_names_the_requirement() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("0.0.1"), &[], &["update", "--yes"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            stdout(&output),
            format!(
                "   Unchanged anb {}\n             this notebook requires anb 0.0.1 or newer\n",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert!(machine.manager_run().is_empty());
    }

    #[test]
    fn is_no_requirement_at_all_where_the_notebook_names_none() {
        let machine = Machine::npm(0);
        let output = machine.update(&Repository::new(), &[], &["update"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            stdout(&output),
            format!("   Unchanged anb {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert!(machine.manager_run().is_empty());
    }

    #[test]
    fn is_no_requirement_at_all_where_the_min_version_is_malformed() {
        let machine = Machine::npm(0);
        let output = machine.update(&requiring("0.12"), &[], &["update"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            stdout(&output),
            format!("   Unchanged anb {}\n", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn installs_nothing_and_asks_nothing_for_the_version_running() {
        let machine = Machine::npm(0);
        let output = machine.update(
            &without_notebook(),
            &[],
            &["update", env!("CARGO_PKG_VERSION")],
        );
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            stdout(&output),
            format!("   Unchanged anb {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert!(machine.manager_run().is_empty());
    }
}

/// The binary in a pseudo-terminal, where it can ask.
mod on_a_terminal {
    use super::*;
    use crate::terminal::{ENTER, ESC, Terminal};

    /// Wide enough for the longest path of a temporary directory.
    const COLUMNS: u16 = 200;

    const REFUSED: [&str; 3] = ["add", "note", "Retries reuse the invoice key"];

    fn run(machine: &Machine, repository: &Repository, args: &[&str]) -> Terminal {
        let binary = machine.binary();
        let command: Vec<&str> = std::iter::once(binary.to_str().unwrap())
            .chain(args.iter().copied())
            .collect();
        let path = machine.path(&[]);
        Terminal::start(
            repository.root(),
            COLUMNS,
            &command,
            &[("PATH", path.to_str())],
        )
    }

    /// The question that offers the install, with the versions of this run.
    fn question() -> String {
        format!(
            "\
◆  Update anb from {} to 999.0.0?
│  ● Update now (runs npm install --global @supolka/agent-notebook@999.0.0)
│  ○ Not now
└",
            env!("CARGO_PKG_VERSION")
        )
    }

    #[test]
    fn a_refused_write_is_followed_by_the_question_to_install() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let terminal = run(&machine, &repository, &REFUSED);
        let screen = terminal.wait_for(|screen| screen.ends_with(&question()));
        assert!(screen.starts_with("error[version-too-old]"), "{screen}");
        assert!(screen.ends_with(&question()), "{screen}");
    }

    #[test]
    fn install_now_installs_and_ends_with_the_refused_command() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(&machine, &repository, &REFUSED);
        terminal.wait_for(|screen| screen.ends_with(&question()));
        terminal.press(ENTER);
        assert_eq!(terminal.exit_code(), 2);
        let screen = terminal.screen();
        let lines: Vec<&str> = screen.lines().map(str::trim).collect();
        let running = lines
            .iter()
            .position(|line| line.starts_with("Running"))
            .unwrap();
        assert_eq!(
            lines[running..running + 4],
            [
                "Running npm install --global @supolka/agent-notebook@999.0.0",
                "changed 2 packages in 3s",
                "Installed anb 999.0.0",
                &format!("path: {}", machine.bin().join("anb").display()),
            ]
        );
        let next = lines[running + 4].strip_prefix("Next ").unwrap();
        assert_eq!(
            shlex::split(next).unwrap(),
            ["anb", "add", "note", "Retries reuse the invoice key"]
        );
    }

    #[test]
    fn esc_installs_nothing_and_leaves_the_refusal() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(&machine, &repository, &REFUSED);
        terminal.wait_for(|screen| screen.ends_with(&question()));
        terminal.press(ESC);
        assert_eq!(terminal.exit_code(), 2);
        assert!(machine.manager_run().is_empty());
        assert!(terminal.screen().starts_with("error[version-too-old]"));
    }

    #[test]
    fn not_now_installs_nothing() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(&machine, &repository, &REFUSED);
        terminal.wait_for(|screen| screen.ends_with(&question()));
        terminal.press("\x1b[B");
        terminal.wait_for(|screen| screen.contains("● Not now"));
        terminal.press(ENTER);
        assert_eq!(terminal.exit_code(), 2);
        assert!(machine.manager_run().is_empty());
    }

    #[test]
    fn update_asks_before_it_installs() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(&machine, &repository, &["update"]);
        let screen = terminal.wait_for(|screen| screen.ends_with(&question()));
        assert_eq!(screen, question());
        assert!(machine.manager_run().is_empty());
        terminal.press(ENTER);
        assert_eq!(terminal.exit_code(), 0);
        assert_eq!(machine.manager_run()[0], "/");
    }

    #[test]
    fn esc_at_the_question_of_update_installs_nothing_and_exits_with_2() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(&machine, &repository, &["update"]);
        terminal.wait_for(|screen| screen.ends_with(&question()));
        terminal.press(ESC);
        assert_eq!(terminal.exit_code(), 2);
        assert!(machine.manager_run().is_empty());
    }

    #[test]
    fn update_with_json_asks_nothing_and_refuses_with_no_consent() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(&machine, &repository, &["update", "--json"]);
        assert_eq!(terminal.exit_code(), 2);
        let reply: serde_json::Value = serde_json::from_str(&terminal.screen()).unwrap();
        assert_eq!(reply["code"], "no-consent");
        assert!(machine.manager_run().is_empty());
    }

    #[test]
    fn update_refuses_an_install_it_cannot_place_before_it_asks() {
        let repository = requiring("999.0.0");
        let mut terminal = Terminal::start(
            repository.root(),
            COLUMNS,
            &[env!("CARGO_BIN_EXE_anb"), "update"],
            &[],
        );
        assert_eq!(terminal.exit_code(), 2);
        let screen = terminal.screen();
        assert!(
            screen
                .starts_with("error[unknown-install]: anb update does not recognize this install"),
            "{screen}"
        );
        assert!(!screen.contains("Update now"), "{screen}");
    }

    /// The warning a command that only reads opens with, with the version
    /// of this run, when the binary is the one cargo built: no package
    /// manager installed it, so `anb update` cannot.
    fn read_by_an_older_anb() -> [String; 3] {
        [
            format!(
                "warning[version-too-old]: this notebook requires anb 999.0.0 or newer; running anb {}",
                env!("CARGO_PKG_VERSION")
            ),
            "|".to_owned(),
            "= help: install `@supolka/agent-notebook@999.0.0` with your package manager"
                .to_owned(),
        ]
    }

    #[test]
    fn show_list_and_context_open_with_the_warning_that_this_anb_only_reads() {
        for args in [&["show", "note.cart-total"][..], &["list"], &["context"]] {
            let repository = requiring("999.0.0");
            repository.record(
                ".agent-notebook/notes/note.cart-total.md",
                "The cart total includes tax",
                "2026-12-01",
                "",
                "",
            );
            let argv: Vec<&str> = std::iter::once(env!("CARGO_BIN_EXE_anb"))
                .chain(args.iter().copied())
                .collect();
            let mut terminal = Terminal::start(repository.root(), COLUMNS, &argv, &[]);
            assert_eq!(terminal.exit_code(), 0, "{args:?}");
            let screen = terminal.screen();
            assert_eq!(trimmed(&screen)[..3], read_by_an_older_anb(), "{args:?}");
        }
    }

    #[test]
    fn a_command_that_only_reads_with_json_prints_no_warning() {
        let repository = requiring("999.0.0");
        let mut terminal = Terminal::start(
            repository.root(),
            COLUMNS,
            &[env!("CARGO_BIN_EXE_anb"), "list", "--json"],
            &[],
        );
        assert_eq!(terminal.exit_code(), 0);
        let screen = terminal.screen();
        assert!(!screen.contains("version-too-old"), "{screen}");
    }

    #[test]
    fn a_refused_write_with_json_asks_nothing() {
        let machine = Machine::npm(0);
        let repository = requiring("999.0.0");
        let mut terminal = run(
            &machine,
            &repository,
            &["add", "note", "Retries reuse the invoice key", "--json"],
        );
        assert_eq!(terminal.exit_code(), 2);
        let reply: serde_json::Value = serde_json::from_str(&terminal.screen()).unwrap();
        assert_eq!(reply["code"], "version-too-old");
    }
}
