---
title: check --fix makes only the repairs that need no judgment
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.reconciliation-reports-a-divergence-and
tags: check
paths:
  - path: crates/anb-core/src/check/repair.rs#L20-L29
    checksum: 020a2fdecd1923b4
---
`--fix` rewrites a binding whose text or file moved to one place, refreshes line numbers that shifted, computes a missing checksum and archives a record a newer one supersedes. Every other finding prints the command that erases it, and a person or an agent runs that command after reading the record.

A repair that needs judgment would invent a fact the tool cannot know: whether a decision still holds after its lines changed, or which of several places its text went to. `check` shows the record and the commits that changed the code, and stops there.
