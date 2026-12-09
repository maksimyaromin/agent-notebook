---
title: The bad-value help names config.toml for a field declared in an extended file
author: Maksim Yaromin
created: 2026-12-09
---
In a repository set up with `anb setup --extends methods/anb.toml`, where `methods/anb.toml` declares `[fields.priority]` with the values p0 to p3 and `config.toml` declares no field, `anb add task "Ship it" --field priority=p9` refuses with `bad-value`, and so does `anb check` on a task file that holds `priority: p9`. Both print the help "use one of these values, or add this one to the values of [fields.priority] in .agent-notebook/config.toml". That file has no `[fields.priority]`; the values are in `methods/anb.toml`.

`bad_value` in `crates/anb/src/catalog.rs` names the file it is given, and `crates/anb-core/src/check.rs` and `crates/anb-core/src/write.rs` give it `Notebook::settings_file`, which is always the team's `config.toml`. While the settings are read, `Layering` in `crates/anb-core/src/config.rs` keeps in `declared_in` the extended file each field came from.

The fix: the help names the file that declares the field. The work is scheduled after the release that ships format 2. Done when tests show the help naming the extended file for a field declared there and `config.toml` for a field declared in it.
