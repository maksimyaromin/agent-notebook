---
title: How does prose mention a record id without creating a mention edge?
author: Maksim Yaromin
agent: claude-code
created: 2026-08-29
task: task.milestone-self-host-switch
tags: question
links:
  - decision.backticked-id-is-a-quotation
---

Journal bodies imported during the self-host migration name example and corpus-case ids as text; the mention scan reads each id-shaped token as a live reference, so Status now carries four dangling-mention debt rows pointing at records that never existed (the carriers are task.spike-storage-format and task.core-dependency-graph). Needed: either an escape that lets prose quote an id without the edge, or a ruling that mentions inside closed records are exempt from debt. No repair path exists today short of the future edit surface.
