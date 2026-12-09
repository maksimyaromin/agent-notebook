---
title: Rendered files are regenerated from the binary, never edited
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: docs
paths:
  - .agents/skills/anb/**
  - .claude/skills/anb/**
  - docs/documentation/commands.md
  - docs/documentation/messages.md
---
The skill in `.agents/skills/anb/` and `.claude/skills/anb/` and the lookup pages `docs/documentation/commands.md` and `docs/documentation/messages.md` are renderings of the binary. Change their source under `crates/anb/src/`, then run `cargo run --quiet -- skill .agents/skills/anb`, `cargo run --quiet -- skill .claude/skills/anb` and `./scripts/docs-reference.sh`.

`./scripts/check.sh` compares each rendering with the binary and fails on any difference, so a hand edit fails the gate or is lost at the next regeneration.
