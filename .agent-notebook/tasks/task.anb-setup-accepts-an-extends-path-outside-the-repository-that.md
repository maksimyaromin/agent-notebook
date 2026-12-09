---
title: anb setup accepts an extends path outside the repository that the settings then ignore
author: Maksim Yaromin
created: 2026-12-09
---
In a new repository made from the webhook fixture, with a settings file beside the repository that declares `[fields.priority]`, `anb setup --yes --agent none --ci none --extends ../outside/anb.toml` exits 0. It writes `extends = ["../outside/anb.toml"]` to `.agent-notebook/config.toml` and reports "1 field declared by it: priority". `anb check` then warns `bad-config`, "extends cannot be "../outside/anb.toml"", with the note "expected a list of paths inside the repository", and `anb add task "Ship it" --field priority=p1` refuses with `undeclared-field`. An absolute path behaves the same way.

`settings_row` in `crates/anb/src/setup.rs` reads the file with `settings::extended` and adds the path to `extends` without the test `inside_repository` that `Layering::extends` in `crates/anb-core/src/config.rs` applies when the settings are read. `docs/documentation/settings.md` says an extended file is a path in the repository, relative to its root.

To decide: setup refuses such a path with the `bad-config` it would cause, or the settings read a file outside the repository and setup keeps accepting it. The work is scheduled after the release that ships format 2. Done when setup and `anb check` agree about a path outside the repository, with a test of setup that passes one.
