//! Read-only calls of the `git` command line.

use std::path::Path;
use std::process::Command;

/// The standard output of `git <args>` run in `repo`.
pub fn run(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .output()
        .map_err(|error| format!("git {}: {error}", args.join(" ")))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {}: {}", args.join(" "), message.trim()));
    }
    Ok(output.stdout)
}

pub fn run_text(repo: &Path, args: &[&str]) -> Result<String, String> {
    String::from_utf8(run(repo, args)?).map_err(|error| error.to_string())
}
