//! A program run in a pseudo-terminal, its screens read through a
//! terminal emulator with colour removed. Each test target that declares
//! this module uses a part of it.
#![allow(dead_code)]

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const ROWS: u16 = 60;

/// A program running in a pseudo-terminal.
pub struct Terminal {
    columns: u16,
    output: Arc<Mutex<Vec<u8>>>,
    input: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    _master: Box<dyn MasterPty + Send>,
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

    /// Waits until `ready` holds for the screen, for at most ten
    /// seconds, and answers with the screen.
    pub fn wait_for(&self, ready: impl Fn(&str) -> bool) -> String {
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
    pub fn wrapped(&self) -> bool {
        let mut parser = vt100::Parser::new(
            NonZeroU16::new(ROWS).unwrap(),
            NonZeroU16::new(self.columns).unwrap(),
            0,
        );
        parser.process(&self.bytes());
        (0..ROWS).any(|row| parser.screen().row_wrapped(row))
    }

    pub fn press(&mut self, keys: &str) {
        self.input.write_all(keys.as_bytes()).unwrap();
        self.input.flush().unwrap();
    }

    /// Waits for the process to end and answers with its exit code.
    pub fn exit_code(&mut self) -> u32 {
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

pub const ENTER: &str = "\r";
pub const ESC: &str = "\x1b";
pub const CTRL_C: &str = "\x03";
