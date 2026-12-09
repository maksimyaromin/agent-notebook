//! A program run in a pseudo-terminal, its screens read through a
//! terminal emulator with colour removed. Each test target that declares
//! this module uses a part of it.
#![allow(dead_code)]

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const ROWS: u16 = 60;

/// How long a wait lasts before the test fails. It bounds a hang, so a
/// passing test never reaches it. It is long because macOS checks a newly
/// written executable file before its first run, and on a busy machine that
/// check has taken over ten seconds.
const DEADLINE: Duration = Duration::from_secs(60);

/// A program running in a pseudo-terminal.
pub struct Terminal {
    columns: u16,
    output: Arc<Mutex<Vec<u8>>>,
    /// Set once the reader has reached the end of the terminal's output.
    read_to_end: Arc<AtomicBool>,
    input: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    _home: TempDir,
}

impl Terminal {
    /// `argv` running in `directory`, in a terminal `columns` wide, with a
    /// home directory of its own, no colour forced and no notebook named;
    /// then each variable of `environment` set to its value, or removed
    /// where it has none.
    pub fn start(
        directory: &Path,
        columns: u16,
        argv: &[&str],
        environment: &[(&str, Option<&str>)],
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
        command.cwd(directory);
        command.env("HOME", home.path());
        command.env("TERM", "xterm-256color");
        // Outside macOS the prompt library draws its marks in Unicode only
        // where LANG ends in UTF-8, and in ASCII otherwise, so the expected
        // screens hold only under a UTF-8 LANG.
        command.env("LANG", "C.UTF-8");
        command.env("GIT_CONFIG_NOSYSTEM", "1");
        command.env_remove("ANB_NOTEBOOK");
        command.env_remove("CLICOLOR_FORCE");
        command.env_remove("NO_COLOR");
        for (name, value) in environment {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            }
        }
        let child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let output = Arc::new(Mutex::new(Vec::new()));
        let mut reader = pair.master.try_clone_reader().unwrap();
        let sink = Arc::clone(&output);
        let read_to_end = Arc::new(AtomicBool::new(false));
        let end = Arc::clone(&read_to_end);
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(read) = reader.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                sink.lock().unwrap().extend_from_slice(&buffer[..read]);
            }
            end.store(true, Ordering::SeqCst);
        });
        Terminal {
            columns,
            output,
            read_to_end,
            input: pair.master.take_writer().unwrap(),
            child,
            master: pair.master,
            _home: home,
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.output.lock().unwrap().clone()
    }

    /// The screen, each row without its trailing spaces, and without
    /// the empty rows below the last.
    pub fn screen(&self) -> String {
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

    /// Waits until `ready` holds for the screen and answers with it.
    pub fn wait_for(&self, ready: impl Fn(&str) -> bool) -> String {
        poll(|| {
            let screen = self.screen();
            ready(&screen).then_some(screen)
        })
        .unwrap_or_else(|| panic!("no screen met the condition; the last:\n{}", self.screen()))
    }

    /// Whether the terminal broke a line the program wrote because it
    /// ran past the last column.
    pub fn wrapped(&self) -> bool {
        let mut parser = vt100::Parser::new(
            NonZeroU16::new(ROWS).unwrap(),
            NonZeroU16::new(self.columns).unwrap(),
            0,
        );
        parser.process(&self.bytes());
        (0..ROWS).any(|row| parser.screen().row_wrapped(row))
    }

    /// Writes `keys` once the program reads keys, that is once it has
    /// turned off the terminal's line mode. Keys written in line mode are
    /// echoed onto the screen and Ctrl-C there is a signal. The console
    /// crate, which cliclack reads keys with, turns line mode off for each
    /// key it reads and back on after it, so a key sent right after a
    /// question appears can land in line mode.
    pub fn press(&mut self, keys: &str) {
        assert!(
            poll(|| self.reads_keys().then_some(())).is_some(),
            "the program never read a key; the screen:\n{}",
            self.screen()
        );
        self.input.write_all(keys.as_bytes()).unwrap();
        self.input.flush().unwrap();
    }

    fn reads_keys(&self) -> bool {
        self.master
            .get_termios()
            .is_some_and(|termios| termios.local_flags.bits() & libc::ICANON == 0)
    }

    /// Waits for the process to end and for every byte it wrote to be
    /// read, so that the screen is its last, and answers with its exit
    /// code. The child exits before the reader has drained the terminal,
    /// so the exit alone does not mean the screen is complete.
    pub fn exit_code(&mut self) -> u32 {
        let Some(status) = poll(|| self.child.try_wait().unwrap()) else {
            panic!("the program never exited; the screen:\n{}", self.screen());
        };
        assert!(
            poll(|| self.read_to_end.load(Ordering::SeqCst).then_some(())).is_some(),
            "the terminal's output never ended; the screen:\n{}",
            self.screen()
        );
        status.exit_code()
    }
}

/// Calls `probe` until it answers, or answers `None` once the deadline
/// passes.
fn poll<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + DEADLINE;
    loop {
        if let Some(answer) = probe() {
            return Some(answer);
        }
        if Instant::now() > deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

pub const ENTER: &str = "\r";
pub const ESC: &str = "\x1b";
pub const CTRL_C: &str = "\x03";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_pressed_before_the_program_reads_keys_reaches_it_unechoed() {
        let directory = TempDir::new().unwrap();
        let mut terminal = Terminal::start(
            directory.path(),
            40,
            &[
                "sh",
                "-c",
                "printf ready; sleep 1; stty raw -echo; key=$(dd bs=1 count=1 2>/dev/null); \
                 stty sane; printf '\\nkey %s\\n' \"$key\"",
            ],
            &[],
        );
        terminal.wait_for(|screen| screen == "ready");
        terminal.press("x");
        assert_eq!(terminal.exit_code(), 0);
        assert_eq!(terminal.screen(), "ready\nkey x");
    }
}
