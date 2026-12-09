---
title: Pin the anb version a repository runs
author: Maksim Yaromin
created: 2026-12-09
---
The maintainer asked whether different versions of anb could be used side by side, with the version pinned somewhere, the way nvm pins Node.

Today the hooks run whatever `anb` is on the path. `min-version` in `config.toml` sets a lowest version, below which anb refuses to write. It does not pin a version, so a newer anb on the path just runs. 0.10.0 fails the hook entries that format 2 writes, with exit 1 and one line of error. It rejects `--agent` before it reads any configuration, so `min-version` cannot help there. The CI job that `anb setup --ci` writes already pins its version with `npx --yes @supolka/agent-notebook@<version>`.

The constraint: only the binary on the path can read a pin. A pin can therefore work only from the version that introduces it, and it helps a team once everyone runs at least that version. Keeping several versions also needs a download with an integrity check, such as npm's sha512 of each tarball, and a cache layout.

Precedents to weigh:
- `rust-toolchain.toml`: rustup's proxies run the toolchain that the file names.
- The `packageManager` field of `package.json`: corepack runs the package manager version it names.
- Volta: `volta pin` records the Node and tool versions in the `volta` field of `package.json`, and Volta's shims run those versions.
- mise's tool file: mise installs npm packages per project through its npm backend and puts the pinned version first on the path.

Two shapes to compare:
- anb runs the pinned version itself from a store with one directory per version.
- The documentation shows a measured setup with an existing version manager.

Each shape needs a measurement before it is chosen. For the first: the cost of one more process start in the hook. It is held against the hook's first touch of a file, which `docs/sources/measurements.md` gives as 205.3 ms at the median and 332.7 ms at the 95th percentile. For the second: whether a version manager's shims reach the hooks of Claude Code and Codex.

Found with Claude Code 2.1.340: an `env.PATH` in `.claude/settings.local.json` reaches the session-start hook, the file hook and the shell when its value is a literal full list of directories. A `$PATH` inside the value is not expanded.

Done when one shape is chosen on these measurements, and either it is built or the documentation shows it.
