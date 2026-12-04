---
id: task.implement-format-2
type: task
state: active
title: Implement format 2 of the notebook
by: Maksim Yaromin
via: claude-code
taken-by: Maksim Yaromin
created: 2026-12-04
updated: 2026-12-04
---

Replace the format 1 record model with format 2: four types (task, rule, decision, note), bindings of records to code with a checksum of the bound lines, a check of every binding, the context a session receives, and delivery into harnesses. The work runs on the branch feat/format-2 in steps, each one conventional commit that leaves the gate green. The 0.10 command line keeps working until the cut-over step. Progress is logged here, one comment per step.
- 2026-12-04 Maksim Yaromin: Step 1 merged: the format 1 modules of both crates moved under format1 with no change of behaviour; the gate passes and the renderings are byte for byte the same. fs_storage still reads three format 1 items until the old code is removed.
- 2026-12-04 Maksim Yaromin: Steps 2, 3 and 5 merged: the record module reads and prints a format 2 record byte for byte; the binding module computes the checksum of bound lines and finds them again, with conformance vectors under crates/anb-core/tests/vectors; the settings are layered from the defaults, extended files, config.toml and local/config.toml. Finding: the checksum's promises about indentation hold only when neighbouring indentations are prefix-related; mixed tabs and spaces break them. The measurement of checksum strictness counts such ranges before the format is decided.
- 2026-12-04 Maksim Yaromin: Steps 4 and 6 to 11 merged. The checksum measurement found 0 of 750 and 2 of 1,530 modified reports that are whitespace only, so no second form of the checksum is added. The notebook module answers by name, path and reference; the check assesses every binding as unchanged, moved, modified or deleted and repairs what it can; anb check prints in six encodings; add, bind, show, list, start, log, close, archive, restore and move work on a format 2 notebook, chosen by format = 2 in config.toml or ANB_FORMAT=2. A personal record is archived under local/archive and never into the shared archive.
- 2026-12-04 Maksim Yaromin: Steps 12 to 19 and 21 merged: migrate (rehearsed on a private notebook of 433 records, every expected number matched), the session context and anb context, the hooks for Claude Code, Codex and Pi with the AGENTS.md block, anb setup, the reference skill, and the measurements of latency and of the rule limit. Rulings of the owner on 2026-12-04: limits.rules defaults to 10,000 characters; a git call is abandoned after 1 second and anb hook after 2 seconds; real Claude Code and Codex may be run for the harness facts, Pi is left out; committed text carries no real person and no real product's knowledge. A failing check with 420 broken bindings went from 15.2 s to 0.37 s by asking git once per run. The skill's description was narrowed after a real session loaded it for an unrelated task. An architect designed the required version (min-version in config.toml, an older anb reads and does not write, anb update with a person's consent); it is being built as two added steps.
