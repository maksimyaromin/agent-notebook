---
title: Should check name a from cycle?
author: Maksim Yaromin
created: 2026-08-29
task: task.epic-pattern-scoped-queries-status-hub-g
tags: core, question
links:
  - decision.check-names-an-origin-cycle
---

blocked-by cycles are refused at write and named by check when hand-edited in. Origin has neither guard: two records naming each other as from, or a record whose from names itself, pass check silently. Nothing derived breaks today — the scope walk only ever adds ids it has not seen, so it terminates — but Origin is the edge Debt keys its clocks on and the edge an epic's scope follows, and a cycle in it is as hand-edited a corruption as the other. Found during the epic-pattern review.
