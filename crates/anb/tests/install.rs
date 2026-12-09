//! How anb tells the method that installed it from the resolved path of its
//! binary and the files beside it: the method, the command that installs
//! another version the same way, and the directory where that command links
//! `anb`. Each binary is a path a package manager laid out, with the files
//! it wrote beside it.

use anb::install::{self, Configured, Disk, Global, Install, Lockfile, RunOnce};
use semver::Version;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The files a package manager wrote, by path, with what each holds.
struct Files(BTreeMap<PathBuf, String>);

impl Disk for Files {
    fn exists(&self, path: &Path) -> bool {
        self.0.contains_key(path)
    }

    fn read(&self, path: &Path) -> Option<String> {
        self.0.get(path).cloned()
    }
}

/// The install of `binary`, with `beside` the files on the disk, each
/// empty.
fn of(binary: &str, beside: &[&str]) -> Install {
    of_files(binary, beside.iter().map(|path| (*path, "")))
}

fn of_files<'a>(binary: &str, files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Install {
    let files = files
        .into_iter()
        .map(|(path, text)| (PathBuf::from(path), text.to_owned()))
        .collect();
    install::of(Path::new(binary), &Files(files))
}

/// The command that installs 0.12.0 by the method of `install`.
fn command(install: &Install) -> Option<Vec<String>> {
    install.command(&Version::new(0, 12, 0))
}

/// The command that runs `line`, split at its spaces.
fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

fn global(method: Global, linked_in: &str) -> Install {
    Install::Global {
        method,
        linked_in: Some(PathBuf::from(linked_in)),
    }
}

mod a_global_install {
    use super::*;

    #[test]
    fn of_npm_is_updated_by_npm_and_linked_in_the_prefix() {
        let install = of(
            "/home/alice/.npm-global/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-linux-x64/bin/anb",
            &["/home/alice/.npm-global/lib/node_modules/@supolka/agent-notebook/package.json"],
        );
        assert_eq!(install, global(Global::Npm, "/home/alice/.npm-global/bin"));
        assert_eq!(
            command(&install),
            Some(words("npm install --global @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_pnpm_11_or_12_is_updated_by_pnpm_and_linked_in_the_bin_of_its_home() {
        let install = of(
            "/Users/alice/Library/pnpm/store/v11/links/@supolka/agent-notebook-darwin-arm64/0.10.0/3f9a1c/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb",
            &["/Users/alice/Library/pnpm/store/v11/index.db"],
        );
        assert_eq!(
            install,
            global(Global::Pnpm, "/Users/alice/Library/pnpm/bin")
        );
        assert_eq!(
            command(&install),
            Some(words("pnpm add --global @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_pnpm_10_is_updated_by_pnpm_and_linked_in_its_home() {
        let install = of(
            "/home/alice/.local/share/pnpm/global/5/.pnpm/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.local/share/pnpm/global/5/package.json",
                "/home/alice/.local/share/pnpm/global/5/pnpm-lock.yaml",
                "/home/alice/.local/share/pnpm/global/5/.pnpm",
            ],
        );
        assert_eq!(
            install,
            global(Global::Pnpm10, "/home/alice/.local/share/pnpm")
        );
        assert_eq!(
            command(&install),
            Some(words("pnpm add --global @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_yarn_1_is_updated_by_yarn_and_linked_where_its_settings_choose() {
        let install = of(
            "/home/alice/.config/yarn/global/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.config/yarn/global/package.json",
                "/home/alice/.config/yarn/global/yarn.lock",
                "/home/alice/.config/yarn/global/node_modules/.yarn-integrity",
            ],
        );
        assert_eq!(
            install,
            Install::Global {
                method: Global::Yarn,
                linked_in: None
            }
        );
        assert_eq!(
            command(&install),
            Some(words("yarn global add @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_bun_is_updated_by_bun_and_linked_in_its_bin() {
        let install = of(
            "/home/alice/.bun/install/global/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.bun/install/global/package.json",
                "/home/alice/.bun/install/global/bun.lock",
            ],
        );
        assert_eq!(install, global(Global::Bun, "/home/alice/.bun/bin"));
        assert_eq!(
            command(&install),
            Some(words("bun add --global @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_volta_is_updated_by_volta_not_npm() {
        let install = of(
            "/home/alice/.volta/tools/image/packages/@supolka/agent-notebook/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.volta/tools/image/packages/@supolka/agent-notebook/lib/node_modules/@supolka/agent-notebook/package.json",
                "/home/alice/.volta/layout.v4",
                "/home/alice/.volta/volta.lock",
            ],
        );
        assert_eq!(install, global(Global::Volta, "/home/alice/.volta/bin"));
        assert_eq!(
            command(&install),
            Some(words("volta install @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_vite_plus_is_updated_by_vp_not_npm() {
        let install = of(
            "/home/alice/.local/share/vite-plus/packages/@supolka/agent-notebook/7c1e/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.local/share/vite-plus/packages/@supolka/agent-notebook/7c1e/lib/node_modules/@supolka/agent-notebook/package.json",
                "/home/alice/.local/share/vite-plus/packages/@supolka/agent-notebook/7c1e.lock",
                "/home/alice/.local/share/vite-plus/packages/@supolka/agent-notebook.json",
                "/home/alice/.local/share/vite-plus/.vp-owned",
            ],
        );
        assert_eq!(
            install,
            global(Global::VitePlus, "/home/alice/.local/share/vite-plus/bin")
        );
        assert_eq!(
            command(&install),
            Some(words("vp install --global @supolka/agent-notebook@0.12.0"))
        );
    }

    #[test]
    fn of_deno_is_updated_by_deno_and_linked_in_its_bin() {
        let install = of(
            "/home/alice/.deno/bin/.anb/node_modules/.deno/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.deno/bin/.anb/deno.json",
                "/home/alice/.deno/bin/.anb/deno.lock",
                "/home/alice/.deno/bin/.anb/package.json",
            ],
        );
        assert_eq!(install, global(Global::Deno, "/home/alice/.deno/bin"));
        assert_eq!(
            command(&install),
            Some(words(
                "deno install --global --allow-all --name anb --force npm:@supolka/agent-notebook@0.12.0"
            ))
        );
    }
}

mod an_install_anb_runs_nothing_for {
    use super::*;

    #[test]
    fn is_the_npx_cache() {
        let install = of(
            "/home/alice/.npm/_npx/3f9a1c/node_modules/@supolka/agent-notebook-linux-x64/bin/anb",
            &[
                "/home/alice/.npm/_npx/3f9a1c/package.json",
                "/home/alice/.npm/_npx/3f9a1c/package-lock.json",
            ],
        );
        assert_eq!(install, Install::RunOnce(RunOnce::Npx));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn is_the_pnpm_dlx_cache() {
        let install = of_files(
            "/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e/node_modules/.pnpm/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            [
                (
                    "/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e/package.json",
                    r#"{"name":"dlx","version":"0.0.0","dependencies":{"@supolka/agent-notebook":"0.10.0"}}"#,
                ),
                ("/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e/pnpm-lock.yaml", ""),
            ],
        );
        assert_eq!(install, Install::RunOnce(RunOnce::PnpmDlx));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn is_the_bunx_cache() {
        let install = of(
            "/home/alice/.bun/install/cache/.bunx-1000/@supolka/agent-notebook@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.bun/install/cache/.bunx-1000/@supolka/agent-notebook@0.10.0/package.json",
                "/home/alice/.bun/install/cache/.bunx-1000/@supolka/agent-notebook@0.10.0/bun.lock",
            ],
        );
        assert_eq!(install, Install::RunOnce(RunOnce::Bunx));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn is_the_yarn_dlx_cache() {
        let install = of(
            "/tmp/xfs-3f9a1c/dlx-7c1e/.yarn/unplugged/@supolka-agent-notebook-linux-arm64-npm-0.10.0-3f9a1c/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/tmp/xfs-3f9a1c/dlx-7c1e/package.json",
                "/tmp/xfs-3f9a1c/dlx-7c1e/yarn.lock",
                "/tmp/xfs-3f9a1c/dlx-7c1e/.pnp.cjs",
                "/tmp/xfs-3f9a1c/dlx-7c1e/.yarnrc.yml",
            ],
        );
        assert_eq!(install, Install::RunOnce(RunOnce::YarnDlx));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn is_a_mise_install() {
        let install = of_files(
            "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/node_modules/.mise/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            [
                (
                    "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/package.json",
                    r#"{"name":"mise-npm-install","dependencies":{"@supolka/agent-notebook":"0.10.0"}}"#,
                ),
                (
                    "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/aube-lock.yaml",
                    "",
                ),
                (
                    "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/aube-workspace.yaml",
                    "",
                ),
                (
                    "/home/alice/.local/share/mise/installs/npm-supolka-agent-notebook/.mise.backend.toml",
                    "",
                ),
                ("/home/alice/.config/mise/config.toml", ""),
            ],
        );
        assert_eq!(install, Install::Configured(Configured::Mise));
        assert_eq!(command(&install), None);
    }
}

mod a_dependency_pinned_by_a_lockfile {
    use super::*;

    fn locked(directory: &str, lockfile: Lockfile) -> Install {
        Install::Locked {
            directory: PathBuf::from(directory),
            lockfile,
        }
    }

    #[test]
    fn of_npm_is_pinned_by_its_package_lock() {
        let install = of(
            "/home/alice/shop/node_modules/@supolka/agent-notebook-linux-x64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/package-lock.json",
                "/home/alice/shop/node_modules/.package-lock.json",
            ],
        );
        assert_eq!(install, locked("/home/alice/shop", Lockfile::Npm));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn of_pnpm_is_pinned_by_its_pnpm_lock() {
        let install = of(
            "/home/alice/shop/node_modules/.pnpm/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/pnpm-lock.yaml",
                "/home/alice/shop/node_modules/.modules.yaml",
            ],
        );
        assert_eq!(install, locked("/home/alice/shop", Lockfile::Pnpm));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn of_yarn_1_is_pinned_by_its_yarn_lock() {
        let install = of(
            "/home/alice/shop/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/yarn.lock",
                "/home/alice/shop/node_modules/.yarn-integrity",
            ],
        );
        assert_eq!(install, locked("/home/alice/shop", Lockfile::Yarn));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn of_yarn_4_plug_n_play_is_pinned_by_its_yarn_lock() {
        let install = of(
            "/home/alice/shop/.yarn/unplugged/@supolka-agent-notebook-linux-arm64-npm-0.10.0-3f9a1c/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/yarn.lock",
                "/home/alice/shop/.pnp.cjs",
            ],
        );
        assert_eq!(install, locked("/home/alice/shop", Lockfile::YarnPnp));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn of_bun_is_pinned_by_its_bun_lock() {
        let install = of(
            "/home/alice/shop/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &["/home/alice/shop/package.json", "/home/alice/shop/bun.lock"],
        );
        assert_eq!(install, locked("/home/alice/shop", Lockfile::Bun));
        assert_eq!(command(&install), None);
    }

    #[test]
    fn is_a_bun_global_folder_under_another_name() {
        let install = of(
            "/home/alice/.bun/install/packages/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.bun/install/packages/package.json",
                "/home/alice/.bun/install/packages/bun.lock",
            ],
        );
        assert_eq!(
            install,
            locked("/home/alice/.bun/install/packages", Lockfile::Bun)
        );
    }

    #[test]
    fn is_a_yarn_1_global_folder_under_another_name() {
        let install = of(
            "/home/alice/.config/yarn/packages/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.config/yarn/packages/package.json",
                "/home/alice/.config/yarn/packages/yarn.lock",
                "/home/alice/.config/yarn/packages/node_modules/.yarn-integrity",
            ],
        );
        assert_eq!(
            install,
            locked("/home/alice/.config/yarn/packages", Lockfile::Yarn)
        );
    }

    #[test]
    fn is_a_pnpm_dlx_cache_whose_package_json_has_no_name() {
        let install = of_files(
            "/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e/node_modules/.pnpm/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            [
                (
                    "/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e/package.json",
                    r#"{"version":"0.0.0","dependencies":{"@supolka/agent-notebook":"0.10.0"}}"#,
                ),
                ("/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e/pnpm-lock.yaml", ""),
            ],
        );
        assert_eq!(
            install,
            locked("/home/alice/.cache/pnpm/dlx/3f9a1c/7c1e", Lockfile::Pnpm)
        );
    }
}

mod an_unrecognized_install {
    use super::*;

    #[test]
    fn holds_the_lockfiles_of_two_package_managers() {
        let install = of(
            "/home/alice/shop/node_modules/@supolka/agent-notebook-linux-x64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/package-lock.json",
                "/home/alice/shop/yarn.lock",
            ],
        );
        assert_eq!(install, Install::Unrecognized);
        assert_eq!(command(&install), None);
    }

    #[test]
    fn is_laid_out_by_pnpm_and_pinned_by_npm() {
        let install = of(
            "/home/alice/shop/node_modules/.pnpm/@supolka+agent-notebook-linux-arm64@0.10.0/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/package-lock.json",
            ],
        );
        assert_eq!(install, Install::Unrecognized);
    }

    #[test]
    fn holds_a_yarn_lock_alone() {
        let install = of(
            "/home/alice/shop/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/shop/package.json",
                "/home/alice/shop/yarn.lock",
            ],
        );
        assert_eq!(install, Install::Unrecognized);
    }

    #[test]
    fn is_a_volta_home_under_another_name() {
        let install = of(
            "/home/alice/volta/tools/image/packages/@supolka/agent-notebook/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/volta/tools/image/packages/@supolka/agent-notebook/lib/node_modules/@supolka/agent-notebook/package.json",
                "/home/alice/volta/layout.v4",
                "/home/alice/volta/volta.lock",
            ],
        );
        assert_eq!(install, Install::Unrecognized);
    }

    #[test]
    fn is_a_vite_plus_home_under_another_name() {
        let install = of(
            "/home/alice/.local/share/vp/packages/@supolka/agent-notebook/7c1e/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-linux-arm64/bin/anb",
            &[
                "/home/alice/.local/share/vp/packages/@supolka/agent-notebook/7c1e/lib/node_modules/@supolka/agent-notebook/package.json",
                "/home/alice/.local/share/vp/packages/@supolka/agent-notebook/7c1e.lock",
            ],
        );
        assert_eq!(install, Install::Unrecognized);
    }

    #[test]
    fn is_a_windows_path() {
        let install = of(
            r"C:\Users\alice\.npm-global\lib\node_modules\@supolka\agent-notebook\node_modules\@supolka\agent-notebook-win32-x64\bin\anb",
            &[],
        );
        assert_eq!(install, Install::Unrecognized);
    }

    #[test]
    fn is_a_pnpm_store_of_a_layout_not_measured() {
        let install = of(
            "/Users/alice/Library/pnpm/store/v12/links/@supolka/agent-notebook-darwin-arm64/0.10.0/3f9a1c/node_modules/@supolka/agent-notebook-darwin-arm64/bin/anb",
            &["/Users/alice/Library/pnpm/store/v12/index.db"],
        );
        assert_eq!(install, Install::Unrecognized);
    }

    #[test]
    fn is_a_binary_in_a_system_directory() {
        assert_eq!(of("/usr/local/bin/anb", &[]), Install::Unrecognized);
    }
}
