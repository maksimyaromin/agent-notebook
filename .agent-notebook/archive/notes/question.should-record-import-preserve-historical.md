---
title: Should record import preserve historical dates?
author: Maksim Yaromin
agent: claude-code
created: 2026-08-29
task: task.milestone-self-host-switch
tags: question
links:
  - decision.envelope-dates-mean-notebook-time
---

The self-host migration replayed ten already-finished tasks through open→active→closed, so their created/closed envelope dates read 2026-08-29 while the true dates live only inside the migrated body text. Any team switching to anb from another tracker hits the same wall. Candidate answers: backdating flags on add/close, a dedicated import surface, or a ruling that envelope dates mean notebook time, not project history.
