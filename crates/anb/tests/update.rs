//! How anb tells the way it was installed from the path of its own binary,
//! and the command that installs another version the same way.

use anb::update::Install;
use semver::Version;
use std::path::Path;

fn command(binary: &str) -> Option<Vec<String>> {
    Install::of(Path::new(binary)).command(&Version::new(0, 12, 0))
}

fn words(command: &[&str]) -> Vec<String> {
    command.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn a_global_npm_install_is_updated_by_npm() {
    assert_eq!(
        command(
            "/Users/alice/.nvm/versions/node/v24.22.1/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
        ),
        Some(words(&[
            "npm",
            "install",
            "--global",
            "@supolka/agent-notebook@0.12.0"
        ]))
    );
}

#[test]
fn a_global_pnpm_install_is_updated_by_pnpm() {
    assert_eq!(
        command(
            "/Users/alice/Library/pnpm/store/v11/links/@supolka/agent-notebook-darwin-arm64/0.10.0/5f0c1d2e/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
        ),
        Some(words(&[
            "pnpm",
            "add",
            "--global",
            "@supolka/agent-notebook@0.12.0"
        ]))
    );
}

#[test]
fn a_project_install_of_pnpm_is_not_placed() {
    assert_eq!(
        command(
            "/Users/alice/shop/node_modules/.pnpm/@supolka+agent-notebook-darwin-arm64@0.10.0/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
        ),
        None
    );
}

#[test]
fn a_project_install_of_npm_is_not_placed() {
    assert_eq!(
        command("/Users/alice/shop/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"),
        None
    );
}

#[test]
fn a_binary_from_the_npx_cache_is_not_placed() {
    assert_eq!(
        command(
            "/Users/alice/.npm/_npx/0a1b2c3d4e5f6a7b/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb"
        ),
        None
    );
}

#[test]
fn a_build_from_source_is_not_placed() {
    assert_eq!(
        command("/Users/bob/src/agent-notebook/target/release/anb"),
        None
    );
}

#[test]
fn a_copied_binary_is_not_placed() {
    assert_eq!(command("/usr/local/bin/anb"), None);
}

#[test]
fn a_store_directory_that_names_no_store_version_is_not_placed() {
    assert_eq!(command("/Users/alice/store/vintage/links/anb"), None);
}
