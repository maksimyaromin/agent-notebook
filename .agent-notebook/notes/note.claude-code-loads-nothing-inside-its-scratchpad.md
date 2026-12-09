---
title: Claude Code loads no project instructions inside its session scratchpad
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: fact, claude-code
links:
  - scripts/harness-facts.sh
---
A Claude Code session whose working directory lies inside Claude Code's own session scratchpad loads no `CLAUDE.md` and no file of `.claude/rules/`, so a harness fact recorded there says nothing about a repository. Recorded with Claude Code 2.1.339 on 2026-12-08: a rule that loaded nothing inside the scratchpad loaded on the Read of its file in a clone under the system's per-user temporary directory. A session that records a fact for the documentation runs in a clone outside any scratchpad.
