---
title: The first adopter's findings shipped in 0.3.0
author: Maksim Yaromin
agent: claude-code
created: 2026-09-06
tags: fact
links:
  - https://github.com/maksimyaromin/agent-notebook/releases/tag/v2026.09.06.2
  - https://github.com/maksimyaromin/agent-notebook/pull/49
  - https://github.com/maksimyaromin/agent-notebook/pull/50
  - https://github.com/maksimyaromin/agent-notebook/pull/51
  - https://github.com/maksimyaromin/agent-notebook/pull/52
  - https://github.com/maksimyaromin/agent-notebook/pull/53
  - https://github.com/maksimyaromin/agent-notebook/pull/54
  - https://github.com/maksimyaromin/agent-notebook/pull/55
---

One day, seven pull requests, each squash-merged on a green CI check, and one release: #49 made the setup snippet a paragraph of its own, #50 gave every Debt row of status --json its fields, #51 named a report after its Task, #52 let a body arrive from a file or a pipe, #53 let a record declare a link after the fact, #54 made setup wire only the agents named, and #55 released v2026.09.06.2 with the packages at 0.3.0, the GitHub release and the six npm packages verified from an empty directory. Each closed one of the issues filed after the tool was set up on an existing project: #43, #48, #44, #47, #45, #42, in that order. The ruling behind #54 is decision.setup-wires-only-the-agents-named. On hold: task.import-surface-adopt-an-existing-tracker, on question.import-dates-vouched-or-stamped, the shape of the import surface (#46). Filed from the work and open: #56, prose beginning with a hyphen is read as a flag; #57, a dangling link is an error for check but closes the record to nothing; #58, hold on a held Task keeps the old reason.
