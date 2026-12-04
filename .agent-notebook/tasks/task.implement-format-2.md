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
