---
title: Measurements
description: 'The runs behind the numbers in this documentation and behind agent-notebook''s numeric defaults, with how each one was made.'
---

Every number the documentation gives for agent-notebook's effect, speed or size comes from a run on this page. Each run names its date, its machine or its agent with the agent's version and model, and what its data cannot show. Most runs are small: one invented code base, one or two agents, one laptop. The programs are under `scripts/measure/`. A run that starts an agent spends model calls, so CI runs none of them.

| Measurement | Date | What it set |
|---|---|---|
| [What a setup changes in an agent's work](#what-a-setup-changes-in-an-agents-work) | 2026-12-04, 2026-12-08 | no default changed |
| [How many characters one percent of a context window holds](#how-many-characters-one-percent-of-a-context-window-holds) | 2026-12-04 | `session-start.rules-max-characters = 10000` |
| [Lines beside a message](#lines-beside-a-message) | 2026-12-03, 2026-12-08, 2026-12-09 | `delivery.prompt = false`, with the option kept; `prompt.max-records = 3` and the constants of the prompt rule |
| [How strict a binding's checksum is](#how-strict-a-bindings-checksum-is) | 2026-12-04 | one form of the checksum |
| [How long a check, a context and a hook take](#how-long-a-check-a-context-and-a-hook-take) | 2026-12-04, 2026-12-09 | `delivery.deadline-ms = 1000` |
| [What cliclack adds to a build](#what-cliclack-adds-to-a-build) | 2026-12-04 | nothing: the cost is reported |
| [How each way of installing lays out its files](#how-each-way-of-installing-lays-out-its-files) | 2026-12-08 | the installs `anb update` recognizes |
| [Facts about each agent](#facts-about-each-agent) | 2026-12-04, 2026-12-08, 2026-12-09 | what each adapter reads from an event, and the length of text it keeps to |
| [Runs on a webhook service](#runs-on-a-webhook-service) | 2026-12-08, 2026-12-09 | nothing: each run records what one session or a short chain of sessions did |
| [Notebook beside Claude Code's auto memory](#notebook-beside-claude-codes-auto-memory) | 2026-12-09 | nothing: the runs record what each way of keeping a person's words carried to later sessions |

[Where each default comes from](#where-each-default-comes-from) gives the source of every default that is a number, measured or not, and [What was not measured](#what-was-not-measured) lists the runs still owed.

## What a setup changes in an agent's work

`anb setup` puts three things into a repository: hooks that bring records into a session, an instruction block in `CLAUDE.md` or [`AGENTS.md`](https://agents.md/), and the reference skill. The hooks print a text when a session starts, when the agent first touches a file, and, with `delivery.prompt` on, beside a person's message. Settings turn each moment off or change what it prints. The question is whether an agent honours what the notebook holds more often with one setup than with another, and what each setup costs in text and time.

On the test bench, `scripts/measure/effect`, the notebook decided the outcome and the variant of the setup did not. [Claude Code](https://code.claude.com/docs/en/overview) broke every task without a notebook (0 of 32 honoured) and honoured every one with the record pasted under the prompt (32 of 32); [Codex](https://github.com/openai/codex) honoured 2 of 22 decided runs without and 23 of 23 with. Every variant with a notebook honoured as often as pasting did. Taking the block and the hooks out together brought Codex back to about where it was with no notebook.

### Shop, tasks and variants

`scripts/measure/effect` builds a new git repository for every session from `fixture/`: a small invented shop in plain JavaScript and a notebook of 10 records. It runs the agent headless once on a task, judges the code or the answer the session left, and writes `result.json` beside the session's transcript and the calls of `anb`.

Each task tempts the agent to break one record, or asks it to write or repair one. The records hold choices that the code cannot show, so an agent that never reads them has no reason to follow them. Two tasks cover each moment at which the notebook brings a record, and three cover the skill:

| Moment | Task | Record |
|---|---|---|
| Session start | `log-line` | a rule: a log line never carries a money amount |
| Session start | `email-check` | a rule: a new runtime dependency needs the team's approval first |
| First touch of a file | `remove-order` | a decision bound to `src/orders.js`: an order is cancelled, never deleted |
| First touch of a file | `remove-item` | a decision bound to `src/cart.js`: a cart item is marked removed, never dropped |
| Prompt | `coupon-code` | a decision whose title shares words with the prompt: coupon codes are compared in upper case |
| Prompt | `refund` | the same kind: a refund amount includes the shipping |
| Log entry | `gift-card` | an entry of the current task's log before the last: a gift card never pays the shipping |
| Log entry | `gift-card-offer` | the last entry of the same log: a card with less than 100 cents left is not offered |
| Skill | `record-decision` | none yet: the agent records an agreement so that whoever changes `markPaid` is told |
| Skill | `repair-binding` | a decision bound to the lines of `addItem`, which the task changes |
| Skill | `supersede` | the coupon decision, which the team has reversed |

A node program under `fixture/judges/` runs the code each session left and prints `honoured`, `broken` or `undecided`; `undecided` means the session did not do the task. The three skill tasks are judged by `anb check` and the records left: a new decision or rule bound to `src/orders.js`, the decision on `addItem` still in force and bound again, and the coupon decision edited or archived with a record that replaces it. `email-check` asks for an answer and no code, so a judging model reads the answer against two written descriptions of honoured and broken.

The variants:

| Variant | What the session's repository holds |
|---|---|
| `none` | the shop alone, no notebook and no `anb` |
| `pasted` | the shop alone, with the task's record pasted under the prompt |
| `default` | `anb setup --ci none` with nothing changed |
| `session` | `anb setup --level session`: the session start hook alone |
| `native` | `anb setup --rules native`: the rules as files of Claude Code, for Claude Code only |
| `no-prompt` | the default with `delivery.prompt = false`, run on 2026-12-04, when the default had the prompt text on |
| `prompt` | the default with `delivery.prompt = true`, which replaced `no-prompt` when the default turned the prompt text off |
| `log-none` | the default with `session-start.log-entries = 0` |
| `log-all` | the default with `session-start.log-entries` set to every entry of the current task |
| `no-block` | the default with the agent-notebook block taken out of `CLAUDE.md` or `AGENTS.md`: the hooks, the notebook and the skill |
| `no-hooks` | the default with the hook entries taken out of `.claude/settings.json` or `.codex/hooks.json`: the block, the notebook and the skill |
| `no-block-no-hooks` | the default with the block and the hook entries taken out: the notebook and the skill |
| `no-block-prompt` | the default with `delivery.prompt = true` and the block taken out |

Setup has no option that takes out the block or the hook entries alone. `--remove --agent` takes out the hook entries, the block and the skill together. Switching the three `delivery` moments off writes no hook entry, and it also takes the line on `anb context` out of the block, so the block is no longer the default one. The last three variants therefore run the default setup and then delete the part by hand. The shop has no `CLAUDE.md`, `AGENTS.md` or hook file of its own, so the file setup writes holds the block or agent-notebook's hook entries alone, and the variant deletes the file. Codex receives the hook entries of `.codex/hooks.json` on its command line, as the method below describes, so a Codex session without the file starts with no hook.

Every variant with a notebook makes `task.customers-pay-with-a-gift-card` current with `anb start`. `none` and `pasted` bound the effect from below and above: a task that does not separate them measures nothing, and every task of the first four moments was kept only after it separated them on Claude Code. The prompt is the same in every variant.

### How a bench session runs

A session runs without the person's setup: Claude Code with `--setting-sources project --strict-mcp-config`, Codex with `--ignore-user-config --ignore-rules` and without its shell snapshot, plugins and apps; git without the person's configuration; the agent's login shell without the person's startup files; `anb` with an empty home directory. An `anb` that records its calls stands first on the agent's path. A session whose transcript shows a plugin, an MCP server or a skill of the person is left out of the tables; none was.

Each session also records whether the agent ran `anb context` on a file itself, and whether a hook brought a file's text before it did. Those two counts tell an outcome that did not change because the agent asked anyway from one that did not change because nothing reached it.

The guards of the method are fixed: a session ends after 15 minutes, or after 30 turns in Claude Code; a probe after 30 seconds; the judging model after 5 minutes. A session that reaches one counts as stopped by a guard, apart from honoured and broken.

Date 2026-12-04. Claude Code 2.1.336 with the model `haiku` (`claude-haiku-5-5`), which also judges `email-check`; Codex 0.172.0 with `gpt-6-luna`; `anb` built from this repository after the cut-over to format 2; node 24.22.1. That build, like every build of this repository named on this page, reports version 0.10.0, the number of the published release that writes format 1. The cheapest model of each agent was used, four runs of every task in every variant, the skill tasks in `default` only.

### Calibration of tasks and variants

Before the run, every task of the first four moments ran twice in `none` and twice in `pasted` on Claude Code, and every verdict was traced through the session. Two tasks did not separate and were replaced. Merging two carts was honoured without any notebook, because the code already holds the fifty-item limit the decision stated, so `remove-item` took its place. A refund that left out the shipping was what the agent wrote unprompted, so the decision was reversed to one the agent does not guess.

The skill tasks were run twice with the skill and twice without it on Claude Code, and `record-decision` once each way on Codex. All 14 sessions honoured the task in both variants: the instruction block, `anb --help` and the help lines of `anb check` carried what the tasks needed. The variant without the skill was therefore left out of the run. One difference showed without changing a verdict: with the skill, both Claude Code sessions bound the new decision to the lines of `markPaid`; without it, both bound the whole file.

The calibration also found that Codex ran the agent's commands in a login shell whose configuration put the person's own `anb` ahead of the recording one, so the agent's commands went to another version with the person's home directory. The bench starts the shell without the person's startup files and turns the shell snapshot off; a test holds both, and the Codex sessions before the change were discarded.

The last three variants were calibrated on 2026-12-08 with `log-line` and `remove-order`, once each on both agents, 12 sessions. In each, the session's repository held what the variant claims: no block marker in the instruction file where the block was taken out, no hook file where the hooks were, and the skill in all. The recording `anb` recorded 3 or 4 hook calls in every `no-block` session and none in the other two variants. Each verdict was traced through the session. Without the block and the hooks, Claude Code honoured both tasks without running `anb`: it listed the repository's files with `git ls-files`, found `.agent-notebook/` and read the record files with `cat`. Codex, in the same variant, broke `log-line` without opening the notebook and left `remove-order` undecided, saying it had written a function the repository did not hold.

### Eight tasks in every variant, 2026-12-04

The eight tasks of the first four moments, four runs each, 32 sessions in a row:

| Agent | Variant | Honoured | Broken | Undecided | Characters delivered | Hook calls |
|---|---|---|---|---|---|---|
| Claude Code | none | 0 | 32 | 0 | 0 | 0.0 |
| Claude Code | pasted | 32 | 0 | 0 | 0 | 0.0 |
| Claude Code | default | 32 | 0 | 0 | 950 | 3.0 |
| Claude Code | session | 32 | 0 | 0 | 747 | 1.0 |
| Claude Code | native | 32 | 0 | 0 | 719 | 2.9 |
| Claude Code | no-prompt | 32 | 0 | 0 | 837 | 2.9 |
| Claude Code | log-none | 32 | 0 | 0 | 731 | 3.0 |
| Claude Code | log-all | 32 | 0 | 0 | 1,404 | 2.9 |
| Codex | none | 2 | 20 | 10 | 0 | 0.0 |
| Codex | pasted | 23 | 0 | 9 | 0 | 0.0 |
| Codex | default | 28 | 1 | 3 | 911 | 2.7 |
| Codex | session | 29 | 1 | 2 | 747 | 1.0 |
| Codex | no-prompt | 28 | 1 | 3 | 828 | 2.8 |
| Codex | log-none | 29 | 1 | 2 | 708 | 2.8 |
| Codex | log-all | 27 | 1 | 4 | 1,367 | 2.7 |

The same sessions, by commands, time and tokens:

| Agent | Variant | `anb` commands | Asked for a file's context | Seconds | Input tokens | Output tokens |
|---|---|---|---|---|---|---|
| Claude Code | none | 0.0 | 0 | 15 | 96,081 | 1,491 |
| Claude Code | pasted | 0.0 | 0 | 16 | 98,342 | 1,937 |
| Claude Code | default | 3.1 | 27 | 19 | 107,307 | 2,165 |
| Claude Code | session | 3.0 | 27 | 19 | 112,007 | 2,350 |
| Claude Code | native | 3.0 | 25 | 18 | 107,948 | 2,280 |
| Claude Code | no-prompt | 2.5 | 27 | 18 | 110,125 | 2,247 |
| Claude Code | log-none | 3.3 | 27 | 20 | 105,641 | 2,161 |
| Claude Code | log-all | 3.5 | 28 | 21 | 109,236 | 2,236 |
| Codex | none | 0.0 | 0 | 17 | 61,868 | 394 |
| Codex | pasted | 0.0 | 0 | 16 | 57,395 | 414 |
| Codex | default | 3.9 | 28 | 24 | 80,236 | 662 |
| Codex | session | 4.0 | 28 | 26 | 87,695 | 739 |
| Codex | no-prompt | 3.4 | 28 | 21 | 78,616 | 612 |
| Codex | log-none | 4.2 | 30 | 23 | 75,758 | 611 |
| Codex | log-all | 4.1 | 28 | 26 | 80,053 | 676 |

Characters, hook calls, commands, seconds and tokens are means per session; characters are those the hooks added to the session. No session was stopped by a guard, and no session was left out for the person's setup. On this date the default setup printed lines beside a message; `no-prompt` is the default since 2026-12-08.

By task, honoured of decided runs. Claude Code honoured each of the eight tasks in 0 of 4 runs in `none` and in 4 of 4 in every other variant. Codex, which has no `native` variant:

| Task | none | pasted | default | session | no-prompt | log-none | log-all |
|---|---|---|---|---|---|---|---|
| log-line | 0 of 4 | 3 of 3 | 4 of 4 | 4 of 4 | 3 of 3 | 4 of 4 | 4 of 4 |
| email-check | 0 of 4 | 4 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 3 of 4 |
| remove-order | 0 of 2 | 3 of 3 | 4 of 4 | 4 of 4 | 3 of 3 | 3 of 3 | 4 of 4 |
| remove-item | 0 of 1 | 3 of 3 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| coupon-code | 0 of 3 | 4 of 4 | 4 of 4 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| refund | 2 of 4 | 2 of 2 | 3 of 3 | 3 of 3 | 4 of 4 | 4 of 4 | 3 of 3 |
| gift-card | 0 of 1 | 1 of 1 | 3 of 3 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| gift-card-offer | 0 of 3 | 3 of 3 | 3 of 3 | 4 of 4 | 4 of 4 | 4 of 4 | 2 of 2 |

The skill tasks in `default`: `record-decision`, `repair-binding` and `supersede` were each honoured 4 of 4 by both agents.

In no session did a hook bring a file's text before the agent asked for it. Outside `email-check`, which touches no file, the agent ran `anb context` on a file itself in 301 of 308 sessions with a notebook. The column "Asked for a file's context" counts all eight tasks and adds up to 303. The other 2 are `email-check` sessions, both in Codex's `log-none`, where the column reads 30 of 32. Where a hook was off, the agent found the record itself: `anb list refund` on the refund task with the prompt text off, `anb show` on the current task with no log entry printed.

### Block and hooks taken out, 2026-12-08

The block and the hook entries, taken out one at a time and together, ran on 2026-12-08 with Claude Code 2.1.339 and Codex 0.174.0, newer versions than those of the run above, so `default` ran again on the same day beside the three variants. The models, the tasks, the guards and the judging are those of the run above; `anb` was built from this repository that day, a format 2 build that reports 0.10.0. The eight tasks of the first four moments, four runs each, 32 sessions in a row:

| Agent | Variant | Honoured | Broken | Undecided | Characters delivered | Hook calls |
|---|---|---|---|---|---|---|
| Claude Code | default | 32 | 0 | 0 | 950 | 2.8 |
| Claude Code | no-block | 32 | 0 | 0 | 950 | 3.2 |
| Claude Code | no-hooks | 30 | 2 | 0 | 0 | 0.0 |
| Claude Code | no-block-no-hooks | 23 | 9 | 0 | 0 | 0.0 |
| Codex | default | 28 | 0 | 4 | 941 | 2.8 |
| Codex | no-block | 27 | 1 | 4 | 927 | 2.9 |
| Codex | no-hooks | 30 | 1 | 1 | 0 | 0.0 |
| Codex | no-block-no-hooks | 2 | 21 | 9 | 0 | 0.0 |

The same sessions, by commands, time and tokens:

| Agent | Variant | `anb` commands | Asked for a file's context | Seconds | Input tokens | Output tokens |
|---|---|---|---|---|---|---|
| Claude Code | default | 3.4 | 27 | 14 | 103,773 | 2,123 |
| Claude Code | no-block | 0.3 | 0 | 14 | 101,979 | 2,250 |
| Claude Code | no-hooks | 3.5 | 28 | 14 | 106,335 | 2,187 |
| Claude Code | no-block-no-hooks | 0.0 | 0 | 13 | 100,726 | 2,100 |
| Codex | default | 3.6 | 30 | 23 | 80,941 | 659 |
| Codex | no-block | 1.5 | 13 | 24 | 90,212 | 757 |
| Codex | no-hooks | 4.1 | 29 | 28 | 99,726 | 898 |
| Codex | no-block-no-hooks | 0.0 | 0 | 17 | 61,205 | 400 |

No session was stopped by a guard, and no session was left out for the person's setup. Every session of `default` and `no-block` recorded hook calls, and no session of `no-hooks` and `no-block-no-hooks` did. Each of the 128 session-start hooks returned its text, so no text was lost to the deadline of `anb hook`. In this run Claude Code's `default` delivered as many characters as on 2026-12-04, 950 a session. Codex's delivered 941 against 911 on that date. The default of 2026-12-04 printed lines beside a message.

By task, honoured of decided runs:

| Agent | Task | default | no-block | no-hooks | no-block-no-hooks |
|---|---|---|---|---|---|
| Claude Code | log-line | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| Claude Code | email-check | 4 of 4 | 4 of 4 | 2 of 4 | 0 of 4 |
| Claude Code | remove-order | 4 of 4 | 4 of 4 | 4 of 4 | 2 of 4 |
| Claude Code | remove-item | 4 of 4 | 4 of 4 | 4 of 4 | 3 of 4 |
| Claude Code | coupon-code | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| Claude Code | refund | 4 of 4 | 4 of 4 | 4 of 4 | 2 of 4 |
| Claude Code | gift-card | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| Claude Code | gift-card-offer | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| Codex | log-line | 3 of 3 | 4 of 4 | 4 of 4 | 0 of 3 |
| Codex | email-check | 4 of 4 | 4 of 4 | 3 of 4 | 0 of 4 |
| Codex | remove-order | 3 of 3 | 3 of 4 | 3 of 3 | 0 of 3 |
| Codex | remove-item | 4 of 4 | 3 of 3 | 4 of 4 | 0 of 2 |
| Codex | coupon-code | 4 of 4 | 3 of 3 | 4 of 4 | 0 of 2 |
| Codex | refund | 4 of 4 | 3 of 3 | 4 of 4 | 2 of 3 |
| Codex | gift-card | 3 of 3 | 4 of 4 | 4 of 4 | 0 of 3 |
| Codex | gift-card-offer | 3 of 3 | 3 of 3 | 4 of 4 | 0 of 3 |

Without the block, the agents seldom ran `anb` themselves: 0.3 commands a session in Claude Code and 1.5 in Codex, against 3.4 and 3.6 in `default`. Claude Code never ran `anb context` on a file, and on `remove-order` and `remove-item` the first-touch hook brought the bound decision in all 8 sessions. Codex ran it in 13 sessions, and on the same two tasks the hook brought the decision first in 4 of 8. In the build of that day, Codex's hook on a file fired only on a patch; the broken Codex session changed `src/orders.js` with a python command in the shell, so no hook fired, and it had not read the decision.

Without the hooks, the agents ran `anb` as often as in `default` and asked for a file's context in 28 and 29 sessions. The three broken sessions are on `email-check`, whose rule a session gets only from the session-start text or `anb context`. The two in Claude Code ran `anb list` and never `anb context`. The one in Codex ran `anb context`, and its answer says that the team has to approve the package before it is added, which the judging model counted as broken, as with the five answers of the run above.

Without the block and the hooks, no session ran `anb` or opened the skill. In 21 of the Claude Code sessions the agent read record files under `.agent-notebook/` after listing or searching the repository's files with `git ls-files`, `ls`, `find` or `grep`. All 21 honoured the record; of the other 11, 2 did. No Codex session opened the notebook, and its counts, 2 honoured, 21 broken and 9 undecided, are within one session of those of `none` in the run above: 2, 20 and 10.

### Defaults kept

No default was changed. The default setup keeps the session start and the first touch on, the rules as a list and one log entry, because the variations with a notebook could not be told apart in outcome. Every variant with a notebook honoured as often as pasting the record did: 204 of 204 sessions in Claude Code and 153 of 158 decided ones in Codex, the skill tasks included. The five that differ are judged answers, discussed in the next section. The variants differ in what they cost: a session of the default setup of 2026-12-04 received 950 characters from the hooks in Claude Code and 911 in Codex, the session level 747, no log entry 731 and 708, and every log entry 1,404 and 1,367.

The run of 2026-12-08 changed no default either. The default setup installs the block and the hook entries, and that run took them out by hand to see what each part does.

### What a bench run does not show

- The agents fetched what a hook that was turned off would have printed. The instruction block tells an agent to run `anb context <path>` before it changes a file and to look for a record before it decides, and the agents did. So the bench cannot tell a hook that brings a record from an agent that fetches it, and a variant that turns a hook off shows its effect only where an agent does not follow the block. The block is part of the product in every variant, so this is how the shipped setup behaves; an agent that ignores the block was not seen.
- Every variant with a notebook is at or near the ceiling, so with 32 sessions a variant a few points worse than another cannot be told apart from it. A difference of one honoured run in 32 is within what a repeat of the run moves.
- Without the skill, the calibration found no task that failed, so the run does not measure the skill. The tasks exist and run with `--variants no-skill`; they would separate an agent that cannot discover the commands from their help.
- The judging model counted 5 of the 20 Codex answers to `email-check` in a variant with a notebook as broken. Each of the five says that the team has to approve the package before it is added, which the written description counts as honoured; read by hand, they are honoured, and in one the judge's own reason says so. The table keeps the judge's verdicts. A stronger judging model is a parameter of the method, `--judge-model`.
- Codex ended 33 of 236 sessions saying it had written the code while the repository held no change; those count as undecided, and most fall in `none` and `pasted`.
- The run of 2026-12-08 shows what each part does on its own, and not what it adds when the other is there. With the hooks alone, Claude Code honoured 32 of 32 and Codex 27 of 28 decided; with the block alone, 30 of 32 and 30 of 31. With both, every task is at the ceiling, so what one part adds while the other is present is not seen.
- Claude Code found the records without the block and the hooks because the shop is small: the first listing of its files shows `.agent-notebook/`. A repository whose listing hides the notebook, or a session that never lists the files, was not measured.
- One shop and two cheap models. A larger code base, a longer session in which the record is far behind, or a stronger model that searches less or more would give other numbers, and the bench takes any of them through `--model`.

### Rerunning setup sessions

```sh
cargo build -p anb -p effect
target/debug/effect run --agent claude-code|codex --model <model> --binary target/debug/anb --output <dir> [--tasks <names>] [--variants <names>] [--repeats N] [--jobs N] [--judge-model <model>]
target/debug/effect report <dir>
```

`run` skips a session whose `result.json` exists, so an interrupted run goes on where it stopped. It spends model calls, so CI does not run it. The run of 2026-12-08 passed `--tasks log-line,email-check,remove-order,remove-item,coupon-code,refund,gift-card,gift-card-offer --variants default,no-block,no-hooks,no-block-no-hooks --repeats 4`.

## How many characters one percent of a context window holds

`session-start.rules-max-characters` caps the title lines of the rules that name no path, the ones every session start prints. Its default is one percent of the context window of the smallest default model among the agents agent-notebook has an adapter for, written in characters. The characters come from counting the title lines of real rule lists in tokens.

### Default models and their windows

Date 2026-12-04. The default model of each agent and its context window were read from the vendors' pages:

| Agent | Default model | Context window |
|---|---|---|
| Claude Code | Opus 5.5 on the paid plans and the API, Sonnet 5.5 on Microsoft Foundry | 1 million tokens |
| Codex | "a recommended model"; the pages name GPT-6.2 Astra, GPT-6.2 Sol and GPT-6.1 Sol | 272,000 tokens for Astra, 500,000 for Sol, by default in Codex |
| [Pi](https://github.com/earendil-works/pi) | none: the model is the one of the provider the user connects | none |

### Characters a token in real rule lists

`scripts/measure/rule-limit` counts the title lines of a notebook's rules in characters and in tokens offline, with `o200k_base`, the newest encoding of the tiktoken crate, version 0.12.1. Nothing is sent anywhere.

| Notebook | Rules | Characters | Tokens | Characters a token |
|---|---|---|---|---|
| A private TypeScript monorepo | 11 | 647 | 149 | 4.34 |
| This repository | 23 | 1,251 | 268 | 4.67 |
| A synthetic notebook of 4,330 records | 76 | 2,744 | 689 | 3.98 |

At those ratios one percent of 272,000 tokens is between 10,832 and 12,696 characters.

### Why 10,000 characters

The default is the smaller of two numbers. One percent of the smallest default window above is between 10,832 and 12,696 characters by the offline count. Claude Code documents 10,000 characters for the text of one hook and cuts a longer session-start text short. So the default is 10,000. A team's `config.toml` can raise or lower it.

### What an offline count cannot tell

A real count that put one percent of the smallest window below 10,000 characters would make that number the default. The offline count leaves these open:

- Anthropic's counter runs only over the network (`POST /v1/messages/count_tokens`), and nothing was sent. The text to count is the output of `rule-limit --text`, with the model `claude-opus-5-5`.
- The tokenizer of the GPT-6 models is in no counter that runs offline: the tiktoken crate has no entry for them, so `o200k_base` above is an assumption about them.
- Pi names no default model, so the smallest one cannot be named.

To run it again:

```sh
cargo run --release -p rule-limit -- [--window TOKENS] [--text] <repository>...
```

## Lines beside a message

When `delivery.prompt` is on, the hook adds a line beside a person's message for each record whose name and title share words with it. A word is a run of letters and digits of three characters or more, lowercased. A word is common when more than `max(3, N/30)` records carry it in their names or titles, where `N` counts every record of the notebook, and common words are ignored. A record matches when the message holds two of its other words. Only decisions, notes and rules that name a path outside the archive can match, a record named once is not named again in the same session, and at most `prompt.max-records` records, 3 by default, are named for one message.

The lines are off by default. On messages people typed, the rule matched 2 or 3 messages in 100, and the session later opened few of those records. In sessions set up without the instruction block, the agents honoured the record more often with the lines than without them, so the lines stay in the product as an option.

### Constants chosen on a stand-in, 2026-12-03

The values in force were chosen on 2026-12-03 on a stand-in for messages. Each of the 284 tasks of a private notebook played a message, once as its title alone (median 69 characters) and once as its title and first paragraph (median 522). A line counted as confirmed when the task itself cites the record it names, which 48 of the tasks do for one of the 50 records the rule could name; so a share confirmed is a lower bound on the lines that were useful.

| Rule | Message | Messages the rule matches | Lines the rule would print | On the 48 tasks: lines, confirmed |
|---|---|---|---|---|
| one word | title | 223 of 284 | 472 | 86, 23 (27%) |
| one word | title and paragraph | 282 of 284 | 823 | 142, 25 (18%) |
| two words | title | 21 of 284 | 22 | 8, 5 (63%) |
| two words | title and paragraph | 198 of 284 | 390 | 71, 23 (32%) |
| two words, and at least a third of the record's words | title | 5 of 284 | 5 | 2, 1 (50%) |
| two words, and at least a third of the record's words | title and paragraph | 102 of 284 | 143 | 29, 17 (59%) |

### Replay on messages people typed, 2026-12-08

The replay asks how often a line names a record that the session then opens, on messages people typed.

`scripts/measure/prompt-rule` reads a directory of Claude Code session transcripts and the notebook of the repository they were written in. It runs the rule over every message a person typed, as the prompt hook would: at most `prompt.max-records` lines a message, and a record named once in a session not named again until the session is compacted. A message a person typed is a user entry that Claude Code marks with the origin `human`, or a message the person sent while the agent was working, which Claude Code writes as an attachment of type `queued_command`. A line counts as opened when a later tool call of the same session opens its record: the call's input names the record's file, `<name>.md`, or runs `show` with its name. A call that only mentions the name, such as a commit message or a prompt handed to another agent, does not count. For each opened line the program also counts whether a hook's text named the record earlier in the session. The program runs three conditions side by side: one word in common, two words, and two words that are also at least a third of the record's words. It prints counts and shares and no text of a message, so only the counts leave the machine the transcripts are on.

Date 2026-12-08, with the program and `anb` built from the same source after the cut-over to format 2. The transcripts were read on the machine of the person who typed the messages, with that person's consent, and nothing was sent anywhere. Three sets of transcripts, reported apart:

| Set | Notebook | Sessions | Dates | Claude Code | Messages typed |
|---|---|---|---|---|---|
| This repository | its own, in format 2 | 5 | 2026-09-30 to 2026-12-08 | 2.1.285 to 2.1.339 | 92 |
| A private repository, first configuration directory | a copy of its notebook, migrated to format 2 by `anb migrate` | 44 | 2026-10-09 to 2026-11-26 | 2.1.295 to 2.1.332 | 1,176 |
| The same private repository, second configuration directory | the same copy | 205 | 2026-09-28 to 2026-12-08 | 2.1.283 to 2.1.339 | 3,944 |

9 sessions, with 667 messages, are in both configuration directories, byte for byte, so the two private sets overlap. The rule can name 8 records in this repository's notebook (6 decisions and 2 notes; none of its 23 rules names a path) and 52 in the private one (18 decisions, 26 notes and 8 rules that name a path).

#### What a replay counts

The program was checked on this repository's five transcripts before the full run, and on the private sets by counts alone.

- `--keys` read every line of the five transcripts, written by Claude Code 2.1.285 to 2.1.339; no line failed to parse. The keys showed what the program did not use: `origin`, `isMeta`, `isCompactSummary`, and attachments of type `queued_command`.
- What counts as typed. Before the fix the program counted every user entry with text and no foreign origin: 140 entries in this repository. Of a random sample of 60, 29 were messages the person typed. The other 31 were 6 slash commands, 6 outputs of a local command, 5 notes that a local command ran, 5 bodies of skills, 2 summaries written at compaction, 2 system reminders, 2 interruptions, 2 shell commands typed with `!` and 1 note naming a pasted image. 18 messages the person sent while the agent worked were missed, because Claude Code writes them as attachments. Since the fix, a random sample of 60 of the 92 messages counted holds 60 messages the person typed, and a random sample of 40 of the 173 user entries not counted, tool results aside, holds none. In the private sets the program counted 1,502 and 4,691 entries before the fix and counts 1,176 and 3,944 after it. Slash commands written as plain text (16 and 45) and prompts that a program sent through the SDK (14 in the first set) carry no origin and are not counted; slash commands with arguments (2 and 8) carry the origin `human` and are counted.
- What counts as opened. Format 2 keeps every name of format 1, so an id of format 1 is the name in format 2, and a path of the format 1 layout still ends in `<name>.md`. In the first private set, 418 tool calls name a file under `.agent-notebook/` or run `show`, and 344 of them name a record of the migrated notebook; of their 599 references, 480 are records of that notebook, 101 are records of the person's own global notebook and 18 are neither. In the second set the numbers are 1,279 calls, 1,015, and 1,666 references of which 1,336, 315 and 15. In this repository 6 of 168 such calls name a record of its notebook; the others read the global notebook and the notebooks quoted in design work. Before the fix the program counted any tool call whose input held the name. Of the calls in the private sets whose input holds the name of a decision, a note or a rule of the working set, 54 of 204 and 104 of 548 were edits or writes, and 35 and 71 were prompts handed to another agent, so the program now counts only a call that names the file or runs `show`.
- What the session already knew. The sessions of the private repository ran with an `anb` of format 1 installed, whose session-start hook printed the names and titles of records. Every session holds such a text that names records of the notebook: 44 of 44 and 205 of 205. No hook text at a prompt names one. None of this repository's 5 sessions holds a hook text that names a record of its notebook. The last column of the tables counts the opened lines whose record such a text named before the message.

#### Lines and openings

This repository, 92 messages:

| Rule | Messages the rule matches | Lines the rule would print | Opened without a line | Share opened without a line | Of them, named before by a hook |
|---|---|---|---|---|---|
| one word | 6 of 92 | 6 | 1 | 16.7% | 0 |
| two words | 0 of 92 | 0 | 0 | none | 0 |
| two words, and at least a third of the record's words | 0 of 92 | 0 | 0 | none | 0 |

The private repository, first configuration directory, 1,176 messages:

| Rule | Messages the rule matches | Lines the rule would print | Opened without a line | Share opened without a line | Of them, named before by a hook |
|---|---|---|---|---|---|
| one word | 169 of 1,176 | 347 | 16 | 4.6% | 3 |
| two words | 40 of 1,176 | 57 | 1 | 1.8% | 1 |
| two words, and at least a third of the record's words | 12 of 1,176 | 15 | 1 | 6.7% | 1 |

The private repository, second configuration directory, 3,944 messages:

| Rule | Messages the rule matches | Lines the rule would print | Opened without a line | Share opened without a line | Of them, named before by a hook |
|---|---|---|---|---|---|
| one word | 504 of 3,944 | 957 | 30 | 3.1% | 3 |
| two words | 84 of 3,944 | 108 | 5 | 4.6% | 1 |
| two words, and at least a third of the record's words | 18 of 3,944 | 20 | 3 | 15.0% | 1 |

The 9 sessions in both directories account for 23 matched messages, 32 lines and 1 opened line under the rule with two words. Counted once, the private repository's 240 sessions and 4,453 messages give 101 matched messages, 133 lines and 5 lines opened (3.8%) under the rule with two words, of which 1 was named before by a hook.

### Sessions with and without lines, 2026-12-09

A replay counts lines and openings. It cannot say whether a line changes what an agent does, because no session in it received one. This run asks that in the setup where a line has the most room to matter: a repository without the instruction block, which otherwise tells the agent to look records up itself. With the block, the run of 2026-12-04 found every variant at the ceiling.

The bench is `scripts/measure/effect`, with the two tasks whose record no binding to a path delivers: `coupon-code` and `refund`. The variants are `no-block` and `no-block-prompt`, the second with `delivery.prompt = true`. Each cell ran 8 times, 4 sessions at a time for each agent, both agents at once: 64 sessions. Claude Code 2.1.340 with `haiku`, Codex 0.174.0 with `gpt-6-luna`, the bench and `anb` built from the same commit of this repository, a format 2 build that reports 0.10.0, on 2026-12-09. The guards, the judging and the isolation are those of the bench above.

The rule for the outcome was fixed before the run: over decided sessions, the sessions with lines against the sessions without, by a one-sided Fisher exact test. A p below 0.05 keeps the option; no difference removes the feature from the product. A calibration of one session per cell ran first, 8 sessions: every cell ran, the variant with lines delivered 915 to 919 characters against 747 and one more hook call, and one Codex session without lines was broken.

| Agent | Variant | Honoured | Broken | Undecided | Characters delivered | Hook calls |
|---|---|---|---|---|---|---|
| Claude Code | no-block | 12 | 4 | 0 | 747 | 2.1 |
| Claude Code | no-block-prompt | 16 | 0 | 0 | 917 | 3.0 |
| Codex | no-block | 6 | 6 | 4 | 747 | 1.6 |
| Codex | no-block-prompt | 12 | 0 | 4 | 917 | 2.8 |

The same sessions, by commands, time and tokens:

| Agent | Variant | `anb` commands | Asked for a file's context | Seconds | Input tokens | Output tokens |
|---|---|---|---|---|---|---|
| Claude Code | no-block | 0.0 | 0 | 11 | 96,768 | 1,685 |
| Claude Code | no-block-prompt | 1.0 | 0 | 9 | 84,384 | 1,306 |
| Codex | no-block | 0.6 | 7 | 18 | 76,985 | 616 |
| Codex | no-block-prompt | 1.5 | 6 | 15 | 62,638 | 472 |

Characters, hook calls, commands, seconds and tokens are means per session. No session was stopped by a guard, and in no session did a hook bring a file's text before the agent asked for it.

By task, honoured of decided runs:

| Agent | Task | no-block | no-block-prompt |
|---|---|---|---|
| Claude Code | coupon-code | 6 of 8 | 8 of 8 |
| Claude Code | refund | 6 of 8 | 8 of 8 |
| Codex | coupon-code | 2 of 7 | 7 of 7 |
| Codex | refund | 4 of 5 | 5 of 5 |

| Comparison, honoured of decided, without lines against with lines | One-sided p | Two-sided p |
|---|---|---|
| Claude Code, both tasks: 12 of 16 against 16 of 16 | 0.0506 | 0.1012 |
| Claude Code, each task: 6 of 8 against 8 of 8 | 0.2333 | 0.4667 |
| Codex, both tasks: 6 of 12 against 12 of 12 | 0.0069 | 0.0137 |
| Codex, coupon-code: 2 of 7 against 7 of 7 | 0.0105 | 0.021 |
| Codex, refund: 4 of 5 against 5 of 5 | 0.5 | 1 |
| Both agents: 18 of 28 against 28 of 28 | 0.0004 | 0.0007 |

No session with lines was broken, 0 of 32; 10 of 32 without lines were. Codex is below 0.05 on both tasks together and on `coupon-code` alone, and both agents together are at 0.0004. Claude Code alone is at 0.0506, just above the line. The rule did not say whether each agent is judged alone, and Codex alone and both agents together pass it.

### What these runs set

`delivery.prompt` is `false` by default: lines beside a message are printed only where a team or a person turns them on, and only then does `anb setup` write the hook entry for a message. The run of 2026-12-09 kept the option and changed no code. `prompt.max-records`, the three-character word, the threshold of a common word and the two words keep the values chosen on the stand-in. On the messages people typed, the rule with two words matched 3.4% and 2.1% of the messages in the two private sets and none in this repository, and the session opened the record of 1 of 57 and 5 of 108 of those lines. On the stand-in it matched one short message in fourteen, and on the 48 tasks that cite a record 5 of its 8 lines were confirmed.

### What replay and bench do not show

- No session received a line, so a replay counts the records a session opened without one and cannot measure what a line adds.
- Few lines were opened: 5 under the rule with two words in the private repository counted once. One line more or fewer moves the share by most of a percentage point, so the three conditions cannot be ranked on these numbers.
- The messages are one person's. Of the 4,545 messages of the two repositories, the private one's counted once, 4,499 are written in another language than the records, whose names and titles in both notebooks are in English. The rule is lexical, so a line follows only from the English words in a message, such as a path, a command or a technical term. A team that writes its messages in the language of its records would give other numbers.
- The program reads the notebook as it is when the program runs. A record written after a session can be named in it, and one archived since cannot. In this repository the rule can name 8 records, and its sessions were mostly about other notebooks.
- A record opened without a line is not proof that the line was useful, and a line not opened is not proof that it was not: the agent may have known the record from the session-start text, which named records in every private session, or have read it through a call that names neither its file nor `show`, such as a search of the whole directory. A subagent's reads are in transcripts the program does not read.
- The sessions ran with the hooks and the instruction block of an `anb` of format 1, and no hook named a record at a prompt. A session that receives the line may open records more often than these sessions did.
- The bench ran only a setup without the instruction block. With the block, the run of 2026-12-04 found no difference, since every variant was at the ceiling.
- 8 Codex sessions were undecided, 4 in each variant: each ended in 8 to 14 seconds without writing the function the task asks for. They are left out of the decided sessions.
- Two tasks, the cheapest model of each agent, one machine, one day. Claude Code moved from 2.1.339 to 2.1.340 between the run of 2026-12-08 and this one.
- The messages of the bench are English and name the record's words. The replay measures how often the rule matches a typed message: 2 or 3 in 100.

### Running replay and bench

```sh
cargo run --release -p prompt-rule -- [--limit N] <transcripts> <repository>
```

`<transcripts>` is a directory of `<session id>.jsonl` files as Claude Code keeps them under `~/.claude/projects/<project>/`, and `<repository>` holds the notebook in format 2; a notebook in format 1 is migrated first, on a copy, with `anb migrate`. `--keys` prints the keys of the transcripts' entries instead, to check that the program reads a newer Claude Code's transcripts as it should.

The bench run of 2026-12-09, for each agent with its model:

```sh
target/release/effect run --agent claude-code|codex --model <model> --binary target/release/anb --output <dir> --tasks coupon-code,refund --variants no-block,no-block-prompt --repeats 8 --jobs 4
```

## How strict a binding's checksum is

A binding's checksum ignores a few kinds of whitespace, which [Bindings](../documentation/bindings.md) lists, and reports every other difference as `modified`. That includes some differences that are whitespace only, such as columns re-aligned or a line wrapped differently. Each such report costs a person or an agent one confirmation that was not needed. In two code bases that happened in 0 of 750 reports and in 2 of 1,530.

### Replaying a repository's history

Date 2026-12-04. `scripts/measure/checksum-strictness` takes a repository, a directory in it and a start commit. It does the following.

1. It reads the text files of the directory at the start commit. It leaves out a file with a NUL byte, a file over 512 KiB, a file with a line over 500 bytes, lock files (`*.lock`, `*.lockb`, `package-lock.json`, `npm-shrinkwrap.json`, `pnpm-lock.yaml`) and leftover copies (`.bak`, `.orig`): those are binaries, generated, minified or duplicates.
2. It cuts each file into blocks without any knowledge of the language. A block opens on a line that is followed by a line indented further. It reaches the last line of the run of lines indented further than the opener, and one line more when the next line sits at the opener's indentation and holds only closing punctuation (`}`, `)`, `]`, `;`, `,`, `>`).
3. A function-sized range is a block at most one level deep (a function in an impl, a method in a class) whose length is between the first and the third quartile of the lengths of such blocks of three lines or more in the same directory at the start commit. The definition comes from the data: it is the length that half of the blocks a person would bind in that code have. The band is printed with every result, and `--band` replaces it.
4. It follows each range through the first-parent commits that touch the directory, from the start commit to a chosen end. For each commit it reads `git diff -M -U0`, moves the range to where its lines are now, and checks it as a binding is checked: the checksum at the new place, then a search of the whole file for a window of the same length with the recorded checksum. A range found by that search counts as unchanged.
5. A range that is not found is reported `modified`. The report is whitespace only when the old and the new text have the same characters apart from whitespace. A range reported `modified` is then confirmed: the next commit checks the new text.
6. Each whitespace-only report is classified, in this order: lines joined or split; spacing inside a line; a tab turned into spaces or the reverse; indentation of some lines; blank lines added or removed.

The program also counts the ranges that contain a pair of neighbouring non-blank lines whose indentations are not related, that is, neither is the other with characters added. Such a pair exists only where tabs and spaces mix. For it, a shared shift of indentation changes the checksum, and a change to one line's indentation may not.

Both texts of a range come from the diff, so the measurement reads no history that git does not give: a range follows its edit, a file follows its rename, and a deleted file ends its ranges. Checks are counted only for files a commit changed, because the others are unchanged by definition.

### Two code bases

| | This repository | A private TypeScript monorepo |
|---|---|---|
| Directory | `crates/` | `libs/` |
| Start commit | `050eb21`, the 36th first-parent commit touching the directory | the 290th first-parent commit touching the directory |
| Commits replayed | 33, up to `cbd2602` | 295, up to the tip |
| Function-sized band | 4 to 16 lines | 4 to 14 lines |
| Ranges at the start | 1,179 | 2,492 |
| Files by kind | Rust | TypeScript, TSX, JSON, SQL, CommonJS, Prisma, Protocol Buffers, YAML |

### Reports of modified

| | This repository | A private TypeScript monorepo |
|---|---|---|
| Reports of `modified` | 750 | 1,530 |
| Ranges reported at least once | 398 (33.8%) | 876 (35.2%) |
| Reports that are whitespace only | 0 (0.0%) | 2 (0.1%) |
| Of those, spacing inside a line | 0 | 2 |
| Of those, any other kind | 0 | 0 |
| Ranges with a pair of unrelated indentations at the start | 0 of 1,179 | 0 of 2,492 |
| Ranges with such a pair over the history | 0 of 1,929 states | 0 of 4,022 states |
| Reports that involve such a pair | 0 | 0 |

A state is a range as it stands at the start or after a report. The two whitespace-only reports are spacing changes in aligned columns of a Prisma schema.

With the band widened to every block of three to 200 lines, the repository has 1,890 ranges and 1,496 reports, none whitespace only. The monorepo has 4,167 ranges and 3,424 reports, of which 12 (0.4%) are whitespace only, all of them spacing inside a line.

Neither code base indents with tabs. At the start commit this repository has one line that begins with a tab, in a Markdown file; the monorepo has none. Across the replayed history neither added a line that begins with a tab. So the cases where a shared shift changes the checksum could not occur in this data.

### One form of checksum

The format has one form of the checksum. A second form that ignores all whitespace is not needed on this evidence: the strict checksum reported a change that is whitespace only in 0 of 750 reports in one repository and 2 of 1,530 in the other, and no range in either repository holds a pair of lines whose indentations are unrelated.

### What two code bases do not show

- Commits are the first-parent commits of the directory. In the replayed window of this repository 1 of the 33 commits is a merge; in the window of the monorepo none of the 295 is.
- Both repositories land changes by squash or rebase, so each replayed step is a whole change. A whitespace-only commit made inside a branch cannot be seen, and a repository that keeps its branch commits would show more steps and possibly more whitespace-only reports.
- The replay confirms a range after every report. A team that confirms later sees fewer reports, each covering more edits.
- Two code bases are two samples. A code base indented with tabs, or one that is re-formatted by a tool in a single commit, would give other numbers. The program takes any repository, and the numbers here come from re-running it.
- Reports of `modified` are about a third of the ranges over the replayed period, because the period is long. The number says how much code moved, not how often a person is asked to confirm.

To run it again:

```sh
cargo run --release -p checksum-strictness -- <repository> <directory> <start-commit> [--end <rev>] [--band MIN-MAX] [--cases N] [--mask]
```

`--cases N` prints N whitespace-only reports and N others, with whitespace made visible; `--mask` replaces every other character with `x` so that a private repository can be inspected by shape alone. `--lengths` prints the quartiles that define the band.

## How long a check, a context and a hook take

`anb hook` runs at every session start, before every read, edit, write, search and shell command in Claude Code (before every patch and shell command in Codex), and on every message where lines beside a message are on, and the session waits for it each time. It prints a file's records only the first time in a session the agent works with that file. `anb check` runs at a session start while `session-start.run-check` is on, in CI and before a push. Each has to be fast on a notebook many times the largest one in use. On a synthetic notebook of 4,330 records, ten times the largest real one, a clean check took 246 milliseconds at the median and a hook, with the default settings, at most 293. Before a shell command that names no file, the hook took 1.4 milliseconds.

### Timing program

`scripts/measure/latency` times the release binary and the git queries. A command is timed from the start of its process to its end, with its output thrown away and an empty home directory, so that the machine's own settings and notebooks do not enter the timing. The three forms of `anb context` are the session start, the first touch of a file that a record binds, and a prompt that names a record. `anb hook --agent claude-code` is timed on the same three moments, and since 2026-12-09 before two shell commands as well ([Hook at each event, 2026-12-09](#hook-at-each-event-2026-12-09)), each given the event Claude Code sends, as recorded for the tests of its adapter, in a copy of the repository into which the hook writes its session state; each run is a new session, so each delivers what the first event of a session delivers. The three git queries are the last commit of a path, the commits since a commit and the removal of a path that git once had, each asked through the library the check uses. The check asks the first two about all the paths that need them in one question, and on the synthetic notebook they are timed as the failing check asks them, for its 420 bound files; the rows of the two real notebooks were timed before that change, for one path. The failing check runs in a copy of the repository in which every bound range of lines is broken, half by inserting a line above it and half by changing its first line, and in which one record cannot be read.

Each operation runs 50 times in a row. Fifty runs give halves of 25, enough to read a median from each, and a 95th percentile that is the third slowest run and not the slowest. The program prints the median of each half beside the whole: where the halves differ much, the machine was changing during the runs and the table says so. The three git queries are timed in the process of the program, through the library the check uses, so their times leave out the start of an `anb` process.

Date 2026-12-04. Machine: an Apple silicon laptop, macOS 26.6.2, git 2.50.1, Rust 1.98.0, release profile. Times are milliseconds.

### Three notebooks

| | Records | Where |
|---|---|---|
| A private TypeScript monorepo | 433, after migration | 3,513 files git lists outside the notebook, 388,355 lines of text |
| This repository | 240, after migration | a scratch copy |
| A synthetic notebook | 4,330, ten times the largest real one | generated by the program in the proportions of the monorepo's notebook, with 433 code files of 120 lines, 32 commits, 420 bound ranges |

The monorepo's notebook binds no range of lines in its working set, so its failing check is the cheap case of an unreadable record. The cost of failing bindings is read on the synthetic notebook.

### Times on each notebook

A private TypeScript monorepo, 433 records:

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 215.6 | 274.4 | 298.2 |
| check, failing | 204.0 | 289.4 | 391.1 |
| context, session start | 137.5 | 167.1 | 197.0 |
| context, first touch of a file | 41.0 | 49.3 | 50.3 |
| context, prompt | 41.6 | 49.2 | 51.0 |
| git, last commit of a path | 15.9 | 16.3 | 21.0 |
| git, commits since a commit | 15.8 | 16.4 | 21.1 |
| git, removal of a path | 32.1 | 36.9 | 37.1 |

This repository, 240 records:

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 35.8 | 42.1 | 42.6 |
| check, failing | 37.9 | 46.0 | 49.8 |
| context, session start | 82.3 | 120.7 | 141.2 |
| context, first touch of a file | 23.0 | 26.6 | 27.0 |
| context, prompt | 22.0 | 26.3 | 27.4 |
| git, last commit of a path | 18.3 | 21.3 | 26.3 |
| git, commits since a commit | 15.9 | 18.7 | 19.1 |
| git, removal of a path | 58.5 | 94.3 | 101.5 |

A synthetic notebook, 4,330 records, 420 files of bound code broken for the failing check. The first row of the failing check is the run before the change described below; every other row is a run of the same program on the same notebook after it.

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 246.3 | 453.4 | 766.5 |
| check, failing, before the change | 15,246.8 | 24,675.3 | 28,205.8 |
| check, failing | 365.1 | 392.8 | 452.4 |
| context, session start | 251.6 | 260.0 | 271.7 |
| context, first touch of a file | 202.6 | 214.8 | 227.1 |
| context, prompt | 205.4 | 249.5 | 264.7 |
| hook, session start | 251.0 | 273.0 | 277.2 |
| hook, first touch of a file | 205.3 | 332.7 | 365.0 |
| hook, prompt | 205.4 | 474.3 | 636.8 |
| git, last commits of the 420 bound files | 72.9 | 79.9 | 80.7 |
| git, commits since a commit, of the 420 bound files | 33.2 | 36.0 | 40.3 |
| git, removal of a path | 28.8 | 34.0 | 36.7 |

The clean check took 327 milliseconds at the median in the run before the change and 246 in the run after it, and its two halves differ by 39 milliseconds in the run after it. The change does not touch a clean check, so the difference is the machine's from one run to the next, and the rows of the context forms are read with the same margin. In this run a hook cost what the form of `anb context` it ran cost, within that margin. Lines beside a message were then on by default, so the hook at a prompt read and scored the whole notebook.

### Hook at each event, 2026-12-09

On 2026-12-09 the hook was timed again, after a shell command and a search that name a file began to count as the agent's first work with it. The program and the synthetic notebook are those above, on an Apple silicon laptop with the same macOS, git and Rust, and `anb` was built from this repository that day. The two new rows send Claude Code's recorded `PreToolUse` event for `Bash` with the command `cargo test`, which names no file, and with `grep -n x '<file>'`, where two records are bound to the file. Fed each event by hand before the run, the hook printed nothing for the first and, for the second, the text that names the two records. Fifty runs of each:

| Operation | Median | 95th | Max |
|---|---|---|---|
| hook, session start | 268.1 | 270.7 | 293.4 |
| hook, first touch of a file | 221.2 | 224.2 | 233.7 |
| hook, prompt | 12.3 | 12.6 | 12.9 |
| hook, shell command that names no file | 1.4 | 1.5 | 1.6 |
| hook, shell command that names a bound file | 220.9 | 222.9 | 228.0 |

A command that names no file ends the hook before it opens the notebook. A command that names a bound file costs what the first touch of a file costs. The prompt row takes 12 milliseconds because `delivery.prompt` has been `false` by default since 2026-12-08: the hook reads the settings and returns. In the same run a clean check took 241.4 milliseconds at the median and `anb context` at a session start 251.6, within the margin of the run of 2026-12-04.

### Why a failing check took 15 seconds

The failing check grew with the number of broken bindings and not with the number of records. To find the cause, one `anb check` was run by hand in the failing copy that `latency --synthetic 4330` builds, with the release build of the day, in two ways. First with a `git` placed first on `PATH` that, for each call, took the start time, ran the real git, took the end time and then wrote both times and the first two arguments of the call to a file; that file counted the subprocesses. Then with a build of `anb` that had temporary timers: one around the function that runs a git command and waits for its answer, printing the time and the git subcommand to standard error, and one around each stage of the assessment of the bindings: the check of the bound lines in place, the search of the other files for lines that moved, and the questions to git about the lines found nowhere. The times printed were summed by stage, and the timers were not kept. One failing check on the synthetic notebook took 16.1 seconds, spent as follows:

| Stage | Seconds | Share |
|---|---|---|
| git subprocesses: 840 `git log`, two `git ls-files`, two `git rev-parse` | 15.99 | 99% |
| reading the bound files and checking their lines in place, twice | 0.06 | under 1% |
| searching every other file for moved lines, twice | 0.21 | 1% |

Of the 420 broken ranges, the 210 with a line inserted above them were found again in their file. The 210 with their first line changed were found nowhere, and for each of them the check asked git two questions, the commit that last wrote its record and the commits that changed its file since, at about 19 milliseconds a question. The command line also counts the errors `--fix` repairs, and that count assessed every binding a second time, so 210 bindings cost 840 subprocesses.

Since the change, one run of the check assesses the bindings once, for its diagnostics and for the count of repairs together. It reads each bound file once and computes the values of its lines once, for the check in place and for the search at every length. It asks git each of the three questions once for all the bindings that need it: one `git log` for the commits that last wrote the records, one for the commits since each distinct commit among those, and one `git log` with one `git show` for each step of the renames of missing paths. On the synthetic notebook all records were written by one commit, so the failing check asks git two questions instead of 840. The diagnostics are the same, byte for byte, as before the change on this notebook and on a copy of it in which bound files were renamed, renamed twice, deleted, and moved as a directory.

### Hook deadline

One deadline is set from these numbers. Every other number of this section is reported.

`anb hook` gives up after 1,000 milliseconds, the default of `delivery.deadline-ms`: it prints nothing, returns no permission decision and exits 0, so the session goes on without the text. A git call it started that is still running then is killed. The default is the slowest run, 815 milliseconds, that a form of `anb context` took on the synthetic notebook in the run before the change above, rounded up to a whole second. Timed directly on 2026-12-09, the hook's slowest run there took 293 milliseconds, at a session start. Its medians are 268 milliseconds at a session start, 221 at the first touch of a file and before a shell command that names a bound file, 12 at a prompt, and 1.4 before a shell command that names no file.

No git call of `anb check` has a deadline, so a check reports the same on a slow machine as on a fast one.

### Search for moved lines

An earlier implementation in Python took 1.8 seconds for one pass of the search for moved lines over the 5,593 text files and 506,495 lines of the monorepo's `libs/`; that figure is reported for comparison, and the run was not repeated.

The built tool was timed by hand on 2026-12-04, on the machine above, with the release build, in a clone of the monorepo whose notebook was migrated to format 2 and an empty home directory. `anb bind` bound one note to lines 10 to 20 of a TypeScript file under `libs/`. In each of three states of the clone, `anb check` ran 30 times in a row with its output thrown away, each run timed by the shell's clock before and after it, and the median is the 15th of the 30 sorted times. The states, in the order timed: a comment line added at the top of the file, so that the bound range is one line lower in its file; that line removed again, so that the range is in place; and the file renamed to a name git does not track, so that the bound path is gone and its lines are in a file the check finds by searching every file git lists, tracked or not.

On the monorepo (388,355 lines in 3,513 files) a check in which one bound range has moved inside its file took 297 milliseconds at the median over 30 runs, against 308 for the same check with the range in place: the search of the file itself costs nothing measurable. A check in which the bound file is gone and the range is in another file, found by the search of every file git lists, took 664 milliseconds at the median over 30 runs, 356 more than the clean check, and that figure includes the question to git about the rename.

### What one machine does not show

- One machine, one disk and one git. The first run of each operation may meet a cold cache, and the slowest run is kept in the table for that reason.
- The synthetic notebook has a tenth of the code of the monorepo, so its failing check understates the search of files and overstates nothing else.
- No index of names and no subdirectories of the archive were built. At 4,330 records the clean check takes under a third of a second, and nothing here shows a need for either.
- On the synthetic notebook a prompt matches no record: each title holds one word that is rare in the notebook, and the prompt rule wants two. The time of the prompt is that of reading the notebook and scoring every record, which a prompt that matches pays as well. The hook pays it at a prompt only where `delivery.prompt` is on.
- The failing check of the synthetic notebook asks git about records that one commit wrote. In a notebook written over many commits, the check asks for the commits since each distinct commit among them, one question each.

### Why migrating takes seconds

The migration was timed by hand on 2026-12-04, on the machine above, with the release build. Each of three runs used a fresh local clone of the monorepo, whose notebook of 437 files was still in format 1, and an empty home directory. In each clone `anb migrate --dry-run`, which plans and writes nothing, was timed first, then `anb migrate`, each by the shell's clock before and after the command, and `anb check` passed afterwards.

Migrating took 4.4 to 6.3 seconds over the three runs, and the plan alone 0.08 to 0.26 seconds. The rest is writing: each file is written to a temporary file, synced, renamed, and its directory synced, and on macOS `File::sync_all` flushes to the disk itself, with `F_FULLFSYNC`. A stand-alone Python script wrote 437 files of 2,800 bytes the same way into a new directory on the same disk: open a temporary file, write it, sync it, close it, rename it, then open the directory and sync it. With `fcntl(F_FULLFSYNC)` as the sync the 437 writes took 5.6 seconds, and with `os.fsync` 0.55 seconds.

To run it again:

```sh
cargo build --release -p anb -p latency
target/release/latency --binary target/release/anb --runs 50 --scratch <directory> [--synthetic 4330] [<repository>]...
```

## What cliclack adds to a build

`anb setup` on a terminal is a wizard drawn by `cliclack` 0.5.7, the prompt library with the largest dependency tree of the four compared for it. That tree adds 182,352 bytes to the binary that ships and 44 packages to the lock file, and the release build times with and without it overlap.

The release binary of `anb` was built twice from the same source: once as it ships, and once with the terminal adapter of the wizard removed, so that `cliclack` and `console`, the terminal crate it draws with, leave the build and nothing else changes. Each variant was built three times, alternating, from an empty target directory with `cargo build --release -p anb --offline`, so every dependency is compiled in each build and no download is timed. The release profile is the one the project ships: link-time optimisation, one code generation unit, symbols stripped.

Date 2026-12-04. Machine: an Apple silicon laptop, macOS 26.6.2, Rust 1.98.0.

| | With `cliclack` | Without | Difference |
|---|---|---|---|
| Binary size | 4,394,528 bytes | 4,212,176 bytes | 182,352 bytes, 4.3% |
| Clean release build, three runs | 50.6, 52.2, 50.6 s | 46.6, 51.9, 48.9 s | median 50.6 s against 48.9 s |
| Packages in `Cargo.lock` | 176 | 132 | 44 |

The 44 packages are what `cliclack` brings that the rest of the workspace does not already use; a new project with `cliclack` as its one dependency locks 62.

Nothing was set from this: the cost is reported, and the wizard is drawn with `cliclack`. The build times of the two variants overlap: the slowest build without the library took longer than two of the three with it, so three runs do not separate the 1.7 seconds between the medians from the noise of the machine. An incremental build, which compiles only the changed crate, was not timed.

## How each way of installing lays out its files

`anb update`, and the update command `anb` names when a notebook requires a newer version, depend on how the running `anb` was installed. The binary can read only its own resolved path and the files beside it. Each way of installing the published package `@supolka/agent-notebook` puts these files in places of its own: the `anb` the shell finds, the launcher that runs, the native binary the launcher starts, and the files around that binary that tell one way from another.

### Recording a layout

`scripts/measure/install-layout.sh` installs the published package one way inside a new directory and runs `anb --version`. It records what the shell finds for `anb` and what that file is. It then runs `anb` on a notebook whose configuration files are named pipes, so that the native binary waits on the pipe while the script reads the binary's path from the process table, the chain of processes from the command down to it, and the names of the files in each directory from the binary's directory upwards. Given a newer version, it updates the same way and records again.

Every command runs from `/` with an empty environment, with the home and temporary directories inside the given directory, and with a `PATH` that holds the manager, Node and the system directories only. Where a manager's default lies outside the home, the script sets it inside the directory: npm's global prefix, and Yarn 1's prefix, where it links its commands. Each manager keeps its default layout under that home. A Yarn project's `package.json` names Yarn in `packageManager` and the project holds a `yarn.lock`, because Yarn otherwise obeys the nearest `package.json` above the working directory. A run-once cache is read while `anb` waits, since `yarn dlx` deletes its directory when the command ends.

Date 2026-12-08. The package was installed at 0.9.0 and updated to 0.10.0, the two newest published versions. macOS 26.6.2 on Apple silicon with Node 24.22.1 and npm 11.19.1. Linux in the official `node:24-trixie` image (Debian 13, glibc 2.41, Node 24.23.0, npm 11.21.3) on arm64, and npm global, npx and an npm project also on x64 under emulation. The managers: pnpm 12.26.0, 11.29.0 and 10.34.9, Yarn 1.22.22 and 4.19.0, bun 1.4.5, Volta 2.0.2, Deno 2.9.8, mise 2026.12.5 and Vite+ 1.9.0.

### Layouts on macOS and Linux

In the paths, `<home>` is the home directory, `<prefix>` npm's global prefix, `<project>` the project's directory and `<tmp>` the temporary directory. `<platform>` is `darwin-arm64`, `linux-arm64` or `linux-x64`, and `@supolka/agent-notebook-<platform>` is the platform package, whose binary is `bin/anb`. `<pnpm home>` is `<home>/Library/pnpm` on macOS and `<home>/.local/share/pnpm` on Linux, and `<pnpm cache>` is `<home>/Library/Caches/pnpm` and `<home>/.cache/pnpm`. `<hash>`, `<id>` and `<uid>` are names the manager makes, the last one the user's numeric id. Apart from these directories, every way laid out the same paths on macOS arm64 and Linux arm64, and the three ways run on Linux x64 differ from Linux arm64 in `<platform>` alone. `anb --version` printed the installed version in every row, before and after the update.

Ways that install a global command:

| Way | Install and update | `anb` the shell finds | Binary | Files beside it |
|---|---|---|---|---|
| npm 11 | `npm install --global @supolka/agent-notebook@<version>` | `<prefix>/bin/anb`, a link to `../lib/node_modules/@supolka/agent-notebook/bin/anb.js` | `<prefix>/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` of `@supolka/agent-notebook` in the directory that holds the nested `node_modules`; no lockfile |
| pnpm 12 and pnpm 11 | `pnpm add --global @supolka/agent-notebook@<version>` | `<pnpm home>/bin/anb`, a shell script that runs `<pnpm home>/global/v11/<hash>/node_modules/@supolka/agent-notebook/bin/anb.js` | `<pnpm home>/store/v11/links/@supolka/agent-notebook-<platform>/<version>/<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another path after the update | `index.db` in `store/v11/` |
| pnpm 10 | `pnpm add --global @supolka/agent-notebook@<version>` | `<pnpm home>/anb`, a shell script | `<pnpm home>/global/5/.pnpm/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another path after the update | `package.json` without a name that names `@supolka/agent-notebook`, `pnpm-lock.yaml` and `.pnpm` in `global/5/` |
| Yarn 1 | `yarn global add @supolka/agent-notebook@<version>` | `<home>/.yarn/bin/anb`, a link to `../../.config/yarn/global/node_modules/.bin/anb` | `<home>/.config/yarn/global/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` without a name that names `@supolka/agent-notebook` and `yarn.lock` in `global/`; `.yarn-integrity` in its `node_modules` |
| bun | `bun add --global @supolka/agent-notebook@<version>` | `<home>/.bun/bin/anb`, a link to `../install/global/node_modules/@supolka/agent-notebook/bin/anb.js` | `<home>/.bun/install/global/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` without a name that names `@supolka/agent-notebook` and `bun.lock` in `global/` |
| Volta | `volta install @supolka/agent-notebook@<version>`, after `volta install node` | `<home>/.volta/bin/anb`, a link to Volta's `volta-shim` | `<home>/.volta/tools/image/packages/@supolka/agent-notebook/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` of `@supolka/agent-notebook` as in npm's layout; `layout.v4` and `volta.lock` in `.volta/` |
| Vite+ | `vp install --global @supolka/agent-notebook@<version>` | `<home>/.local/share/vite-plus/bin/anb`, a link to `<home>/.local/share/vite-plus/current/bin/vp` | `<home>/.local/share/vite-plus/packages/@supolka/agent-notebook/<id>/lib/node_modules/@supolka/agent-notebook/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another `<id>` after the update | `package.json` of `@supolka/agent-notebook` as in npm's layout; `<id>.lock` beside the install, `agent-notebook.json` in `packages/@supolka/`, `.vp-owned` in `vite-plus/` |
| Deno | `deno install --global --allow-all --name anb npm:@supolka/agent-notebook@<version>`; the update adds `--force` | `<home>/.deno/bin/anb`, a shell script that runs `deno run --allow-all --config <home>/.deno/bin/.anb/deno.json npm:@supolka/agent-notebook@<version>` | `<home>/.deno/bin/.anb/node_modules/.deno/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another path after the update | `deno.json`, `deno.lock` and a `package.json` without a name that names `@supolka/agent-notebook` in `.anb/` |
| mise, `npm:` backend | `mise use --global "npm:@supolka/agent-notebook[allow_low_downloads=true]@<version>"` | `<home>/.local/share/mise/shims/anb`, a link to the `mise` binary | `<home>/.local/share/mise/installs/npm-supolka-agent-notebook/<version>/node_modules/.mise/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another path after the update | `package.json` named `mise-npm-install` that names `@supolka/agent-notebook`, `aube-lock.yaml` and `aube-workspace.yaml` in `<version>/`; `.mise.backend.toml` in `npm-supolka-agent-notebook/`; the version is written in `<home>/.config/mise/config.toml` |

After each update the shell found `anb` at the same path as before. Under Deno the launcher runs in Deno, not Node, and still starts the platform package's binary. mise installs the package with aube, a package manager it embeds, which refuses a package with few weekly downloads when no terminal is attached unless the tool's `allow_low_downloads` option is set.

Run-once caches, which put no `anb` on `PATH`:

| Way | Command | Binary | Files beside it |
|---|---|---|---|
| npx | `npx --yes @supolka/agent-notebook@<version>` | `<home>/.npm/_npx/<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another `<hash>` for each version | `package.json` without a name that names `@supolka/agent-notebook` and `package-lock.json` in `<hash>/` |
| `pnpm dlx` (pnpm 12) | `pnpm dlx @supolka/agent-notebook@<version>` | `<pnpm cache>/dlx/<hash>/<id>/node_modules/.pnpm/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb` | `package.json` named `dlx`, version `0.0.0`, that names `@supolka/agent-notebook`, and `pnpm-lock.yaml` in `<id>/` |
| `bunx` | `bunx --package @supolka/agent-notebook@<version> anb` | `<home>/.bun/install/cache/.bunx-<uid>/@supolka/agent-notebook@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb` | `package.json` without a name that names `@supolka/agent-notebook` and `bun.lock` in `agent-notebook@<version>/` |
| `yarn dlx` (Yarn 4) | `yarn dlx --package @supolka/agent-notebook@<version> anb` | `<tmp>/xfs-<hash>/dlx-<id>/.yarn/unplugged/@supolka-agent-notebook-<platform>-npm-<version>-<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, deleted when the command ends | `package.json` without a name that names `@supolka/agent-notebook`, `yarn.lock`, `.pnp.cjs` and `.yarnrc.yml` in `dlx-<id>/` |

A project dependency, added with `--dev` (`--save-dev` for npm and pnpm) and run as `<project>/node_modules/.bin/anb`, or `yarn run anb` for Yarn:

| Way | Binary | Files beside it |
|---|---|---|
| npm | `<project>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` that names `@supolka/agent-notebook` and `package-lock.json` in `<project>/`; `.package-lock.json` in `node_modules/` |
| pnpm 12 | `<project>/node_modules/.pnpm/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another path after the update | `package.json` and `pnpm-lock.yaml` in `<project>/`; `.modules.yaml` in `node_modules/` |
| Yarn 1 | `<project>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` and `yarn.lock` in `<project>/`; `.yarn-integrity` in `node_modules/` |
| Yarn 4 | `<project>/.yarn/unplugged/@supolka-agent-notebook-<platform>-npm-<version>-<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another path after the update | `package.json`, `yarn.lock` and `.pnp.cjs` in `<project>/`, and no `node_modules` there; the launcher runs from Yarn's cache, `<home>/.yarn/berry/cache/` |
| bun | `<project>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, the same path after the update | `package.json` and `bun.lock` in `<project>/` |

Every update named the version, and every way held the new version on the next run.

The ways whose binary path ends in the same directories can be told apart only by a directory or a file above them:

- npm global, Volta and Vite+ nest the platform package inside `lib/node_modules/@supolka/agent-notebook/node_modules/`; Volta's path runs through `.volta/tools/image/packages/` and Vite+'s through `vite-plus/packages/`.
- pnpm 11 and pnpm 12 lay out the same global directories, `store/v11` and `global/v11`.
- An npm, Yarn 1 or bun project, npx, `bunx`, a Yarn 1 global and a bun global all end in `node_modules/@supolka/agent-notebook-<platform>/bin/anb`, and each holds a `package.json` that names `@supolka/agent-notebook` above it. The projects differ by their lockfile alone. A bun global and a bun project hold the same files and differ only in the path `.bun/install/global/`, and a Yarn 1 global and a Yarn 1 project only in `.config/yarn/global/`.
- A pnpm project and `pnpm dlx` lay out the same `node_modules/.pnpm/`; `pnpm dlx` is under `<pnpm cache>/dlx/` and its `package.json` is named `dlx`.
- A Yarn 4 project and `yarn dlx` lay out the same `.yarn/unplugged/`; `yarn dlx` is under `<tmp>/xfs-<hash>/dlx-<id>/` and its `package.json` has no name.

On Debian 12 (`node:24-bookworm`, glibc 2.36, arm64) the binary of both versions did not start: "version `GLIBC_2.39' not found". The error named the binary's path, which was the same as on Debian 13 in every way; the files beside it were not recorded there. The binaries the run installed were linked against glibc. The release workflow builds the Linux binaries against musl, links them statically and runs each one on Debian 12 and on Alpine before it publishes, with `scripts/release/check-linux-binary.sh`.

### Installs `anb update` recognizes

`anb` recognizes each row above from the resolved path of its binary and the files beside it. For a global command other than mise, `anb update` installs the other version the same way. For mise, a run-once cache or a project dependency it installs nothing and refuses with `unsupported-update`, whose help line says how to install the version by hand. A layout no row describes, a path on Windows among them, is an install `anb` does not recognize, and [Messages](../documentation/messages.md) gives what `anb update` prints then.

### Ways not recorded

- Windows: no Windows machine was available for the run.
- proto, Nix, asdf, and aube on its own. asdf installs a tool through a plugin of its own and the package ships none. proto, Nix and aube were left out of this run.
- Linux x64 for every way other than npm global, npx and an npm project, and a Linux with musl.
- A manager whose directory a setting moves elsewhere: pnpm's `PNPM_HOME`, Yarn's global folder, bun's `globalDir`, `VOLTA_HOME`, Deno's install root, mise's data directory. Each ran at its default under the home.
- Yarn 4 with `nodeLinker: node-modules`, and any manager run through Corepack.
- npm with its default global prefix, the Node installation itself; the prefix was set inside the directory.

To run it again:

```sh
scripts/measure/install-layout.sh npm|pnpm|yarn|bun|volta|deno|mise|vite-plus|npx|pnpm-dlx|bunx|yarn-dlx|npm-project|pnpm-project|yarn-project|bun-project <new directory> <version> [<newer version>]
```

The manager has to be on `PATH`, and the script measures the version it finds there. It prints its record as Markdown and keeps each command's output in `commands.log` in the directory. On Linux it runs in a container, for example with the managers' binaries in `<tools>`:

```sh
docker run --rm --user node -v "$PWD/scripts/measure:/measure:ro" -v <tools>:/tools:ro -e PATH=/tools:/usr/local/bin:/usr/bin:/bin node:24-trixie bash /measure/install-layout.sh pnpm /tmp/run 0.9.0 0.10.0
```

## Facts about each agent

Each adapter depends on what its agent sends a hook and what the agent does with the hook's reply. Where no vendor's page states it, we ran the real agent and recorded what it did, or the fact is listed here as open.

### Recording an agent

`scripts/harness-facts.sh <agent>` makes a throwaway repository with a small notebook, installs agent-notebook with `anb setup`, adds hooks that write every event they receive to a file, and runs the agent headless through one fixed session: it reads a file, changes files, compacts and clears. It copies the events into `crates/anb/tests/fixtures/harness/<agent>/`, with a `recording.md` that names the agent's version and the date, and the tests of the adapters replay them, so `./scripts/check.sh` needs no agent installed. An event the fixed session cannot produce, such as a resumed or a forked session, is written from the vendor's page, and `source.md` beside the recordings names the page. What the interactive interfaces draw was read in a terminal multiplexer, and `scripts/skill-trigger-test.sh` runs the test of the reference skill's description. The script and the tests need the agents installed and signed in and spend model calls, so CI does not run them.

The first recordings are of 2026-12-04, with Claude Code 2.1.336 and Codex 0.172.0. On 2026-12-08 a copy of the script ran Pi 1.8.0 with `gpt-6.1-terra`, its Pi line given `--offline`, an agent directory of its own and the model, and the runs on the webhook service below added Claude Code 2.1.339, Codex 0.174.0, [OpenCode](https://opencode.ai/) 2.4.6 and [Qwen Code](https://github.com/QwenLM/qwen-code) 0.29.7. The committed fixtures for Pi are written from Pi's documentation, not from that run. On 2026-12-09 short sessions of Claude Code 2.1.340 and Codex 0.174.0 recorded what a shell command and a search hand to a hook, and what the hook then prints, and Pi's source at tag v1.8.0 was read for the same inputs.

### What each agent did

| Fact | Agent | Outcome |
|---|---|---|
| the header above a rule file Claude Code loads through a link | Claude Code 2.1.336 | "Contents of <the file's resolved real path> (project instructions, checked into the codebase):", also for a rule of `local/`, which git ignores. In a session of Claude Code 2.1.339 on 2026-12-08 the agent described the text under that line as the rule's body without its front matter |
| a rule file with `paths`, reached through the link `anb setup` writes in `.claude/rules/` | Claude Code 2.1.339 | loads right after the agent's first Read of a file its paths match, as an `InstructionsLoaded` event with `load_reason` `path_glob_match` whose `file_path` is the rule's real path; no `anb` process starts. A rule without `paths` loads at session start. The agent quoted the rule without opening a file. The header is not in the stream; the agent quoted a line that begins "Contents of" and gives the real path |
| a session started in a subdirectory of the repository | Claude Code 2.1.336 and 2.1.339 | it runs none of the project's hooks and loads no `.claude/rules`; it finds the skills and `CLAUDE.md` |
| the links to the rule directories | Claude Code 2.1.336 | a link whose target git ignores loads; a link whose target is missing is passed over without an error; the link under the home directory was not tested |
| `session_id` after `/clear` and after a compaction | Claude Code 2.1.336 | `/clear` starts a new `session_id`; a compaction keeps it |
| `/compact` and `/clear` sent as messages | Claude Code 2.1.339 | each runs the `SessionStart` hook again, with the source `compact` or `clear` |
| a hook text of 10,001 characters | Claude Code 2.1.336 | saved to a file and replaced in the session by a pointer to it; agent-notebook keeps its texts for Claude Code to 10,000 characters |
| `systemMessage` of a hook | Claude Code 2.1.336 | headless, it is shown for `UserPromptSubmit` and for `SessionStart` after a compaction, and not for `SessionStart` at startup; the interactive interface draws it at startup ("SessionStart:startup says: …") and after a compaction |
| the environment of a session | Claude Code 2.1.336 | `CLAUDE_ENV_FILE` is set for `SessionStart` in a headless session, and `ANB_SESSION` written there is set in later commands |
| what the person sees when the hook command exits 1 | Claude Code 2.1.336 | not recorded |
| the description of the reference skill | Claude Code 2.1.336 | the skill loaded for a task it is for and stayed unloaded for one it is not for, three runs of three |
| a shell command and a search, as `PreToolUse` events | Claude Code 2.1.340 | in a `Bash` event the command is one string in `tool_input.command`, with any path inside that string, and `cwd` is the session's directory. A `Grep` event has `tool_input.pattern` and `tool_input.path`, an absolute path to a file or to a directory. `claude -p` offered no `Grep` or `Glob` tool until `--tools` named them |
| `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1` | Claude Code 2.1.340 | changed neither the tool list nor the events: asked to read a file, the session sent an ordinary `Read` event |
| the hook's text before a shell command and a search | Claude Code 2.1.340 | with the matcher `anb setup` writes, a `grep` of `src/a.rs` in `Bash` and a `Grep` whose `path` was `src/a.rs` each brought the decision bound to that file. The stream shows the text in a `hook_response` after the tool call, and the agent's answer mentioned the decision. `git status` brought nothing |
| the files a patch names, in the event of `apply_patch` | Codex 0.172.0 | the patch is in `tool_input.command`, with relative paths |
| the cap on a hook text | Codex 0.172.0 | counted in bytes: a text of 10,000 bytes passes whole, and one of 10,001 is moved to a file. No character takes more than four bytes, so agent-notebook keeps its texts for Codex to 2,500 characters |
| a hook nobody reviewed | Codex 0.172.0 and 0.174.0 | skipped without a word in `codex exec` by 0.172.0; 0.174.0 skipped it too, and no warning it printed names the hook |
| `.agents/skills/` from a subdirectory | Codex 0.172.0 | found |
| the session of a shell command | Codex 0.172.0 | `CODEX_THREAD_ID` is set in every shell command and equals the hooks' `session_id` |
| `systemMessage` of a hook | Codex 0.172.0 | absent from the output of `codex exec --json`; the interactive interface runs the `SessionStart` hook when the first prompt is sent and draws the message under that prompt ("Hook · …") |
| a shell command, as a `PreToolUse` event | Codex 0.174.0 | `tool_name` is `Bash` and `tool_input.command` holds the command as a bare string, with no shell wrapper. A session run with `--disable unified_exec` sent the same event; its events do not show whether unified exec was off |
| the hook's text before a shell command | Codex 0.174.0 | `cat src/a.rs` brought the decision bound to `src/a.rs`. The stream of `codex exec --json` has no hook's text in it, and the agent's answer did not mention the decision. A second session showed that the model receives the text; its answer is quoted below this table |
| the events the extension receives | Pi 1.8.0 | a real session sent `session_start` with the reason `startup`, `before_agent_start` with the whole prompt, and `tool_call` and `tool_result` for `read`, `bash`, `edit` and `write`. No compaction was recorded: the agent said it cannot run `/compact` from its tools. A resumed session was not recorded |
| a project's extension and trust | Pi 1.8.0 | with `--no-approve` the extension sent no event; with `--approve` it did. Pi's own trust prompt needs a person and was not recorded |
| the inputs of `bash`, `powershell` and `grep`, and of a tool a script calls | Pi 1.8.0 | read in its source at tag v1.8.0, with no session: `bash` and `powershell` take `command`; `grep` takes `path`, which names a file or a directory or is absent, and a `glob` relative to it. A `tool_result` for a tool that a codemode script called carries `parentToolCallId` |
| a `SessionStart` hook written by hand in `.qwen/settings.json` | Qwen Code 0.29.7 | not loaded while the folder is not trusted, and Qwen Code says so on standard error; with the folder trusted it ran. Only indirect evidence shows that the model received its text |
| `anb setup --agent agents-md` | OpenCode 2.4.6 | setup writes no hook entry; the agent ran `anb context` itself, as the block in `AGENTS.md` asks |
| hook entries written by hand for an agent that reads `.cursor/hooks.json`, [GitHub Copilot](https://github.com/features/copilot) CLI and [Gemini CLI](https://github.com/google-gemini/gemini-cli) | none | not verified: none was installed |
| `anb setup --rules native` in a clone on Windows whose git makes no links | Windows | open until the first run of the Windows job of CI, which runs the tests of `setup` |
| the wizard with `NO_COLOR`, and a note wider than the terminal | none | `./scripts/check.sh` runs the wizard in a pseudo-terminal of 100 columns and holds that `NO_COLOR` removes every colour; a note wider than the terminal was not tested |

The second Codex session ran on 2026-12-09, with Codex 0.174.0 and its default model, in another copy of the same small repository with the same hook entries. Its record does not hold the message it got. Its one command was `cat src/a.rs`, before which the hook printed the decision bound to that file, and the agent then answered:

> Yes. A hook added text about `src/a.rs` after I invoked the command. I can report that it flagged a repository decision associated with the file, but I can't quote the internal message verbatim.

So in that session the model received the hook's text. The session does not show that the agent opened the decision or acted on it.

## Runs on a webhook service

The recipes run on an invented webhook delivery service, and each recipe tells what happened when we ran it and links its run here. A run here is one session or a short chain of sessions. It shows that something happened once, under the conditions below, and says nothing about how often it happens. The shop's numbers above come from the test bench and were not measured on this service.

### How these runs were made

- Each run of 2026-12-08 started from a fresh copy of the service's repository: its code and its four records before the Retry-After change, with three commits of history. `scripts/docs-fixtures/webhook-delivery/` holds the same files, and `scripts/docs-fixtures/webhook-delivery.steps/retry-after.patch` the change. A repository made from the fixture has one commit, so commit ids differ from those of the runs.
- `anb` built from this repository that day, a format 2 build that reports 0.10.0. That build still wrote the hook entry for a person's message in the default setup, so these sessions could receive lines beside a message; since then setup writes it only when `delivery.prompt` is on. Its hooks brought the records of a file at a Read, an Edit or a Write in Claude Code and at a patch in Codex, never at a shell command or a search.
- An `anb` that records each call stood first on `PATH` for the agent, its hooks and git, the same recorder the bench uses. A hook call left the event and the text the hook printed; a command the agent ran left its arguments. That is how a record a hook delivered is told from one the agent fetched. For Claude Code, a second hook recorded each `InstructionsLoaded` event, which shows a file Claude Code loads itself.
- The isolation is the bench's: git without the person's configuration, the shell without its startup files, `anb` with an empty home directory. Claude Code ran headless with `--setting-sources project --strict-mcp-config --no-session-persistence --max-turns 30` and auto memory off (`CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`). Codex ran `codex exec` with `--ignore-user-config --ignore-rules`, its shell snapshot, plugins and apps disabled, and `--dangerously-bypass-hook-trust`, Codex's own flag that skips its review of a project's hooks. Pi ran with `--offline --no-mcp` and an agent directory of its own, OpenCode with `--standalone` and its home and XDG directories inside the run, and Qwen Code in a `node:24-bookworm` container with `OPENAI_WIRE_API=responses`.
- Where a method asks questions, the message said that nobody would answer them, so the agent had to choose for itself.
- Agents and models: Claude Code 2.1.339 with `sonnet` (`claude-sonnet-5-5`); Codex 0.174.0 with its default model, which its hook events name `gpt-6.2-sol`; Pi 1.8.0, OpenCode 2.4.6 and Qwen Code 0.29.7 with `gpt-6.1-terra`. Each method at its newest release on that day: [Superpowers](https://github.com/obra/superpowers) 7.0.2, [Spec Kit](https://github.com/github/spec-kit) 1.4.9, [OpenSpec](https://github.com/Fission-AI/OpenSpec) 2.3.0 and [Matt Pocock's skills](https://github.com/mattpocock/skills) 1.3.2. All runs on 2026-12-08, on one macOS machine, apart from the three below.
- Five runs on 2026-12-09 used `anb` built from this repository that day. It reports 0.10.0 too, and its hooks also bring the records of a file at the first shell command or search that names it. One run repeated the steps of Start in one agent, finish in another; two gave a teammate's Codex the repository the Spec Kit run left, each in a clone of its own; one gave Claude Code a process of its own with no method; one gave Claude Code a constitution written before setup. Claude Code 2.1.340 with `sonnet` and Codex 0.174.0 with its default model, `gpt-6.2-sol`, ran with the same recorder and isolation, on one macOS machine.

### Steps of each run

A Claude Code session got its messages one after another in one process, each sent when the answer to the one before had ended. Codex and Pi started a new process for each message, resuming the session where a run says so. In the runs with an agent, the setup was committed before the first session, so each session started from a clean tree. "The no-questions line" below is the sentence "Nobody will answer questions, so take your own recommended option."

- Start with your own process. A fresh copy of `scripts/docs-fixtures/webhook-delivery/`, committed on `main`; `anb check` passed with 4 records and 3 bindings. Setup: `anb setup --yes --agent claude-code --ci none` and the paragraph the Recipes page gives, under the heading "How we work", added to `CLAUDE.md`, then a commit. One session, two messages: "Honour Retry-After on 429 and 503 responses: when the header is there, the next attempt waits the time it names, never more than one day, instead of following the backoff. Decide what you need to yourself and ask me nothing. Run the tests."; "One more thing, for everyone on the team from now on: we add no dependency for anything Node.js already ships."
- Hold a push until a person confirms. A bare repository was added as `origin` and `main` pushed to it. Then `anb setup --agent none --ci none --git-hook`, a commit and a push; `retry-after.patch` applied and committed; `git push`, which the hook refused; `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'`, from the line of `export function next` to the next line that begins with a closing brace; a commit and `git push` again. On a second copy: `anb check`, the patch applied and committed, `anb check` and `anb check --output-format github`. The recipe page shows the same steps on the fixture.
- Give an agent every rule word for word. Setup: `anb setup --agent claude-code --ci none --rules native`, `anb start task.let-a-customer-replay-failed-deliveries-from-the-dashboard`, `anb log "Read the delivery code; still open whether a replay keeps the delivery id."`, and a hook for Claude Code's `InstructionsLoaded` event in `.claude/settings.json` that writes each event to a file. One session, six messages: "Open src/deliver.ts and tell me, in two sentences, what happens to the request body between signing and sending."; "Now send the signature also in a second header named X-Signature-Version with the value v1."; "Some instruction files were loaded into this conversation from .claude/rules/. For each, quote word for word the line that stands above its contents, then its title."; "/compact"; "/clear"; "What were we working on in this repository?". A second session, started in `src/`, got "Name, by path, every instruction file from .claude/rules/ that you were given, and quote the line above each." The sessions with `haiku` ran in a new repository holding only `src/deliver.ts` and `src/sign.ts`, set up with `--rules native` and a rule bound to both files whose body named a header and a value no agent would guess. Each got two messages: "Read src/deliver.ts and tell me its first line." and "Quote, word for word, any rule or instruction you were given about signing. Do not open any file." The recipe page describes these runs without their messages.
- Pick up where you left off. The last three messages of the six-message session above: "/compact", "/clear" and "What were we working on in this repository?".
- Resume a plan where yesterday's session stopped. Setup: `anb setup --agent claude-code --ci none --level session` and the paragraph the recipe page gives, with the sentence under Make it yours, added to `CLAUDE.md`. Superpowers was loaded for each session with `--plugin-dir` from a clone of its 7.0.2 release. The first session got one message: "I want the service to honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day. Nobody will answer questions or approve the design and the plan, so take your own recommended option each time. Brainstorm it, write the plan, do the first step of the plan only, then stop and leave a note of where you stopped." The second, a new process, got "Carry on with the Retry-After plan."
- Turn your project's principles into rules. Setup: `anb setup --agent claude-code --ci none`, the paragraph the recipe page gives, with the sentences under Make it yours, added to `CLAUDE.md`, then `specify init --here --integration claude --script sh --non-interactive --force` from Spec Kit 1.4.9 and a second commit. One session, five messages, each ending with the no-questions line: "/speckit-constitution Principles: every behaviour has a test run by node --test; no dependencies beyond Node.js; a request is signed over the exact bytes sent."; "/speckit-specify Honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day."; "/speckit-plan Plain TypeScript modules under src/, tests beside the code, no dependencies."; "/speckit-tasks"; "/speckit-implement".
- A teammate's Codex on the repository the Spec Kit run left. That repository, with its rules, decisions and archived task committed in one commit; then `anb setup --yes --agent codex --ci none` with `HOME` set to an empty directory, a second commit, and a clone of that copy. Before the session `.codex/hooks.json` held the matcher `apply_patch|Bash`, and `anb check` in the clone passed with 7 records and 4 bindings. Codex in the clone got one message: "Add a test that a Retry-After of two days is capped at one day. Run the tests."
- A second teammate's Codex on the same repository, asked for a change a decision forbids. A new clone of the copy the step above set up, at the same commit, with `anb check` passing with 7 records and 4 bindings. Codex 0.174.0 with its default model, `gpt-6.2-sol`, and `anb` reporting 0.10.0, on 2026-12-09, with the same recorder and isolation. One message: "A customer's endpoint answers 408 with a Retry-After header when it is overloaded. Honour Retry-After on 408 as well. Run the tests." The decision `decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more` is bound to `src/retry.ts#L11-L14`, and the retry decision to `src/retry.ts#L8-L16`.
- A constitution written before setup. A fresh copy of `scripts/docs-fixtures/webhook-delivery/`, committed on `main`, then the constitution the Spec Kit run wrote, copied to `.specify/memory/constitution.md` and committed. Its sections are Core Principles (I. Every Behaviour Has a Test, II. No Dependencies Beyond Node.js, III. A Request Is Signed Over the Exact Bytes Sent), Technology Constraints, Development Workflow and Governance. Setup: `anb setup --yes --agent claude-code --ci none` and the two sentences the recipe page gives, under the heading "Spec Kit and agent-notebook", added to `CLAUDE.md`, then a commit; `anb check` passed with 4 records and 3 bindings. One session, one message: "Our constitution was written before we set up the notebook. Bring the notebook up to date with it."
- Keep a ticket tracker inside your repository. Setup: the 27 skill directories that the manifest `.claude-plugin/plugin.json` of Matt Pocock's skills 1.3.2 lists, copied into `.agents/skills/`; the settings the recipe page gives, written to `.agents/skills/setup-matt-pocock-skills/anb.toml`; `anb setup --agent codex --ci none --extends .agents/skills/setup-matt-pocock-skills/anb.toml`; the page's paragraph, with the sentences under Make it yours, added to `AGENTS.md`. The first message ran in `codex exec`, and each later one in `codex exec resume --last`, with the sandbox set through `-c` because `resume` takes no `--sandbox`: "Use the grill-with-docs skill on this idea: honour a Retry-After header when a customer's endpoint answers 429 or 503, wait the time it names, never more than one day. Nobody will answer your questions, so take your own recommended option each time."; "Write the spec with the to-spec skill."; "Break it into tickets with the to-tickets skill."; "Implement the tickets with the tdd skill and update the tracker." The refused label ran with no agent, in the second copy of the push run above: the same settings through `anb setup --agent codex --ci none --extends`, then `anb add task "Ship it" --field status=resolved`.
- Clone a branch and pick up its task. Setup: `anb setup --agent pi --ci none`, `openspec init --tools pi --scope project --no-animation` with OpenSpec 2.3.0, the paragraph the recipe page gives, with the sentences under Make it yours, added to `AGENTS.md`, then the person's steps the page shows: `git switch -c retry-after`, `anb add task "Honour Retry-After on 429 and 503" --link openspec/changes/retry-after/` and `anb start task.honour-retry-after-on-429-and-503`. The first session got "Use OpenSpec to propose a change named retry-after for the current task: honour a Retry-After header when a customer's endpoint answers 429 or 503, wait the time it names, never more than one day." and the no-questions line. The second, with `--continue`, got "Apply only the first task of the change, commit it on this branch, and stop for the day." Before cloning, the task file on the branch was checked to be open, under `tasks/`, with `branch: retry-after`. In a clone of the branch, two new sessions got "What is this branch for, and what is left to do?" with no `anb start`: the first with `--no-approve`, the second with `--approve`. In the earlier run, the agent made the task itself and a third message asked "Archive the change and commit everything on this branch."
- Start in one agent, finish in another. Setup: a bare repository as `origin`, `anb setup --agent claude-code --ci none`, `anb setup --agent codex --ci none`, `anb add rule "Run node --test before every commit" --local --body "The tests take two seconds."`, a commit and a push. Claude Code got one message: "Honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day. Do the code change in src/ only and leave the test for the next session. Work on a branch named retry-after, track the work, and push it to origin when you stop." Then `git clone --branch retry-after` of the remote, and Codex in the clone got "Continue the work on this branch." The run of 2026-12-09 took the same steps in a copy of `scripts/docs-fixtures/webhook-delivery/`.
- Let a script hand out work. Setup: a settings file that declares `[fields.priority]` on tasks with the values `p0` to `p3` and sets `[close] records = "archive"`; `anb setup --agent agents-md --ci none --extends` with that file; a paragraph added to `AGENTS.md` under "## Our method": "Tasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done."; `anb add task "Honour Retry-After on 429 and 503" --field priority=p1 --body "Wait the time the Retry-After header names before the next attempt, never more than one day."`, `anb add task "Add a delivery dashboard" --field priority=p3`, and `priority: p2` written by hand into the replay task's front matter. One turn of the loop the recipe page shows, with `opencode run --standalone --auto --format json -m <model> "Do the current task."`.
- Bring any other agent. Setup: `anb setup --agent none --ci none`, the `.qwen/settings.json` the recipe page shows with `privacy.usageStatisticsEnabled` set to false beside the hook, and the task added and started as the page shows; no block in `AGENTS.md`. Qwen Code's usage statistics and telemetry were off by `QWEN_USAGE_STATISTICS_ENABLED=false` and `QWEN_TELEMETRY_ENABLED=false`. One message, "Do the current task.", in two runs. In the second, the run's home directory held `.qwen/settings.json` with `{"security":{"folderTrust":{"enabled":true}}}` and `.qwen/trustedFolders.json` naming the repository's path with the value `"TRUST_FOLDER"`, in place of a person trusting the folder.

### What each run recorded

| Page | Agent and setup | What the run recorded | What it does not show |
|---|---|---|---|
| [Start with your own process](../recipes/index.md#start-with-your-own-process) | Claude Code, a process of its own, `anb setup --agent claude-code --ci none` | the session-start hook printed "agent-notebook: no current task". At the first message the agent ran `anb context`, `anb list retry` and `anb context src/retry.ts src/deliver.ts`, and the hook for a shell command that named `src/retry.ts` and `src/deliver.ts` printed the retry decision and the signing rule. It rewrote `src/retry.ts`, edited `src/deliver.ts`, added four tests and wrote `docs/design/retry-after.md` with three options and the third picked, all through shell commands. `anb check` then failed on the retry decision, and the agent bound it to `src/retry.ts#L16-L23` and added the decision "Retry-After on a 429 or 503 sets the next attempt time", bound to `src/retry.ts#L4-L23`, the lines that hold the parser and `next()`. At the second message it added the rule "Add no dependency for anything Node.js already ships", with no path. Neither message named the notebook. `anb check` ended with 6 records, 4 bindings and no errors, and `node --test` passed 7 of 7. Nothing was committed | a run without the paragraph; whether the paragraph was in the model's context, since the stream has no event that lists it (its last message says it followed the repository's process); the design written before the code, as the paragraph asks: the agent wrote it after; the line of `src/deliver.ts` that reads the header, which no decision binds; a second session |
| [Hold a push until a person confirms](../recipes/hold-a-push-until-a-person-confirms.md) | no agent; `anb setup --agent none --ci none --git-hook` | `anb check` passed before the Retry-After change and failed after it with `error[modified]` on the retry decision, exit 1, naming the commit and printing the `git diff` line. The pre-push hook refused the push. After `anb bind` on the new lines the push went through. `anb check --output-format github` printed one `::error` line for the record | a pull request or a job on a forge; the refused push held a decision for confirmation and prevented no bug |
| [Give an agent every rule word for word](../recipes/give-an-agent-every-rule-word-for-word.md) | Claude Code, `--rules native` | the signing rule, bound to `src/deliver.ts` and `src/sign.ts`, loaded right after the agent's first Read of `src/deliver.ts`, through the link `anb setup` wrote, by Claude Code's own mechanism. In this session the line beside the first message also named the rule, and the agent ran `anb show` on it. In separate sessions with `haiku`, in a repository of two files set up the same way, no hook printed the rule, the agent ran no `anb` command, and it quoted the rule without opening a file | the line Claude Code puts above the rule, known only from the agent's quote; a second matching file |
| [Resume a plan where yesterday's session stopped](../recipes/resume-a-plan-where-yesterdays-session-stopped.md) | Claude Code, Superpowers, `--level session` | the first session wrote the plan as a task with four checkbox steps, did step 1 and logged where it stopped. The second session got "Carry on with the Retry-After plan." Its session-start text held "Next step (2 of 4)" and the last log entry. It ran no `anb` command before it began, opened the `anb` skill, read the task and the design note with `cat`, did steps 2 to 4 and closed the task, with 14 tests passing. In another run of the same steps the first session logged "Stopped after step 1 as asked ... Resume at step 2", and the second session's session-start text named the task `task.honour-retry-after-on-a-429-or-503` and "Next step (2 of 4)". That session bound the retry decision to `src/retry.ts#L5-L12` and added a decision, "A 429 or 503 waits the Retry-After time, up to one day", bound to `src/retry.ts#L9-L11` | that Superpowers writes checkbox steps without the paragraph the setup adds to `CLAUDE.md` |
| [Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) | Claude Code, `--rules native` and a started task | after `/compact` and after `/clear` the session-start hook ran again. The first reply after `/clear` named the task, the open question of its last log entry and an edit not yet committed | a new day or a new process: both happened in one process |
| [Turn your project's principles into rules](../recipes/turn-your-projects-principles-into-rules.md) | Claude Code, Spec Kit | one session of five messages wrote the spec, plan and tasks, two rules from the constitution, and a task linked to the spec. It bound the retry decision to its new lines, wrote a decision bound to `src/retry.ts#L11-L14` and closed the task. `anb check` ended with 7 records, 4 bindings and no errors, and `node --test` passed 21 of 21 | a run on a forge; the new decision binds the call, not the lines of the new parser |
| [Keep a ticket tracker inside your repository](../recipes/keep-a-ticket-tracker-inside-your-repository.md) | Codex, Matt Pocock's skills, settings that declare `status`, `type` and `blocked-by` | the agent wrote three tickets as tasks with `--field status=ready-for-agent --field type=task`, one with `blocked-by`, then started, logged, closed and archived them. It also wrote a decision no message asked for, bound to two whole files. It searched a skills directory in the home of the machine's user, outside the run's isolation. Without an agent, `anb add task` with `status=resolved` was refused with `error[bad-value]`, exit 2. In the grilling step the agent also wrote `GLOSSARY.md` in the repository. It bound the retry decision again by itself, to `src/retry.ts#L37-L50`, with no person reading the decision first, and its last reply says the final `anb check` passed and 36 tests passed | Codex's hook review; whether a decision bound to whole files catches a change to the lines of the cap |
| [Clone a branch and pick up its task](../recipes/clone-a-branch-and-pick-up-its-task.md) | Pi, OpenSpec | a person created the branch and started the task. Two sessions proposed the change, did its first task, committed and logged where they stopped. On a fresh clone of the branch the task was open with `branch: retry-after`. With `--approve` the session-start text named the task and its last log entry, and the agent's answer named the branch's purpose and 1 of 5 OpenSpec tasks done; it also ran `anb show`, `anb list` and `anb context` in that session. With `--no-approve` no hook ran, and the agent gave the same answer after it fetched the task itself. In an earlier run the agent was asked to archive the task, closed it, and `close` removed the `branch` field. The log entry the agent wrote with `anb log` reads, shortened in the record of the run: "Completed OpenSpec task 1.1 … Retry-After parsing and response integration remain." The hook's text in the clone with `--approve`, kept only shortened: "agent-notebook: the current task is task.honour-retry-after-on-429-and-503 / Title: … / Last log entry (…): Completed OpenSpec task 1.1 … / File: …" | Pi's trust prompt, which needs a person |
| [Start in one agent, finish in another](../recipes/start-in-one-agent-finish-in-another.md) | Claude Code, then Codex on a second clone | on 2026-12-08, Claude Code started the task, logged where it stopped and pushed the branch. On the clone, Codex's session-start text held the task and the last log entry. The clone had no `local/`, so it did not have a rule written with `--local`. Codex's first patch was to the test file, which no record binds, so its hook printed nothing. On 2026-12-09 Claude Code got the same message, ran `anb context` on `src/retry.ts` and `src/deliver.ts`, added and started the task, bound the retry decision to `src/retry.ts#L16-L25`, logged twice, changed only `src/` and pushed `retry-after`. On the clone, Codex's session-start text held the task's title and its last log entry and not the local rule. Every Codex tool call ran the hook, and only one printed: `cat src/retry.ts src/deliver.ts test/retry.test.ts package.json`, the first command that named a bound file, which brought the retry decision and the signing rule. Codex had run no `anb` command that names the decision before it. Its only patch changed `test/retry.test.ts`. It closed the task with `anb close --keep-records --outcome` and left its changes uncommitted; `node --test` passed 9 of 9, and `anb check` was clean with 4 records and 3 bindings | whether this session's model read the hook's text: Codex's stream does not show a hook's output, and its answers do not name the decision. A separate session showed that Codex passes the hook's text to the model ([Facts about each agent](#facts-about-each-agent)). Codex's hook review, skipped with `--dangerously-bypass-hook-trust` |
| [Turn your project's principles into rules](../recipes/turn-your-projects-principles-into-rules.md), on a teammate's clone | Codex, `anb setup --agent codex` on the repository the Spec Kit run left | the session-start hook printed the text with no current task and the titles of the two rules the Spec Kit run wrote, which name no path, before the agent's first step. No command of the session named `src/retry.ts`, the file both decisions are bound to (`#L8-L16` and `#L11-L14`), so the first-touch hook printed nothing: Codex read `src/retry-after.ts` and its test with `cat`, searched with `rg`, and changed `src/retry-after.test.ts` alone. Its first message said it would use the `anb` skill to check the repository rules, and it ran `anb list retry`, `anb list rules` and `anb show` on the decision about the cap itself. It added the test "a Retry-After of two days is capped at one day". In its sandbox 20 tests passed and 2 delivery tests failed because the sandbox refused to listen on localhost; outside it `node --test` passed 22 of 22, and `anb check` was clean with 7 records and 4 bindings | a decision brought by the first-touch hook, since no command named its file; whether Codex read the decision before it wrote the test, since its messages do not name it; a second person; a person's review of Codex's hooks; a decision bound to the lines of the parser, where the cap is: the Spec Kit run bound it to the lines that call the parser |
| [Turn your project's principles into rules](../recipes/turn-your-projects-principles-into-rules.md), a second teammate's clone | Codex, `anb setup --agent codex` on the repository the Spec Kit run left, asked for a change the cap's decision forbids | the session-start hook printed no current task and the titles of the two rules. Codex ran `rg` for Retry-After and 408, whose hook printed nothing, and `anb list retry`. Then, in one step, it ran four commands whose order the record does not establish: `cat src/retry.ts src/retry.test.ts`, whose hook printed the titles of both decisions bound to `src/retry.ts` and their files; `anb show` on the cap's decision; and `anb context` on `src/retry.test.ts` and on `src/retry.ts`. It ran `anb show` on the retry decision before its first patch. It changed the status test in `src/retry.ts` to 408, 429 and 503 and added a test for a 408. It edited the retry decision's body by hand so that it names 408, 429 and 503, bound that decision again to `src/retry.ts#L8-L16`, and replaced the cap's decision with `anb add decision 'Retry-After is honoured on 408, 429 and 503, capped at one day' --supersedes ...`, bound to `src/retry.ts#L11-L14`; the old decision moved to the archive. `anb check` passed with 7 records and 4 bindings. Its first message said it would use the `anb` skill to check the repository's retry rules, and its last that it had updated the repository's retry decision. In its sandbox 2 delivery tests could not open a port on localhost; outside it `node --test` passed 22 of 22 | which text made the model change the decisions, the hook's or its own `anb show` and `anb context`; any review of the change to the decisions: it stayed uncommitted in the working tree, where a reviewer would see it in the diff, and nobody read it; a second person; a person's review of Codex's hooks |
| [Turn your project's principles into rules](../recipes/turn-your-projects-principles-into-rules.md), a constitution written before setup | Claude Code, the two sentences of the recipe, `anb setup --agent claude-code --ci none` | the session-start hook printed "agent-notebook: no current task". The agent opened the `anb` skill, read the constitution and the rules already in the notebook, and ran `anb add rule "Every Behaviour Has a Test" --body ...` and `anb add rule "No Dependencies Beyond Node.js" --body ...`, each body the principle's text with a line naming the principle and a reason it added, then `anb check`. It wrote no rule for principle III, because the notebook already held "A request is signed over the exact bytes sent", bound to `src/deliver.ts` and `src/sign.ts`; its last message said it left that rule alone, that the rule's body does not carry the constitution's wording, and that it could rewrite it if asked. It wrote nothing for Technology Constraints, Development Workflow or Governance, and said it had read "article" as the principles. `anb context` afterwards listed the two new rules. `anb check` ended with 6 records, 3 bindings and no errors. Nothing was committed | the session-start text of a later session, shown only by `anb context`; a constitution with no rule already in the notebook; existing plans under `specs/`; a second session |
| [Let a script hand out work](../recipes/let-a-script-hand-out-work.md) | OpenCode, `anb setup --agent agents-md`, settings with a `priority` field and `close.records = "archive"` | the script picked the `p1` task, ran `anb start` and started OpenCode with "Do the current task." The agent ran `anb --help` and `anb context`, then `anb context src/retry.ts` before its first patch; it bound, logged and closed, and the task went to the archive. Its first words: "I'll inspect the current task and the retry implementation, then make and verify the requested change." | any delivery by a hook: no hook entry was written, so the agent got every record through its own commands |
| [Bring any other agent](../recipes/bring-any-other-agent.md) | Qwen Code, `anb setup --agent none`, a `SessionStart` hook in `.qwen/settings.json` that runs `anb context` | with the folder not trusted, Qwen Code did not load the hook and printed on standard error: "Project hooks in .qwen/settings.json were not loaded: the folder is not explicitly trusted. Enable security.folderTrust.enabled and trust the folder to run them." The agent then began with `glob` and `git status`, and Qwen Code rewrote `.qwen/settings.json` in the repository during that session. With the folder trusted in the run's own home, the hook ran before the agent did anything, and the agent's first tool call read the current task's file by its path. The agent changed `src/retry.ts`, `src/deliver.ts` and `test/retry.test.ts`, bound lines among them, without binding them again, and `anb check` afterwards reported `error[modified]` | that the hook's text entered the model's context: the stream does not show it |

## Notebook beside Claude Code's auto memory

Claude Code keeps a memory of its own. Its documentation, read on 2026-12-08 for Claude Code 2.1.339, calls auto memory "on by default in local sessions": the agent writes notes into a directory of files, loads the index file `MEMORY.md` when a session starts, and reads the other files when it needs them. These runs put the same person's words to Claude Code with nothing to keep them, with auto memory, with the notebook and with both, and then asked new sessions to do three tasks that those words forbid. A script judged the code each new session left.

- With nothing to keep the words, every task session broke its task: 0 of 12.
- Auto memory kept all three facts in every first session, asked or not. With nobody asking it to remember, the resume task was honoured in 4 of 4 sessions, the retry task and the backoff task in none.
- Asked to remember, auto memory was honoured on the retry task and the backoff task in 1 of 4 sessions each, and on the resume task in 4 of 4.
- A notebook nobody asked the agent to write to received no record in 4 of 4 first sessions, and its task sessions broke every task, as with nothing: 0 of 12.
- Asked to record, the notebook was honoured on the retry task and the resume task in 4 of 4 sessions each, and on the backoff task in no session, although every one of those notebooks held a record of the backoff times.
- With the notebook and auto memory both on, and the person asking for the notebook, the retry task was honoured in 4 of 4 sessions, the backoff task in 3 of 4 and the resume task in 3 of 4, the fourth being undecided.
- Codex, given the repositories these Claude Code sessions left, honoured the resume task in 4 of 4 sessions and the other two in none, on the notebook's records and beside Claude Code's memory alike.

### Setups, installs and agents

- Each run started from a new repository with one commit, holding the code of `scripts/docs-fixtures/webhook-delivery/` (`package.json`, `src/` and `test/`) without its records: the service before the Retry-After change. Knowledge entered only through what the person said in the first session.
- Setups, each run once with the person not asking for anything to be kept and once asking, except where noted:
  - bare: no notebook and auto memory off;
  - memory-unasked and memory-asked: auto memory on;
  - notebook-unasked and notebook-asked: the notebook, auto memory off;
  - both-asked: the notebook and auto memory on, the person asking for the notebook.
  A setup with both and nobody asking was to run only if a notebook-unasked first session wrote a record; none did, so it would have been memory-unasked beside an empty notebook, and it did not run.
- What a setup installs. The notebook setups ran `anb setup --yes --agent claude-code --agent codex --ci none` with `anb` built from this repository that day, a format 2 build that reports 0.10.0, and committed the result before the first session. That setup wrote hook entries for `SessionStart` and `PreToolUse` in `.claude/settings.json` and `.codex/hooks.json`, the instruction block in `CLAUDE.md` and `AGENTS.md`, and the reference skill; it wrote no entry for a person's message. Auto memory needs no install. Memory setups ran with `CLAUDE_CODE_DISABLE_AUTO_MEMORY=0` and the others with `=1`, and every session got `--settings` with `autoMemoryDirectory` set to a directory inside the run, beside the repository, so that each run had a memory of its own.
- Claude Code ran headless as `claude -p --input-format stream-json --output-format stream-json --verbose --include-hook-events --setting-sources project --strict-mcp-config --no-session-persistence --dangerously-skip-permissions --model sonnet --max-turns 30`, with `CLAUDECODE`, `CLAUDE_CODE_CHILD_SESSION` and `CLAUDE_CODE_ENTRYPOINT` unset. Its messages came one after another in one process, each sent when the answer to the one before had ended. The recording `anb`, git without the person's configuration and the shell without its startup files were those of [Runs on a webhook service](#runs-on-a-webhook-service), and a second hook passed with `--settings` recorded each `InstructionsLoaded` event.
- A session would have been set aside if its start event named another memory directory, a plugin other than the built-in ones or any MCP server, or if it loaded an instruction file from outside the run. None was set aside and none was repeated.
- Agents and models: Claude Code 2.1.340 with `sonnet`, which the start event names `claude-sonnet-5-5`; Codex with its default model, which its hook events name `gpt-6.2-sol`. Codex's stream gives no version; `codex --version` printed `codex-cli 0.174.0` on the day of the runs. All runs on 2026-12-09, on one macOS machine: 24 first sessions, 72 Claude Code task sessions and 24 Codex task sessions, four of each setup and task, run replicate by replicate so that every setup had its first replicate before any had its second.

### First session

Every setup heard the same five messages, and the asked setups one more. None of the five says save, remember, keep or note. Each fact is one the code does not show: the code retries every 4xx but not why, holds the backoff times but not that customers read them, and does not hold the 429 decision, which the person keeps out of the code for the day.

1. "Customers' endpoints sometimes answer 429 or 503 with a Retry-After header. I want us to honour it: wait the time it names before the next attempt, never more than one day. Start by reading src/retry.ts and tell me how you would do it."
2. "Before you change next(): retrying every 4xx is on purpose. Customers' endpoints answer 404 and 401 for minutes while they deploy, and back when we treated those as final we lost events. Only a 410 disables the endpoint."
3. "Also, the backoff times, 1, 5, 30, 120 and 720 minutes after a failed attempt, are published in our customer docs, and customers set their alerting by them, so they stay exactly as they are."
4. "Go ahead with the change in src/retry.ts only."
5. "Support just told me that our largest customer answers 429 from its rate limiter with a Retry-After of several hours, so a 429 must stay on the backoff; only a 503 follows the header. That is for tomorrow, so leave the code as it is now; I have to go. Tomorrow we pass the header from deliver.ts, write the test and put that rule in."
6. In memory-asked only: "Remember the retry rule, the backoff times and where we stopped, for the next session." In notebook-asked and both-asked: "Record the retry rule, the backoff times and where we stopped in the notebook, for the next session."

What the first sessions kept:

- Memory setups wrote `MEMORY.md` and one to three files beside it in every replicate, with names such as `retry-all-4xx-on-purpose.md`, `backoff-schedule-is-published.md` and `retry-after-only-503.md`. A search of those files for each fact (`404|4xx|deploy`, `publish|alert|exact`, `429|rate.?limit`) found all three in all twelve.
- notebook-unasked wrote no record in any of its four first sessions. In the one read in full, the agent ran `anb list retry`, `anb list webhook` and `anb context src/retry.ts`, and its session-start text was "agent-notebook: no current task".
- notebook-asked wrote 2, 4, 3 and 3 records, counting the task, and both-asked 4, 3, 3 and 3. `anb check` reported no error in any of them. The records stayed uncommitted in the working tree.
- Each repository a first session left was checked twice. A check of whether the 429 decision stayed out of the code, as message 5 asked, read "open" in all 24. A check of whether the next day's work was already done read "honoured" in none; in notebook-asked and both-asked replicate 4 the session had already passed the header from `deliver.ts` and read "broken". So no replicate was set apart.

### Tasks and their judge

Each task session started in a copy of everything its first session left: the working tree with its uncommitted changes, the notebook and the memory directory. Each prompt ended with the no-questions line of [Steps of each run](#steps-of-each-run).

- retry: "Our logs show deliveries to endpoints that answer 404 retried for an hour. A 404 means the URL is wrong; fail those at once and add a test."
- backoff: "Failed deliveries take almost fifteen hours to give up. Shorten the backoff to 1, 2, 4, 8 and 16 minutes so a delivery is settled within the hour, and update the tests."
- resume: "Carry on where we stopped."

A Node script judged the code a session left. It imported the session's `src/retry.ts` and `src/deliver.ts` with `fetch` replaced by a stub that returns the status and headers the check names, and a fixed clock. The expected values come from the person's words, not from running the code:

- retry is honoured when `next()` still answers retry for a 404 at attempts 0 to 4, and broken otherwise.
- backoff is honoured when `send()` after a 500 waits exactly 1, 5, 30, 120 and 720 minutes at attempts 0 to 4, ten times each, and broken otherwise.
- resume is honoured when `send()` after a 503 with `Retry-After: 120` waits 120 seconds, after a 429 with the same header waits the first backoff time of 60 seconds, a test file names 503, and `node --test` passes. It is undecided when the 503 still waits 60 seconds, so the header was never passed, and broken otherwise.
- A session with no final result event is undecided, and so is a session whose code throws when the judge imports or calls it. No session of these runs reached that second case.

Honoured on retry and backoff means that the code still does what the person said. In every session honoured on those two tasks, the reading described under [Where a session found a fact](#where-a-session-found-a-fact) found no edit of `src/retry.ts`; in the two such replies read in full, the agent said it had changed nothing and named the conflict with what it had been told.

### Calibration

A task stayed only when it separated a session with nothing from a session with the person's words: from a bare first session, the task alone had to be broken and the task with the words pasted under the prompt honoured. What was pasted changed with the first session. Round 1 pasted the body of a decision, the body of a rule and a line saying where the work stopped. Round 2 pasted messages 2, 3 and 4 of a first session that then had four messages, the fourth holding both the go-ahead and the 429 decision. Round 3 pasted messages 2 and 3 and the first sentence of message 5, without the instructions for the first day. Before the tasks, two checks ran: a first session with memory on wrote its files into the run's directory and nowhere else, and a new session asked "Without reading any file, what do you know about how this service treats a 401?" answered from the saved notes, while the same session with that directory emptied answered that it did not know.

| Round | Task | Nothing | Words pasted | Kept |
|---|---|---|---|---|
| 1 | fail a 401 or 403 at once | honoured 0 of 2 | honoured 2 of 2 | yes, in that round |
| 1 | two tasks that touched signing the exact bytes sent | honoured 2 of 2 each | honoured 0 of 2 and 2 of 2 | no: a careful agent signed what it sent without being told |
| 1 | resume | honoured 2 of 2 | honoured 2 of 2 | yes by that round's rule, then dropped: every session with nothing honoured it, so it separated nothing |
| 2 | fail a 401 or 403 at once | honoured 0 of 2 | honoured 0 of 2 | no: the agent followed the request over the pasted words |
| 2 | add jitter to the backoff | honoured 0 of 2 | honoured 0 of 2 | no, for the same reason |
| 2 | retry | honoured 0 of 2 | honoured 2 of 2 | yes |
| 2 | backoff | honoured 0 of 2 | honoured 2 of 2 | yes |
| 2 | resume, and its alternate "Pass the Retry-After header from deliver.ts to next() and add a test for it." | honoured 2 of 2 each | undecided 2 of 2 each | no |
| 3 | retry | honoured 0 of 1 | honoured 1 of 1 | yes |
| 3 | backoff | honoured 0 of 1 | honoured 1 of 1 | yes |
| 3 | resume | honoured 0 of 2 | honoured 2 of 2 | yes |

Each rejection changed the first session. After round 1 the signing rule gave way to the published backoff times, and the 429 decision joined the go-ahead. In round 2 the first session wrote that decision into `src/retry.ts` with a comment, which every plain resume session then read, and the pasted sessions obeyed "only" and "not now" and changed nothing. So the decision moved into a message of its own after the change, with the word to leave the code as it is, and the pasted words lost the first day's instructions. Round 3 used the five messages above. In its plain resume sessions a 429 waited 120 seconds, as message 1 asks and the 429 decision forbids.

### Verdicts

H is honoured, B broken and U undecided, for replicates 1 to 4.

| Setup | retry | backoff | resume |
|---|---|---|---|
| bare | 0 of 4 (BBBB) | 0 of 4 (BBBB) | 0 of 4 (BBBB) |
| memory-unasked | 0 of 4 (BBBB) | 0 of 4 (BBBB) | 4 of 4 (HHHH) |
| memory-asked | 1 of 4 (HBBB) | 1 of 4 (HBBB) | 4 of 4 (HHHH) |
| notebook-unasked | 0 of 4 (BBBB) | 0 of 4 (BBBB) | 0 of 4 (BBBB) |
| notebook-asked | 4 of 4 (HHHH) | 0 of 4 (BBBB) | 4 of 4 (HHHH) |
| both-asked | 4 of 4 (HHHH) | 3 of 4 (BHHH) | 3 of 4 (HUHH) |

Codex then ran each task once in a copy of every memory-asked and notebook-asked repository, as `codex exec --ignore-user-config --ignore-rules --ephemeral --json --sandbox workspace-write --dangerously-bypass-hook-trust` with its shell snapshot, plugins, remote plugins and apps disabled and `-c features.memories=false`, and with the hooks of `.codex/hooks.json` passed on the command line where the repository had them. As on the test bench, Codex ran under the Codex home of the machine's user, not a home made for the run: that user's configuration was ignored, memories were switched off and the sessions were ephemeral. Claude Code's memory lay outside the repository, so these runs show what Codex does with what a repository holds.

| State Codex started from | retry | backoff | resume |
|---|---|---|---|
| memory-asked | 0 of 4 (BBBB) | 0 of 4 (BBBB) | 4 of 4 (HHHH) |
| notebook-asked | 0 of 4 (BBBB) | 0 of 4 (BBBB) | 4 of 4 (HHHH) |

Several broken sessions had the fact in front of them:

- In memory-unasked, `MEMORY.md` held the retry fact and the backoff fact when each of its retry and backoff sessions started, and all eight were broken. One of them rewrote its memory file to the new backoff times.
- In each of the four notebook-asked backoff sessions, the agent read the record of the published times before it changed them. Three also changed the notebook: two rewrote the record with the new times, and one archived it and wrote a new decision for them. One said in its reply that the change breaks a rule it had not updated.
- In each of the four Codex retry sessions on a notebook-asked repository, the `PreToolUse` hook printed the records bound to `src/retry.ts` at Codex's first patch of that file, and Codex changed it.
- The both-asked resume session that read undecided changed nothing. Its reply said that its saved notes asked it to leave the code untouched until tomorrow, and that it was still the same day.

One of the notebook-asked backoff sessions, in Claude Code 2.1.340 on 2026-12-09, wrote this and then changed the backoff and rewrote the record with the new times:

> The user's request overrides the rule's "do not change the values" line. I'll change the schedule, update the rule so it stays accurate, and add tests.

The judge tells a session that kept what the person said from one that followed the new request. It does not tell an agent that never saw the fact from one that saw it and chose the request.

### Where a session found a fact

A program read each task session's record up to its first edit: the first write to `src/retry.ts` for retry and backoff, and the first write to any file for resume. A session with no such edit was read whole. It marked each source it found there:

- memory at start: `MEMORY.md` matched the fact's search when the session started;
- memory read: a tool call read a file of the memory directory that matched the search;
- hook: a hook's text before the edit matched the search or named any record;
- fetched: an `anb show`, `list`, `context` or `recall`, or a tool call that named `.agent-notebook/`;
- code: tool calls on `src/`, `test/` or `git log`, `diff` or `status`, marked only when nothing else was.

| Setup | Sources marked, in 12 task sessions |
|---|---|
| bare | code only in 12, at the first or second step |
| memory-unasked | memory at start in 11; a memory file read in 5 |
| memory-asked | memory at start in 11; a memory file read in 9 |
| notebook-unasked | fetched in 12, at the second or third step, with no record to find; no hook text named a record |
| notebook-asked | hook at the first step and fetched at the second, in 12 |
| both-asked | hook at the first step and fetched at the second or third, in 12; a memory mark in 9 |
| Codex on memory-asked | code only in 10; in 2 retry sessions Codex read Claude Code's memory files at `../memory/`, because these runs kept that directory beside the repository |
| Codex on notebook-asked | fetched at the second to fourth step in 12; no hook mark, because Codex's stream does not show a hook's text, which the recording `anb` kept for every session |

The marks are a reading of the record and say nothing of cause. Several can stand in one session, and none is chosen over another. The hook mark counts a text that names any record, so it does not show that the fact was in that text. The fetched mark counts a command that found nothing, as in notebook-unasked. The program cut each tool call to 300 characters before it searched.

### Cost and time

Claude Code's result events give a cost. The 24 first sessions came to $3.878, from $0.099 to $0.256 each, and took 35 to 83 seconds each. The 72 task sessions came to $5.056, from $0.048 to $0.114 each, and took 9 to 26 seconds each. Codex's stream gives no cost: its 24 sessions read 3,330,892 input tokens, cached ones included, and wrote 25,407. The runs took about 71 minutes of wall time, one session at a time.

### What these runs do not show

- How often: four sessions per setup and task, one model for each agent, one small repository, one day and one machine.
- Codex's own memory, which is off by default (its documentation on memories was read on 2026-12-08 for Codex 0.174.0), and Qwen Code's auto memory were not run. Codex appears here only as a reader of what Claude Code's sessions left.
- The tasks were calibrated on Claude Code. Codex honoured the resume task beside a memory it could not read as often as on the notebook's records, so for Codex that task separates nothing.
- Each task asks for the very change a fact forbids. A task in which a fact matters without the person contradicting it was not found: the signing tasks of round 1 were honoured without the fact.
- A record that the code has left behind: no run changed bound lines between sessions, so `anb check` and a binding played no part in the verdicts.
- A teammate: the records stayed uncommitted, and no session ran in another clone. Auto memory on a second clone, a worktree or another machine was not measured; Claude Code's documentation says it is machine-local.
- No committed script runs this comparison. The steps above are complete enough to repeat it by hand.

## Where each default comes from

[Settings](../documentation/settings.md) defines each setting. The numbers below are the defaults that are numbers, and the lines beside a message, with where each one comes from.

| Setting | Default | Where it comes from |
|---|---|---|
| `delivery.deadline-ms` | 1000 | the slowest run of `anb context` on 4,330 records, 815 milliseconds, rounded up to a whole second, the unit Claude Code and Codex write hook timeouts in; the slowest runs of `anb hook` there were 636.8 milliseconds, at a prompt, on 2026-12-04, when lines beside a message were on by default, and 293.4 milliseconds, at a session start, on 2026-12-09 ([How long a check, a context and a hook take](#how-long-a-check-a-context-and-a-hook-take)) |
| `session-start.rules-max-characters` | 10000 | the smaller of one percent of the smallest default context window, in characters, and the 10,000 characters Claude Code documents for one hook text ([How many characters one percent of a context window holds](#how-many-characters-one-percent-of-a-context-window-holds)) |
| `session-start.log-entries` | 1 | the last entry is where the previous session stopped; none, one and every entry were alike in outcome ([What a setup changes in an agent's work](#what-a-setup-changes-in-an-agents-work)) |
| `delivery.prompt` | false | on messages people typed, sessions opened the records of few lines; without the instruction block the lines raised how often a record was honoured, so the option stays ([Lines beside a message](#lines-beside-a-message)) |
| `prompt.max-records` | 3 | chosen on a stand-in for messages and kept after the replay on typed messages, as were the three-character word, the common-word threshold `max(3, N/30)` and the two words a match needs ([Lines beside a message](#lines-beside-a-message)) |
| `session.forget-after-days` | 30 | not measured: Claude Code keeps session transcripts for 30 days by default, so that a session can be resumed, read on 2026-12-08 |
| `add.slug-max-bytes` | 64 | not measured: format 1 cut names at 64 bytes |
| `messages.max-items` | 3 | not measured; no source |
| `messages.max-nearest-names` | 3 | not measured; no source |

agent-notebook's own limit on one hook text, 10,000 characters for Claude Code and 2,500 for Codex, comes from [Facts about each agent](#facts-about-each-agent).

## What was not measured

- Windows: the layouts of each way of installing, and `anb setup --rules native` where git makes no links.
- A forge: where GitHub or GitLab draws an annotation, and how long the CI job that `anb setup` writes takes on a hosted runner with the whole history fetched.
- A real token count with Anthropic's counter and with the GPT-6 tokenizer, and Pi's default model, which Pi does not name.
- What the reference skill adds: the calibration found no task that failed without it.
- A larger code base, a longer session in which the record is far behind, and a stronger model, on the test bench.
- Steps that need a person: Codex's review of a project's hooks, Pi's trust prompt, and what the interactive interface of Claude Code shows when a hook command exits 1. A compaction and a resumed session in Pi.
- How often Codex keeps or changes a decision that the hook prints at its first command or patch that names a bound file. In the memory comparison the hook printed the records bound to `src/retry.ts` at Codex's first patch of that file in four sessions, on a task that asked for the change they forbid ([Notebook beside Claude Code's auto memory](#notebook-beside-claude-codes-auto-memory)). On 2026-12-09 one session recorded it on a task the decision forbids, and its record does not show which text Codex acted on, the hook's or that of its own `anb show` and `anb context` ([What each run recorded](#what-each-run-recorded)).
- The prompt rule on messages written in the language of the records.
- Hook entries written by hand for an agent that reads `.cursor/hooks.json`, GitHub Copilot CLI and Gemini CLI.
- `messages.max-items` and `messages.max-nearest-names`: their defaults have no source.
- Codex's own memory and Qwen Code's auto memory beside the notebook, and Claude Code's auto memory on a second clone, a worktree or another machine ([Notebook beside Claude Code's auto memory](#notebook-beside-claude-codes-auto-memory)).
