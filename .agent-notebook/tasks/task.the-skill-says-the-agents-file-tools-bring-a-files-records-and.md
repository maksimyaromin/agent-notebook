---
title: The skill says the agent's file tools bring a file's records, and NotebookEdit brings none
author: Maksim Yaromin
created: 2026-12-09
---
The reference skill's `SKILL.md`, which `anb setup` installs and the agent reads, says that a hook adds a text "the first time you read or change a file with your file tools, point a search tool at that file, or name it in a shell command". In Claude Code, `NotebookEdit` changes a file and brings nothing: setup writes the `PreToolUse` matcher `Read|Edit|Write|Grep|Bash|PowerShell`, and the test `by_notebook_edit_gives_nothing` in `crates/anb/tests/commands/hook.rs` holds that. `docs/documentation/what-a-session-receives.md` and `docs/daily-work/when-nothing-arrived.md` name the exception, and the skill does not, so an agent that changes a notebook with `NotebookEdit` has read that the file's records would come and has no reason to run `anb context <path>`.

The sentence is in the `SKILL` text in `crates/anb/src/catalog.rs`. The matcher is the `touch` field in `crates/anb/src/harness/claude_code.rs`, and the same file turns the event into a touch for `Read`, `Edit` and `Write` only.

To decide: the skill names the exception as the pages do, or the hook treats `NotebookEdit` and its `notebook_path` as a touch and the pages drop the exception. The work is scheduled after the release that ships format 2. Done when the skill's sentence and the pages describe what the hook does for every tool Claude Code offers to read or change a file.
