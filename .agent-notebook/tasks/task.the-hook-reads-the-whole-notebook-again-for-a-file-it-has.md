---
title: The hook reads the whole notebook again for a file it has already brought
author: Maksim Yaromin
created: 2026-12-09
---
Measured on 2026-12-09 with a release build of format 2, on a clone of this repository with 25 records and 30 bindings and a clean `anb check`, on a machine with a load average of about 4. Each run timed `anb hook --agent claude-code` from process start to exit on Claude Code's `PreToolUse` event for a `Read` of `crates/anb-core/src/check/repair.rs`. The first read in each of 30 new sessions printed 425 bytes and took 59.6 ms at the median. In one session, read 1 printed 425 bytes in 59.8 ms, and reads 2 to 101 printed nothing and took 59.0 ms at the median, between 57.0 and 73.4 ms.

`run_hook` in `crates/anb/src/cli.rs` opens the notebook, its settings and the tree before `first_touch` asks which records the session has received. The session's state under `.agent-notebook/local/state/sessions/` holds the names of the records delivered (`state::delivered` in `crates/anb/src/state.rs`) and not the files touched, so the hook cannot tell that a file was already handled without reading the notebook.

To decide: whether the session's state also keeps the files the session has touched, so that the hook leaves before it opens the notebook, and what makes it read the file again: a cleared or compacted session, or a record bound to the file that was written after the first read. The work is scheduled after the release that ships format 2. Done when the chosen behaviour has a test, and repeated reads are measured again under the conditions above with the numbers recorded on the task.
