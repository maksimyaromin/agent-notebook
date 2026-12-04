---
title: A quiet notebook still shows its standing rules
author: Maksim Yaromin
agent: claude-code
assignee: Maksim Yaromin
created: 2026-09-08
priority: 1
closed: 2026-09-08
links:
  - https://github.com/maksimyaromin/agent-notebook/issues/66
  - note.report-a-quiet-notebook-still-shows-its
---

Closes issue 66. Status and the session hook print the quiet line when a notebook holds rule Decisions and no Task, so a team that agreed how to work before filing its first Task starts every session blind to the law. A standing rule is a signal on its own: the gate before the ladder counts live rule Decisions, the rules to count rung of the ladder stays.
- 2026-09-08 Maksim Yaromin/claude-code: has_signal counts live rule Decisions; a shape Decision or a Note alone stays quiet; tests in Core and CLI, the gate test proved red inverted; status.md and session.md updated; check.sh and docs check green; report at .tmp/docs/report-standing-rules-open-status.md; smoke check running
