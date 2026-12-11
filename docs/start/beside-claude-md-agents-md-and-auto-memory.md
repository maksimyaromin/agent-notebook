---
title: Beside CLAUDE.md, AGENTS.md and auto memory
description: 'What a coding agent already keeps between sessions, what a notebook adds to it, how agent-notebook plugs into each agent''s own mechanism, and how it compares with Claude Code''s auto memory.'
---

Your agent already carries instructions from one session to the next. Claude Code loads `CLAUDE.md` when a session starts, loads a rule file when the agent works in the files it names, and keeps an auto memory of what you tell it. Codex and Pi load `AGENTS.md`. agent-notebook doesn't replace any of this. It adds one notebook that all of them read, and a short block in `CLAUDE.md` or `AGENTS.md` that points to it.

With the notebook, a rule you agree on once reaches every session when it applies, in any agent, yours or a teammate's. The task you stopped on opens your next session on its branch. When code changes under a decision, the check fails until someone confirms the decision or changes it.

## What your agent already keeps

| Agent | Files in the repository | Memory the agent writes itself |
|---|---|---|
| Claude Code | `CLAUDE.md`, or `AGENTS.md` where there is no `CLAUDE.md`; rule files in `.claude/rules/` | auto memory, on by default in local sessions |
| Codex | `AGENTS.md` | memories, off by default |
| Pi | `AGENTS.md`, among its context files | none described |

The files in the middle column are in the repository, so every clone has them. Claude Code reads `CLAUDE.md` at the start of every session, along with any rule file that has no `paths` in its frontmatter. A rule file with `paths` loads when Claude reads, writes or edits a file that matches, so a rule about `src/api/` shows up when the agent works there.

Auto memory is written by the agent. During a session Claude decides what's worth keeping and saves it under `~/.claude/projects/<project>/memory/`, and the next session starts with the first 200 lines or 25 KB of the `MEMORY.md` index. [Claude Code's documentation](https://code.claude.com/docs/en/memory) says the memory belongs to one repository, and that "Auto memory is machine-local. ... Files are not shared across machines or cloud environments." The same page says what both mechanisms are: "Claude treats CLAUDE.md files and auto memory as context. They aren't enforced configuration."

Codex has memories too. Its documentation says they are off by default and kept under the Codex home directory. Pi's documentation describes context files and no memory of its own.

Claude Code and Pi also save each conversation on your machine so that you can resume it. Claude Code's documentation says it writes each session to a file under `~/.claude/projects/`, and that `claude --continue` or `claude --resume` reopens it. Pi's documentation describes saved sessions you can resume.

## What a notebook adds

Every agent gets the same records. `CLAUDE.md` and Claude Code's rule files serve Claude Code, `AGENTS.md` serves the others, and auto memory never leaves one machine. The notebook gives every session the same rule on every clone. In Claude Code and Codex a hook prints it, in Pi an extension does, and any other agent runs `anb context` because the block in its `AGENTS.md` asks it to. [What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) lists the moments for each agent.

A record arrives when it applies. A line in `CLAUDE.md` sits in every session whether the work touches it or not. In the notebook, a rule without a path is listed by title when a session starts, and a rule or decision bound to a file is named the first time the session works with that file. Claude Code's rule files do the same for Claude Code only. The notebook does it for every agent that has its hooks, and for any other agent that runs `anb context <path>` as the block asks.

The agent writes the records itself, at the steps you name in `CLAUDE.md` or `AGENTS.md`, such as a principle the team agrees on or a design a plan picks. [Record decisions as you work](../index.md#record-decisions-as-you-work) shows such an instruction, and [Decide what stays](../daily-work/decide-what-stays.md#what-deserves-a-record) helps you choose which records are worth keeping.

A decision is checked against its code. It's bound to the lines that carry it out, and when those lines change, `anb check` fails and names the decision until someone binds it again, edits it, supersedes it or archives it. A line in `CLAUDE.md` or in a memory has nothing to be compared with. It can go on describing code that changed a month ago, and nothing fails. [Bindings](../documentation/bindings.md#exact-definition) says exactly what a binding claims, and [When a check fails](../daily-work/when-a-check-fails.md#bind-edit-supersede-or-archive) what to do when it fails.

Unfinished work stays with its branch. A task records the branch it was started on, and a session that starts on that branch opens with the task and its last log entry, on any clone and in any agent with the hooks. [Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) follows a day of work this way.

## How it plugs into each agent

agent-notebook works through what each agent already has: hooks in Claude Code and Codex, an extension in Pi, and a short block in `CLAUDE.md` or `AGENTS.md`. With `anb setup --rules native`, Claude Code also loads the notebook's rules as its own rule files, and a rule's whole text arrives when the agent works in the files the rule names. [Setup](../documentation/setup.md#what-setup-writes) lists what setup writes for each agent.

## Compared with auto memory

Auto memory and a notebook can end up holding the same thing: something you told the agent and want it to remember. Auto memory keeps it for Claude Code on one machine. In the notebook it's a record that every agent gets on every clone.

In the notebook, the agent writes records at the steps your instruction names, so a notebook nobody asked the agent to write to stays empty.

Neither of them blocks an edit. A session whose task tells it to change code that a rule protects can read the rule and change the code anyway.

We compared the two on the [webhook service](../recipes/index.md#a-webhook-delivery-service). When the agent was asked to keep what a person had said, later Claude Code sessions kept to it more often when it was a record than when it was in auto memory. Auto memory also kept it without being asked. [Measurements](../sources/measurements.md#notebook-beside-claude-codes-auto-memory) has the counts.

## When your agent's files are enough

If you work alone, in one agent, on one machine, `CLAUDE.md`, rule files and auto memory may well be all you need. agent-notebook is for a way of working that has to hold across people, agents and machines: the same rules in every session, a task that moves with its branch, a decision that fails the check when its code changes.

You can run Claude Code with auto memory and no notebook, or a notebook with auto memory switched off. Auto memory is Claude Code's own setting, `autoMemoryEnabled` or the toggle in `/memory`. agent-notebook never reads or writes that memory, and `anb setup` leaves the setting as it finds it. Nothing gets into the notebook by itself either: every record is written by a person or by the agent, with `anb add` or in an editor.
