//! The binary: the entry point of the command line.

use std::process::ExitCode;

fn main() -> ExitCode {
    // Two formats are served while format 2 is built beside format 1:
    // `anb migrate`, a notebook whose config.toml names format 2, or a run
    // with ANB_FORMAT=2, gets the format 2 command line. The choice and the
    // variable leave with format 1.
    let start = std::env::current_dir().unwrap_or_default();
    if std::env::var_os("ANB_FORMAT").is_some_and(|format| format == "2")
        || anb::cli::serves(&start)
    {
        anb::cli::main()
    } else {
        anb::format1::main()
    }
}
