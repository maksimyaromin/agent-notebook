---
id: question.does-0-10-need-a-patch-release-that-refuses-a-format-2-notebook
type: question
state: closed
title: Does 0.10 need a patch release that refuses a format 2 notebook?
by: Maksim Yaromin
via: claude-code
from: task.implement-format-2
task: task.implement-format-2
reason: "The owner ruled on 2026-12-04 that nothing relies on a patch to 0.10: a team moves to the new version in one step. A patch that makes 0.10 refuse a format 2 notebook exists on the local branch fix/0.10-refuses-format-2 and is optional. Protection for the future is a product mechanism: a minimum version in the notebook's settings, below which the tool reads and does not write, with an offer to update."
created: 2026-12-04
updated: 2026-12-04
closed: 2026-12-04
---

After anb migrate, the old config file holds format: 2, and the 0.10 binary still writes into the notebook: its create added a format 1 task and reported only a bad value. A teammate with 0.10 installed can therefore add format 1 files to a migrated notebook; the new anb check reports such a file. A 0.10 patch release that refuses to write when config says format 2 closes this before teams migrate. The release is the owner's decision.
