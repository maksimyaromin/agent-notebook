//! What the tests of this program share.

use std::path::PathBuf;

/// The anb the workspace builds beside these tests: `cargo test --workspace`
/// builds the binary for the tests of its own crate before any test runs.
pub fn anb() -> PathBuf {
    let deps = std::env::current_exe().unwrap();
    let binary = deps.parent().unwrap().parent().unwrap().join("anb");
    assert!(
        binary.exists(),
        "{} is missing: run cargo build -p anb",
        binary.display()
    );
    binary
}

pub fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixture")
}
