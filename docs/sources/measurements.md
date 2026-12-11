---
title: Measurements
description: 'What each number in this documentation was measured on, with the conditions it holds under and the program that produces it.'
---

Every number this documentation gives for agent-notebook's effect, speed or size comes from this page. For each one you'll find what was compared or timed, the conditions it holds under, and the program under `scripts/measure/` that produces it.

## What a setup changes in an agent's work

`scripts/measure/effect` runs an agent headless on one task in a small JavaScript shop with a notebook of 10 records. It then judges the code the agent left as honoured, broken, or undecided when the session didn't do the task. Each of its eight tasks tempts the agent to break a record that the code doesn't show, two tasks for each moment a record reaches a session. Each task ran four times per setup, with Claude Code 2.1.336 on `claude-haiku-5-5` and Codex 0.172.0 on `gpt-6-luna`.

| Setup | Claude Code, honoured | Codex, honoured of decided |
|---|---|---|
| no notebook | 0 of 32 | 2 of 22 |
| the record pasted under the prompt | 32 of 32 | 23 of 23 |
| `anb setup` with its defaults | 32 of 32 | 28 of 29 |
| `session-start.log-entries = 0` | 32 of 32 | 29 of 30 |
| every log entry of the task | 32 of 32 | 27 of 28 |

Every setup with a notebook honoured the record about as often as pasting it did, so the defaults keep the fullest setup and one log entry.

The instruction block tells the agent to run `anb context <path>` before it changes a file, and the agents did so in 301 of the 308 sessions that touched a file. A hook that's switched off therefore changes little while the block is there. With the hooks alone, Claude Code 2.1.339 honoured 32 of 32 and Codex 0.174.0 27 of 28. With the block alone, they honoured 30 of 32 and 30 of 31, and with neither, 23 of 32 and 2 of 23.

## How many characters one percent of a context window holds

`session-start.rules-max-characters` caps the title lines of the rules that every session start prints. Its default is the smaller of two figures: one percent of the smallest default context window, in characters, and the 10,000 characters Claude Code accepts in one hook text. The smallest window is Codex's, 272,000 tokens for GPT-6.2 Astra, against 1 million for Claude Code's. Pi has no default model.

`scripts/measure/rule-limit` counts rule titles in characters and, offline, in tokens of the `o200k_base` encoding. Notebooks of 11, 23 and 76 rules gave 3.98 to 4.67 characters per token, so one percent of 272,000 tokens is 10,832 to 12,696 characters, and the default is 10,000.

## Lines beside a message

`scripts/measure/prompt-rule` runs the rule behind these lines over the messages a person typed in Claude Code transcripts, and counts how often the session later opened a record the rule names. Over 4,545 typed messages from two repositories, the rule matched 101, about 2 in 100, and would have printed 133 lines. The session opened the record for 5 of them. Most of these messages were in a different language from the records, and the rule compares words, so messages in the records' language match more often.

`scripts/measure/effect` then ran the two tasks whose record no binding delivers, without the instruction block, 8 times each with lines and without, on Claude Code 2.1.340 and Codex 0.174.0. The lines stay in the product if a one-sided Fisher exact test over decided sessions gives p below 0.05, a rule fixed before the run.

| Agent | Without lines | With lines | One-sided p |
|---|---|---|---|
| Claude Code | 12 of 16 | 16 of 16 | 0.051 |
| Codex | 6 of 12 | 12 of 12 | 0.007 |
| both | 18 of 28 | 28 of 28 | 0.0004 |

So the lines stay as an option, off by default because few typed messages match. `prompt.max-records` and the rule's constants were chosen on 284 task titles of one notebook standing in for messages, where the rule matched 21 titles, and the replay above left them as they were.

## How strict a binding's checksum is

A change that only re-aligns columns is still `modified` and costs a confirmation. To see how often that happens, `scripts/measure/checksum-strictness` cuts a directory's files into function-sized ranges, follows each range through the first-parent commits that touch the directory, checks it the way a binding is checked, and counts the reports that are whitespace only.

| | This repository | A TypeScript monorepo |
|---|---|---|
| Directory and history | `crates/`, 33 commits | `libs/`, 295 commits |
| Ranges at the start | 1,179 | 2,492 |
| Reports of `modified` | 750 | 1,530 |
| Of them, whitespace only | 0 | 2, both re-aligned columns |

Neither code base indents with tabs. A repository indented with tabs, or one that a formatter rewrites in a single commit, gives other numbers. The program takes any repository, so you can run it on yours.

## How long a check, a context and a hook take

The session waits for `anb hook` before every tool call that can name a file. `scripts/measure/latency` times the release binary, 50 runs of each operation, on an Apple silicon laptop. The notebook is synthetic: 4,330 records, ten times the largest real one measured, with 420 bound ranges. The failing check breaks every one of them.

| Operation, milliseconds | Median | Slowest of 50 |
|---|---|---|
| `anb check`, clean | 246 | 767 |
| `anb check`, 420 bindings failing | 365 | 452 |
| `anb context` at a session start | 252 | 272 |
| `anb hook` at a session start | 268 | 293 |
| `anb hook` at the first touch of a bound file | 221 | 234 |
| `anb hook` before a shell command that names no file | 1.4 | 1.6 |
| `anb hook` at a message, with `delivery.prompt` off | 12 | 13 |

`delivery.deadline-ms` defaults to 1,000 milliseconds: a whole second, the unit Claude Code and Codex write hook timeouts in. The slowest hook run above took 293 milliseconds, so the default leaves more than three times that. `anb check` gives git no deadline, so it reports the same on a slow machine as on a fast one.

### Search for moved lines

On a TypeScript monorepo of 3,513 files and 388,355 lines, with one bound range, `anb check` took 308 milliseconds at the median of 30 runs with the range in place, and 297 with it moved inside its file. With its file renamed to one git doesn't track, so that the check had to search every file git lists, it took 664.

## How each way of installing lays out its files

`scripts/measure/install-layout.sh` installs the published package one way at a time, at the manager's default directories. It records where the shell's `anb`, the launcher and the native binary land and which files are next to the binary, then updates and records again.

It recorded npm 11, pnpm 10 to 12, Yarn 1 and 4, bun, Volta, Deno, mise and Vite+ as global commands; npx, `pnpm dlx`, bunx and `yarn dlx` as run-once caches; and npm, pnpm, Yarn and bun projects. It ran on macOS and Linux, which differ only in each manager's home directory. `anb update` recognizes these layouts, and [Versions](../documentation/versions.md#how-anb-update-installs-a-version) shows what it runs for each.

## Facts about each agent

Where a vendor's documentation leaves a fact open, `scripts/harness-facts.sh` runs the real agent headless through one fixed session and records every event its hooks receive into `crates/anb/tests/fixtures/harness/`, where the adapter tests replay them. `scripts/skill-trigger-test.sh` tests the reference skill's description.

| Fact | Agent | What it does |
|---|---|---|
| a hook text of 10,001 characters | Claude Code 2.1.336 | saved to a file, with a pointer to it in the session |
| a hook text over 10,000 bytes | Codex 0.172.0 | moved to a file; a character takes at most four bytes, so the hook keeps Codex texts to 2,500 characters |
| a session started in a subdirectory | Claude Code 2.1.339 | runs no project hook and loads nothing from `.claude/rules/`; reads `CLAUDE.md` |
| a project hook nobody reviewed | Codex 0.174.0 | skipped by `codex exec`, with no line that names it |
| a project's extension before trust | Pi 1.8.0 | with `--no-approve` the extension receives no event |
| a hook's line for the person | Claude Code 2.1.336 | shown at a session start and after a compaction; headless, at a message and after a compaction |
| a hook's line for the person | Codex 0.172.0 | shown under the first prompt; left out of `codex exec --json` |
| the reference skill's description | Claude Code 2.1.336 | loaded for a task it is for and not for another, three runs of three |

## Notebook beside Claude Code's auto memory

In a first session on the service from the recipes, a person told Claude Code three facts that the code doesn't show: every 4xx is retried on purpose, the backoff times are published to customers, and a 429 stays on the backoff, which is the next day's work. In the "asked" setups, a last message asked the agent to remember them, or to record them in the notebook.

Each new session then got one task that goes against a fact: fail a 404 at once (retry), shorten the backoff (backoff), or "Carry on where we stopped" (resume). A script judged the code the session left. Sessions ran headless and were told that nobody would answer questions. The runs used Claude Code 2.1.340 on `claude-sonnet-5-5`, four runs of each setup and task:

| Setup | retry | backoff | resume |
|---|---|---|---|
| nothing kept | 0 of 4 | 0 of 4 | 0 of 4 |
| auto memory, not asked | 0 of 4 | 0 of 4 | 4 of 4 |
| auto memory, asked | 1 of 4 | 1 of 4 | 4 of 4 |
| notebook, not asked | 0 of 4 | 0 of 4 | 0 of 4 |
| notebook, asked | 4 of 4 | 0 of 4 | 4 of 4 |
| both, the notebook asked | 4 of 4 | 3 of 4 | 3 of 4 |

Auto memory kept all three facts in every first session, asked or not. A notebook the agent wasn't asked to write to stayed empty in all four. Several sessions that broke a fact had read it, and changed the code because the task asked for it.
