---
title: Printed texts and AGENTS.md still say harness and the Core
author: Maksim Yaromin
created: 2026-12-09
---
`anb hook --help` prints "Read a hook event of an agent's harness on standard input and print what it brings to the session", and for `--agent` "The agent whose harness runs the hook". The refusal `not-managed` for a file of hooks says "the hooks in .claude/settings.json are not in the shape the harness documents". These texts are rendered into `docs/documentation/commands.md`, `docs/documentation/messages.md` and the skill's `references/`. `AGENTS.md` says "the harness adapters and hooks" in its layout table and "the model the Core enforces" in its reading order. The documentation speaks of the agent, its hooks and "the adapter for each agent", calls `crates/anb-core` the core library, and uses "harness" in prose nowhere else.

The texts are `HOOK_ABOUT`, `HOOK_AGENT_HELP` and the `NotManaged` text for hooks in `crates/anb/src/catalog.rs`, and the two places in `AGENTS.md`. The word also stays in names that pages cite as paths: `scripts/harness-facts.sh`, `crates/anb/tests/fixtures/harness/` and the module `crates/anb/src/harness`.

The fix: the catalog texts and `AGENTS.md` use the documentation's words, and the renderings are regenerated. Whether the script, the fixtures and the module are renamed too is the maintainer's choice. The work is scheduled after the release that ships format 2. Done when no text `anb` prints and no prose of a committed page says harness or the Core, and `./scripts/check.sh` passes.
