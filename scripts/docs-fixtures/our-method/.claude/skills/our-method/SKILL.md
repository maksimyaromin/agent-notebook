---
name: our-method
description: Use when work is planned, started or closed in this repository, or when a task's priority is asked for.
---

# Our method

Work is a task in the notebook, with a priority from p0, drop everything, to p3, when there is time.

- Plan: `anb add task "<title>" --field priority=<p0 to p3>`.
- Pick: `anb list tasks --field priority=p0`, then p1, and `anb start <task>`.
- Decide: a decision about code is bound to it with `--path` and names a date to review it by, `--field review-by=<date>`.
- Close: `anb close --outcome "<how it ended>"`. The records of the task go to the archive with it.
