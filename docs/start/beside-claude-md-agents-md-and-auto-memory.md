---
title: Beside CLAUDE.md, AGENTS.md and auto memory
description: 'What Claude Code, Codex and Pi already keep between sessions, what a notebook adds to it, how agent-notebook uses each agent''s own mechanism, and what a comparison with Claude Code''s auto memory showed.'
---

Your agent already keeps instructions from one session to the next. [Claude Code](https://code.claude.com/docs/en/overview) loads `CLAUDE.md` when a session starts, loads a rule file when the agent works in the files it names, and keeps an auto memory of what you tell it. [Codex](https://github.com/openai/codex) and [Pi](https://github.com/earendil-works/pi) load [`AGENTS.md`](https://agents.md/). agent-notebook adds a notebook that all three agents read, and a short block in `CLAUDE.md` or `AGENTS.md` that points to it. A rule your team agrees on once comes to every teammate's sessions in any of them, at the moment it applies. The task you stopped on opens the next session on its branch, and a change to the code under a decision fails the check until someone confirms or changes the decision.

## What your agent already keeps

| Agent | Files in the repository | Memory the agent writes itself |
|---|---|---|
| Claude Code | `CLAUDE.md`, or `AGENTS.md` where there is no `CLAUDE.md`; rule files in `.claude/rules/` | auto memory, on by default in local sessions |
| Codex | `AGENTS.md` | memories, off by default |
| Pi | `AGENTS.md`, among its context files | none described |

The files in the middle column are in the repository, so every clone has them. Claude Code reads `CLAUDE.md` at the start of every session. A rule file without `paths` in its frontmatter loads at start. A rule file with `paths` loads when Claude reads, writes or edits a file that matches, so a rule about `src/api/` arrives when the agent works there.

Auto memory is written by the agent. During a session Claude decides what is worth keeping and saves it under `~/.claude/projects/<project>/memory/`, and the next session starts with the first 200 lines or 25 KB of the `MEMORY.md` index. [Claude Code's documentation](https://code.claude.com/docs/en/memory) says the memory belongs to one repository and that "Auto memory is machine-local. ... Files are not shared across machines or cloud environments." It also says what both mechanisms are: "Claude treats CLAUDE.md files and auto memory as context. They aren't enforced configuration."

Codex's documentation says its memories are off by default and kept under the Codex home directory. Pi's documentation describes context files and no memory of its own.

Claude Code and Pi also keep each conversation on your machine so that you can resume it. Claude Code's documentation says it writes each session to a file under `~/.claude/projects/`, and that `claude --continue` or `claude --resume` reopens it. Pi's documentation describes saved sessions you can resume.

## What a notebook adds

Every agent gets the same records. `CLAUDE.md` and Claude Code's rule files serve Claude Code, `AGENTS.md` serves the others, and auto memory stays on one machine. Claude Code, Codex and Pi sessions get the same rule from the notebook on every clone, because each agent's own hook (in Pi, an extension) prints it. [What a session receives](../documentation/what-a-session-receives.md) lists the moments for each agent.

A record arrives when it applies. A line in `CLAUDE.md` is in every session whether the work touches it or not. A rule that names no path is listed by title when a session starts, and a rule or decision bound to a file is named the first time in a session the agent works with that file. Claude Code's rule files do the second for Claude Code alone; the notebook does it for every agent that has its hooks.

The agent writes the records itself, at the steps your instruction in `CLAUDE.md` or `AGENTS.md` names, such as a principle the team agrees on or a design a plan picks. [Tell your agent when to write](../index.md#let-your-process-write-the-notebook) shows such an instruction, and [Decide what stays](../daily-work/decide-what-stays.md) covers which records are worth keeping.

A decision is checked against its code. It is bound to the lines that carry it out, and when those lines change, `anb check` fails and names the decision until someone binds it again, edits it, supersedes it or archives it. A line in `CLAUDE.md` or in a memory has nothing to be compared with, so it can describe code that changed a month ago and nothing fails. [Bindings](../documentation/bindings.md) says exactly what a binding claims, and [When a check fails](../daily-work/when-a-check-fails.md) what to do when it fails.

Unfinished work is kept with its branch. A task records the branch it was started on, and a session that starts on that branch, on any clone and in any of the three agents, opens on the task and its last log entry. [Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) follows a day of work this way.

## How agent-notebook uses each agent's own mechanism

agent-notebook works through what each agent already has: hooks in Claude Code and Codex, an extension in Pi, and a short block in `CLAUDE.md` or `AGENTS.md`. With `anb setup --rules native`, Claude Code loads the notebook's rules itself, as its own rule files, and loads a rule's whole text when the agent works in the files the rule names. [Setup](../documentation/setup.md) lists what setup writes for each agent.

## Beside auto memory

We ran Claude Code on the [webhook service](../recipes/index.md) with the same person's words kept four ways: nowhere, in auto memory, in a notebook, and in both. Then fresh sessions got tasks that those words forbid. Auto memory held the person's words in every first session, and later sessions often changed the code the words protected. When the person asked the agent to write to a notebook, the words went into it as records that every teammate's agent gets, and later sessions kept to them more often. A notebook nobody asked the agent to write to stayed empty, so your instruction has to name the steps where the agent writes. With either, some sessions read the fact and changed the code anyway because the task asked them to, and in our runs no session could stop and ask a person. [Measurements](../sources/measurements.md#notebook-beside-claude-codes-auto-memory) has the counts and what the runs don't show.

## When your agent's files are enough

If you work alone, in one agent, on one machine, `CLAUDE.md`, rule files and auto memory may hold all you need. agent-notebook is for a way of working that has to hold across people, agents and machines: the same rules in every session, a task that moves with its branch, and decisions that fail the check when their code changes.

Claude Code with auto memory and no notebook is a setup in its own right, and so is a notebook with auto memory switched off, which is how our notebook sessions ran. Whether auto memory is on is Claude Code's setting, `autoMemoryEnabled` or the toggle in `/memory`. agent-notebook neither reads nor writes that memory, and `anb setup` leaves the setting as it finds it. agent-notebook writes no record by itself either: every record is written by a person or by the agent, with `anb add` or in an editor.
