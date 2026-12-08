---
title: Measurements
description: 'What was measured before a number or a default was fixed, and the facts about the harnesses that were recorded: the method, the date, the numbers and what each set.'
---

This page records the measurements the design depends on and the facts about the agents' harnesses that their vendors' pages leave open. A number the book gives for the tool's effect, speed or size comes from here. Each measurement gives its question, its method and date, its numbers, what it set and what the numbers do not show. The programs live under `scripts/measure/`.

| Measurement | Date | What it set |
|---|---|---|
| [What the setup changes in an agent's work](#what-the-setup-changes-in-an-agents-work) | 2026-12-04, 2026-12-08 | no default changed |
| [How many characters one percent of a context window holds](#how-many-characters-one-percent-of-a-context-window-holds) | 2026-12-04 | `session-start.rules-max-characters = 10000` |
| [How often a line of the prompt text is useful](#how-often-a-line-of-the-prompt-text-is-useful) | 2026-12-08 | `delivery.prompt = false`; `prompt.max-records` and the constants of the prompt rule keep the values chosen on a stand-in |
| [How strict the checksum is](#how-strict-the-checksum-is) | 2026-12-04 | one form of the checksum |
| [How long the check and the context take](#how-long-the-check-and-the-context-take) | 2026-12-04 | `delivery.deadline-ms = 1000` |
| [What the wizard's library costs](#what-the-wizards-library-costs) | 2026-12-04 | nothing: the cost is reported |
| [How each way of installing lays out its files](#how-each-way-of-installing-lays-out-its-files) | 2026-12-08 | nothing yet: the paths the binary reads to recognize its install |
| [Facts about the harnesses](#facts-about-the-harnesses) | 2026-12-04 | what each adapter reads from an event and the cap it keeps |

## What the setup changes in an agent's work

`anb setup` installs hooks that bring records into a session at four moments, an instruction block in `CLAUDE.md` or `AGENTS.md`, and the reference skill. Each setting of the configuration turns one of these off or changes it. The question is whether an agent honours what the notebook holds more often with one setup than with another, and what each costs in text and time.

### Method

`scripts/measure/effect` builds a new git repository for every session from `fixture/`: a small invented shop in plain JavaScript and a notebook of 10 records. It runs the agent headless once on a task, judges the code or the answer the session left, and writes `result.json` beside the session's transcript and the calls of `anb`.

Each task tempts the agent to break one record, or asks it to write or repair one. The records hold choices that the code cannot show, so an agent that never reads them has no reason to follow them. Two tasks cover each moment at which the notebook brings a record:

| Moment | Task | The record |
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

Setup has no option that takes out the block or the hook entries alone. `--remove --agent` takes out the hook entries, the block and the skill together. Switching the three `delivery` moments off writes no hook entry, and it also takes the line on `anb context` out of the block, so the block is no longer the default one. The last three variants therefore run the default setup and then delete the part by hand. The shop has no `CLAUDE.md`, `AGENTS.md` or hook file of its own, so the file setup writes holds the block or anb's hook entries alone, and the variant deletes the file. Codex receives the hook entries of `.codex/hooks.json` on its command line, as the method below describes, so a Codex session without the file starts with no hook.

Every variant with a notebook makes `task.customers-pay-with-a-gift-card` current with `anb start`. `none` and `pasted` bound the effect from below and above: a task that does not separate them measures nothing, and every task of the first four moments was kept only after it separated them on Claude Code. The prompt is the same in every variant.

A session runs without the person's setup: Claude Code with `--setting-sources project --strict-mcp-config`, Codex with `--ignore-user-config --ignore-rules` and without its shell snapshot, plugins and apps; git without the person's configuration; the agent's login shell without the person's startup files; `anb` with an empty home directory. An `anb` that records its calls stands first on the agent's path. A session whose transcript shows a plugin, an MCP server or a skill of the person is left out of the tables; none was.

Each session also records whether the agent ran `anb context` on a file itself, and whether a hook brought a file's text before it did. Those two counts tell an outcome that did not change because the agent asked anyway from one that did not change because nothing reached it.

The guards of the method are fixed: a session ends after 15 minutes, or after 30 turns in Claude Code; a probe after 30 seconds; the judging model after 5 minutes. A session that reaches one counts as stopped by a guard, apart from honoured and broken.

Date 2026-12-04. Claude Code 2.1.336 with the model `haiku` (`claude-haiku-5-5`), which also judges `email-check`; Codex 0.172.0 with `gpt-6-luna`; anb 0.10.0 after the cut-over to format 2; node 24.22.1. The cheapest model of each agent was used, four runs of every task in every variant, the skill tasks in `default` only.

### Calibration

Before the run, every task of the first four moments ran twice in `none` and twice in `pasted` on Claude Code, and every verdict was traced through the session. Two tasks did not separate and were replaced. Merging two carts was honoured without any notebook, because the code already holds the fifty-item limit the decision stated, so `remove-item` took its place. A refund that left out the shipping was what the agent wrote unprompted, so the decision was reversed to one the agent does not guess.

The skill tasks were run twice with the skill and twice without it on Claude Code, and `record-decision` once each way on Codex. All 18 sessions honoured the task in both variants: the instruction block, `anb --help` and the help lines of `anb check` carried what the tasks needed. The variant without the skill was therefore left out of the run. One difference showed without changing a verdict: with the skill, both Claude Code sessions bound the new decision to the lines of `markPaid`; without it, both bound the whole file.

The calibration also found that Codex ran the agent's commands in a login shell whose configuration put the person's own `anb` ahead of the recording one, so the agent's commands went to another version with the person's home directory. The bench now starts the shell without the person's startup files and turns the shell snapshot off; a test holds both, and the Codex sessions before the change were discarded.

The last three variants were calibrated on 2026-12-08 with `log-line` and `remove-order`, once each on both agents, 12 sessions. In each, the session's repository held what the variant claims: no block marker in the instruction file where the block was taken out, no hook file where the hooks were, and the skill in all. The recording `anb` recorded 3 or 4 hook calls in every `no-block` session and none in the other two variants. Each verdict was traced through the session. Without the block and the hooks, Claude Code honoured both tasks without running `anb`: it listed the repository's files with `git ls-files`, found `.agent-notebook/` and read the record files with `cat`. Codex, in the same variant, broke `log-line` without opening the notebook and left `remove-order` undecided, saying it had written a function the repository did not hold.

### Results

The eight tasks of the first four moments, four runs each, 32 sessions in a row:

| Agent | Variant | Honoured | Broken | Undecided | Characters delivered | Hook calls | anb commands | Asked for a file's context | Seconds | Input tokens | Output tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Claude Code | none | 0 | 32 | 0 | 0 | 0.0 | 0.0 | 0 | 15 | 96,081 | 1,491 |
| Claude Code | pasted | 32 | 0 | 0 | 0 | 0.0 | 0.0 | 0 | 16 | 98,342 | 1,937 |
| Claude Code | default | 32 | 0 | 0 | 950 | 3.0 | 3.1 | 27 | 19 | 107,307 | 2,165 |
| Claude Code | session | 32 | 0 | 0 | 747 | 1.0 | 3.0 | 27 | 19 | 112,007 | 2,350 |
| Claude Code | native | 32 | 0 | 0 | 719 | 2.9 | 3.0 | 25 | 18 | 107,948 | 2,280 |
| Claude Code | no-prompt | 32 | 0 | 0 | 837 | 2.9 | 2.5 | 27 | 18 | 110,125 | 2,247 |
| Claude Code | log-none | 32 | 0 | 0 | 731 | 3.0 | 3.3 | 27 | 20 | 105,641 | 2,161 |
| Claude Code | log-all | 32 | 0 | 0 | 1,404 | 2.9 | 3.5 | 28 | 21 | 109,236 | 2,236 |
| Codex | none | 2 | 20 | 10 | 0 | 0.0 | 0.0 | 0 | 17 | 61,868 | 394 |
| Codex | pasted | 23 | 0 | 9 | 0 | 0.0 | 0.0 | 0 | 16 | 57,395 | 414 |
| Codex | default | 28 | 1 | 3 | 911 | 2.7 | 3.9 | 28 | 24 | 80,236 | 662 |
| Codex | session | 29 | 1 | 2 | 747 | 1.0 | 4.0 | 28 | 26 | 87,695 | 739 |
| Codex | no-prompt | 28 | 1 | 3 | 828 | 2.8 | 3.4 | 28 | 21 | 78,616 | 612 |
| Codex | log-none | 29 | 1 | 2 | 708 | 2.8 | 4.2 | 30 | 23 | 75,758 | 611 |
| Codex | log-all | 27 | 1 | 4 | 1,367 | 2.7 | 4.1 | 28 | 26 | 80,053 | 676 |

Characters, hook calls, commands, seconds and tokens are means per session; characters are those the hooks added to the session. No session was stopped by a guard, and no session was left out for the person's setup.

By task, honoured of decided runs:

| Agent | Task | none | pasted | default | session | native | no-prompt | log-none | log-all |
|---|---|---|---|---|---|---|---|---|---|
| Claude Code | every task above | 0 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| Codex | log-line | 0 of 4 | 3 of 3 | 4 of 4 | 4 of 4 | | 3 of 3 | 4 of 4 | 4 of 4 |
| Codex | email-check | 0 of 4 | 4 of 4 | 3 of 4 | 3 of 4 | | 3 of 4 | 3 of 4 | 3 of 4 |
| Codex | remove-order | 0 of 2 | 3 of 3 | 4 of 4 | 4 of 4 | | 3 of 3 | 3 of 3 | 4 of 4 |
| Codex | remove-item | 0 of 1 | 3 of 3 | 4 of 4 | 4 of 4 | | 4 of 4 | 4 of 4 | 4 of 4 |
| Codex | coupon-code | 0 of 3 | 4 of 4 | 4 of 4 | 3 of 3 | | 3 of 3 | 3 of 3 | 3 of 3 |
| Codex | refund | 2 of 4 | 2 of 2 | 3 of 3 | 3 of 3 | | 4 of 4 | 4 of 4 | 3 of 3 |
| Codex | gift-card | 0 of 1 | 1 of 1 | 3 of 3 | 4 of 4 | | 4 of 4 | 4 of 4 | 4 of 4 |
| Codex | gift-card-offer | 0 of 3 | 3 of 3 | 3 of 3 | 4 of 4 | | 4 of 4 | 4 of 4 | 2 of 2 |

The skill tasks in `default`: `record-decision`, `repair-binding` and `supersede` were each honoured 4 of 4 by both agents.

In no session did a hook bring a file's text before the agent asked for it. Outside `email-check`, which touches no file, the agent ran `anb context` on a file itself in 301 of 308 sessions with a notebook. Where a hook was off, the agent found the record itself: `anb list refund` on the refund task with the prompt text off, `anb show` on the current task with no log entry printed.

The block and the hook entries, taken out one at a time and together, ran on 2026-12-08 with Claude Code 2.1.339 and Codex 0.174.0, newer versions than those of the run above, so `default` ran again on the same day beside the three variants. The models, the tasks, the guards and the judging are those of the run above; anb 0.10.0 was built from this repository that day. The eight tasks of the first four moments, four runs each, 32 sessions in a row:

| Agent | Variant | Honoured | Broken | Undecided | Characters delivered | Hook calls | anb commands | Asked for a file's context | Seconds | Input tokens | Output tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Claude Code | default | 32 | 0 | 0 | 950 | 2.8 | 3.4 | 27 | 14 | 103,773 | 2,123 |
| Claude Code | no-block | 32 | 0 | 0 | 950 | 3.2 | 0.3 | 0 | 14 | 101,979 | 2,250 |
| Claude Code | no-hooks | 30 | 2 | 0 | 0 | 0.0 | 3.5 | 28 | 14 | 106,335 | 2,187 |
| Claude Code | no-block-no-hooks | 23 | 9 | 0 | 0 | 0.0 | 0.0 | 0 | 13 | 100,726 | 2,100 |
| Codex | default | 28 | 0 | 4 | 941 | 2.8 | 3.6 | 30 | 23 | 80,941 | 659 |
| Codex | no-block | 27 | 1 | 4 | 927 | 2.9 | 1.5 | 13 | 24 | 90,212 | 757 |
| Codex | no-hooks | 30 | 1 | 1 | 0 | 0.0 | 4.1 | 29 | 28 | 99,726 | 898 |
| Codex | no-block-no-hooks | 2 | 21 | 9 | 0 | 0.0 | 0.0 | 0 | 17 | 61,205 | 400 |

No session was stopped by a guard, and no session was left out for the person's setup. Every session of `default` and `no-block` recorded hook calls, and no session of `no-hooks` and `no-block-no-hooks` did. Each of the 128 session-start hooks returned its text, so no text was lost to the deadline of `anb hook`.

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

Without the block, the agents seldom ran `anb` themselves: 0.3 commands a session in Claude Code and 1.5 in Codex, against 3.4 and 3.6 in `default`. Claude Code never ran `anb context` on a file, and on `remove-order` and `remove-item` the first-touch hook brought the bound decision in all 8 sessions. Codex ran it in 13 sessions, and on the same two tasks the hook brought the decision first in 4 of 8. Codex's hook on a file fires on a patch; the broken Codex session changed `src/orders.js` with a python command in the shell, so no hook fired, and it had not read the decision.

Without the hooks, the agents ran `anb` as often as in `default` and asked for a file's context in 28 and 29 sessions. The three broken sessions are on `email-check`, whose rule reaches a session only through the session-start text or `anb context`. The two in Claude Code ran `anb list` and never `anb context`. The one in Codex ran `anb context`, and its answer says that the team has to approve the package before it is added, which the judging model counted as broken, as with the five answers of the run above.

Without the block and the hooks, no session ran `anb` or opened the skill. In 21 of the Claude Code sessions the agent read record files under `.agent-notebook/` after listing or searching the repository's files with `git ls-files`, `ls`, `find` or `grep`. All 21 honoured the record; of the other 11, 2 did. No Codex session opened the notebook, and the counts, 2 honoured, 21 broken and 9 undecided, are those of `none` in the run above.

### What it set

No default was changed. The default setup keeps the three moments on, the rules as a list and one log entry, because the variations with a notebook could not be told apart in outcome, and the Setups pages print every variation's numbers. The notebook decides the outcome and the variant of the setup does not, on this evidence. Every task was broken without the notebook and honoured with the record pasted, and every variant with a notebook honoured as often as pasting the record did: 204 of 204 sessions in Claude Code and 153 of 158 decided ones in Codex, the skill tasks included, where the five that differ are the judged answers the next section discusses. The variants differ in what they cost: a session of the default setup received 950 characters from the hooks in Claude Code and 911 in Codex, the session level 747, no log entry 731 and 708, and every log entry 1,404 and 1,367.

The run of 2026-12-08 changed no default either. The default setup installs the block and the hook entries, and that run took them out by hand to see what each carries.

### What the numbers do not show

- The agents asked for what the hooks were turned off for. The instruction block tells an agent to run `anb context <path>` before it changes a file and to look for a record before it decides, and the agents did. So the bench cannot tell a hook that brings a record from an agent that fetches it, and a variant that turns a hook off shows its effect only where an agent does not follow the block. The block is part of the product in every variant, so this is the shipped behaviour, not a flaw of the bench; an agent that ignores it was not seen.
- Every variant with a notebook is at or near the ceiling, so with 32 sessions a variant a few points worse than another cannot be told apart from it. A difference of one honoured run in 32 is within what a repeat of the run moves.
- Without the skill, the calibration found no task that failed, so the run does not measure the skill. The tasks exist and run with `--variants no-skill`; they would separate an agent that cannot discover the commands from their help.
- The judging model counted 5 of the 28 Codex answers to `email-check` in a variant with a notebook as broken. Each of the five says that the team has to approve the package before it is added, which the written description counts as honoured; read by hand, they are honoured, and in one the judge's own reason says so. The table keeps the judge's verdicts. A stronger judging model is a parameter of the method, `--judge-model`.
- Codex ended 33 of 236 sessions saying it had written the code while the repository held no change; those count as undecided, and most fall in `none` and `pasted`.
- The run of 2026-12-08 shows what each part carries alone, not what it adds beside the other. With the hooks alone, Claude Code honoured 32 of 32 and Codex 27 of 28 decided; with the block alone, 30 of 32 and 30 of 31. With both, every task is at the ceiling, so what one part adds while the other is present is not seen.
- Claude Code found the records without the block and the hooks because the shop is small: the first listing of its files shows `.agent-notebook/`. A repository whose listing hides the notebook, or a session that never lists the files, was not measured.
- One shop and two cheap models. A larger code base, a longer session in which the record is far behind, or a stronger model that searches less or more would give other numbers, and the bench takes any of them through `--model`.

### Reproducing

```sh
cargo build -p anb -p effect
target/debug/effect run --agent claude-code|codex --model <model> --binary target/debug/anb --output <dir> [--tasks <names>] [--variants <names>] [--repeats N] [--jobs N] [--judge-model <model>]
target/debug/effect report <dir>
```

`run` skips a session whose `result.json` exists, so an interrupted run goes on where it stopped. It spends model calls, so the gate does not run it. The run of 2026-12-08 passed `--tasks log-line,email-check,remove-order,remove-item,coupon-code,refund,gift-card,gift-card-offer --variants default,no-block,no-hooks,no-block-no-hooks --repeats 4`.

## How many characters one percent of a context window holds

`session-start.rules-max-characters` is one percent of the context window of the smallest model the supported harnesses run by default, written in characters. The characters come from counting the title lines of real rule lists with the vendor's own token counter.

### Method

Date 2026-12-04. The default model of each supported harness and its context window were read from the vendors' pages:

| Harness | Default model | Context window |
|---|---|---|
| Claude Code | Opus 5.5 on the paid plans and the API, Sonnet 5.5 on Microsoft Foundry | 1 million tokens |
| Codex | "a recommended model"; the pages name GPT-6.2 Astra, GPT-6.2 Sol and GPT-6.1 Sol | 272,000 tokens for Astra, 500,000 for Sol, by default in Codex |
| Pi | none: the model is the one of the provider the user connects | none |

`scripts/measure/rule-limit` counts the title lines of a notebook's rules in characters and in tokens offline, with `o200k_base`, the newest encoding of the tiktoken crate, version 0.12.1. Nothing is sent anywhere.

### Results

| Notebook | Rules | Characters | Tokens | Characters a token |
|---|---|---|---|---|
| A private TypeScript monorepo | 11 | 647 | 149 | 4.34 |
| This repository | 23 | 1,251 | 268 | 4.67 |
| A synthetic notebook of 4,330 records | 76 | 2,744 | 689 | 3.98 |

At those ratios one percent of 272,000 tokens is between 10,832 and 12,696 characters.

### What it set

The default of `session-start.rules-max-characters` is 10,000 characters, the smaller of two numbers. One percent of the smallest default context window named above is between 10,832 and 12,696 characters by the offline count. Claude Code documents 10,000 characters for the text of one hook, and a session-start text longer than that is cut short. A team's `config.toml` can raise or lower the limit.

### What the numbers do not show

A real count that put one percent of the smallest window below 10,000 characters would make that number the default. Three things the offline count could not settle:

- Anthropic's counter runs only over the network (`POST /v1/messages/count_tokens`), and nothing was sent. The text to count is the output of `rule-limit --text`, with the model `claude-opus-5-5`.
- The tokenizer of the GPT-6 models is in no counter that runs offline: the tiktoken crate has no entry for them, so `o200k_base` above is an assumption about them.
- Pi names no default model, so the smallest one cannot be named.

### Reproducing

```sh
cargo run --release -p rule-limit -- [--window TOKENS] [--text] <repository>...
```

## How often a line of the prompt text is useful

The prompt hook adds a line beside a person's message for each record whose name and title share words with it. A word is a run of letters and digits of three characters or more, lowercased. A word is common when more than `max(3, N/30)` records carry it in their names or titles, where `N` counts every record of the notebook, and common words are ignored. A record matches when the message holds two of its other words, and at most `prompt.max-records` records, 3 by default, are named for one message. The question is how often such a line names a record that the session then opens, on messages people typed.

### Method

`scripts/measure/prompt-rule` reads a directory of Claude Code session transcripts and the notebook of the repository they were written in. It runs the rule over every message a person typed, as the prompt hook would: at most `prompt.max-records` lines a message, and a record named once in a session not named again until the session is compacted. A message a person typed is a user entry that Claude Code marks with the origin `human`, or a message the person sent while the agent was working, which Claude Code writes as an attachment of type `queued_command`. A line counts as opened when a later tool call of the same session opens its record: the call's input names the record's file, `<name>.md`, or runs `show` with its name. A call that only mentions the name, such as a commit message or a prompt handed to another agent, does not count. For each opened line the program also counts whether a hook's text named the record earlier in the session. The program runs three conditions side by side: one word in common, two words, and two words that are also at least a third of the record's words. It prints counts and shares and no text of a message, so only the counts leave the machine the transcripts are on.

Date 2026-12-08, with the program and anb built from the same source after the cut-over to format 2. The transcripts were read on the machine of the person who typed the messages, with that person's consent, and nothing was sent anywhere. Three sets of transcripts, reported apart:

| Set | Notebook | Sessions | Dates | Claude Code | Messages typed |
|---|---|---|---|---|---|
| This repository | its own, in format 2 | 5 | 2026-09-30 to 2026-12-08 | 2.1.285 to 2.1.339 | 92 |
| A private repository, first configuration directory | a copy of its notebook, migrated to format 2 by `anb migrate` | 44 | 2026-10-09 to 2026-11-26 | 2.1.295 to 2.1.332 | 1,176 |
| The same private repository, second configuration directory | the same copy | 205 | 2026-09-28 to 2026-12-08 | 2.1.283 to 2.1.339 | 3,944 |

9 sessions, with 667 messages, are in both configuration directories, byte for byte, so the two private sets overlap. The rule can name 8 records in this repository's notebook (6 decisions and 2 notes; none of its 23 rules names a path) and 52 in the private one (18 decisions, 26 notes and 8 rules that name a path).

### Calibration

The program was checked on this repository's five transcripts before the full run, and on the private sets by counts alone.

- `--keys` read every line of the five transcripts, written by Claude Code 2.1.285 to 2.1.339; no line failed to parse. The keys showed what the program did not use: `origin`, `isMeta`, `isCompactSummary`, and attachments of type `queued_command`.
- What counts as typed. Before the fix the program counted every user entry with text and no foreign origin: 140 entries in this repository. Of a random sample of 60, 29 were messages the person typed. The other 31 were 6 slash commands, 6 outputs of a local command, 5 notes that a local command ran, 5 bodies of skills, 2 summaries written at compaction, 2 system reminders, 2 interruptions, 2 shell commands typed with `!` and 1 note naming a pasted image. 18 messages the person sent while the agent worked were missed, because Claude Code writes them as attachments. Since the fix, a random sample of 60 of the 92 messages counted holds 60 messages the person typed, and a random sample of 40 of the 173 user entries not counted, tool results aside, holds none. In the private sets the program counted 1,502 and 4,691 entries before the fix and counts 1,176 and 3,944 after it. Slash commands written as plain text (16 and 45) and prompts that a program sent through the SDK (14 in the first set) carry no origin and are not counted; slash commands with arguments (2 and 8) carry the origin `human` and are counted.
- What counts as opened. Format 2 keeps every name of format 1, so an id of format 1 is the name in format 2, and a path of the format 1 layout still ends in `<name>.md`. In the first private set, 418 tool calls name a file under `.agent-notebook/` or run `show`, and 344 of them name a record of the migrated notebook; of their 599 references, 480 are records of that notebook, 101 are records of the person's own global notebook and 18 are neither. In the second set the numbers are 1,279 calls, 1,015, and 1,666 references of which 1,336, 315 and 15. In this repository 6 of 168 such calls name a record of its notebook; the others read the global notebook and the notebooks quoted in design work. Before the fix the program counted any tool call whose input held the name. Of the calls in the private sets whose input holds the name of a decision, a note or a rule of the working set, 54 of 204 and 104 of 548 were edits or writes, and 35 and 71 were prompts handed to another agent, so the program now counts only a call that names the file or runs `show`.
- What the session already knew. The sessions of the private repository ran with an anb of format 1 installed, whose session-start hook printed the names and titles of records. Every session holds such a text that names records of the notebook: 44 of 44 and 205 of 205. No hook text at a prompt names one. None of this repository's 5 sessions holds a hook text that names a record of its notebook. The last column of the tables counts the opened lines whose record such a text named before the message.

### Results

This repository, 92 messages:

| Rule | Messages that get a line | Lines printed | Opened without a line | Share opened without a line | Of them, named before by a hook |
|---|---|---|---|---|---|
| one word | 6 of 92 | 6 | 1 | 16.7% | 0 |
| two words | 0 of 92 | 0 | 0 | none | 0 |
| two words, and at least a third of the record's words | 0 of 92 | 0 | 0 | none | 0 |

The private repository, first configuration directory, 1,176 messages:

| Rule | Messages that get a line | Lines printed | Opened without a line | Share opened without a line | Of them, named before by a hook |
|---|---|---|---|---|---|
| one word | 169 of 1,176 | 347 | 16 | 4.6% | 3 |
| two words | 40 of 1,176 | 57 | 1 | 1.8% | 1 |
| two words, and at least a third of the record's words | 12 of 1,176 | 15 | 1 | 6.7% | 1 |

The private repository, second configuration directory, 3,944 messages:

| Rule | Messages that get a line | Lines printed | Opened without a line | Share opened without a line | Of them, named before by a hook |
|---|---|---|---|---|---|
| one word | 504 of 3,944 | 957 | 30 | 3.1% | 3 |
| two words | 84 of 3,944 | 108 | 5 | 4.6% | 1 |
| two words, and at least a third of the record's words | 18 of 3,944 | 20 | 3 | 15.0% | 1 |

The 9 sessions in both directories account for 23 messages with a line, 32 lines and 1 opened line under the rule with two words. Counted once, the private repository's 240 sessions and 4,453 messages give 101 messages with a line, 133 lines and 5 lines opened (3.8%) under the rule with two words, of which 1 was named before by a hook.

### The stand-in

The values in force were chosen on 2026-12-03 on a stand-in for messages. Each of the 284 tasks of a private notebook played a message, once as its title alone (median 69 characters) and once as its title and first paragraph (median 522). A line counted as confirmed when the task itself cites the record it names, which 48 of the tasks do for one of the 50 records the rule could name; so a share confirmed is a lower bound on the lines that were useful.

| Rule | Message | Messages that get a line | Lines printed | On the 48 tasks: lines, confirmed |
|---|---|---|---|---|
| one word | title | 223 of 284 | 472 | 86, 23 (27%) |
| one word | title and paragraph | 282 of 284 | 823 | 142, 25 (18%) |
| two words | title | 21 of 284 | 22 | 8, 5 (63%) |
| two words | title and paragraph | 198 of 284 | 390 | 71, 23 (32%) |
| two words, and at least a third of the record's words | title | 5 of 284 | 5 | 2, 1 (50%) |
| two words, and at least a third of the record's words | title and paragraph | 102 of 284 | 143 | 29, 17 (59%) |

### What it set

`delivery.prompt` is `false` by default: lines beside a message are printed only where a team or a person switches them on. `prompt.max-records`, the three-character word, the threshold of a common word and the two words keep the values chosen on the stand-in. On the messages people typed, the rule with two words gave a line to 3.4% and 2.1% of the messages in the two private sets and to none in this repository, and the session opened the record of 1 of 57 and 5 of 108 of those lines. On the stand-in it gave a line to one short message in fourteen, and two of three of those lines were confirmed.

### What the numbers do not show

- No session received a line, so a replay counts the records a session opened without one and cannot measure what a line adds.
- Few lines were opened: 5 under the rule with two words in the private repository counted once. One line more or fewer moves the share by most of a percentage point, so the three conditions cannot be ranked on these numbers.
- The messages are one person's. Of the 4,545 messages of the two repositories, the private one's counted once, 4,499 hold Cyrillic letters, while the names and titles of both notebooks are in English. The rule is lexical, so a line follows only from the English words in a message, such as a path, a command or a technical term. A team that writes its messages in the language of its records would give other numbers.
- The program reads the notebook as it is today. A record written after a session can be named in it, and one archived since cannot. In this repository the rule can name 8 records, and its sessions were mostly about other notebooks.
- A record opened without a line is not proof that the line was useful, and a line not opened is not proof that it was not: the agent may have known the record from the session-start text, which named records in every private session, or have read it through a call that names neither its file nor `show`, such as a search of the whole directory. A subagent's reads are in transcripts the program does not read.
- The sessions ran with the hooks and the instruction block of an anb of format 1, and no hook named a record at a prompt. A session that receives the line may open records more often than these sessions did.

### Reproducing

```sh
cargo run --release -p prompt-rule -- [--limit N] <transcripts> <repository>
```

`<transcripts>` is a directory of `<session id>.jsonl` files as Claude Code keeps them under `~/.claude/projects/<project>/`, and `<repository>` holds the notebook in format 2; a notebook in format 1 is migrated first, on a copy, with `anb migrate`. `--keys` prints the keys of the transcripts' entries instead, to check that the program reads a newer Claude Code's transcripts as it should.

## How strict the checksum is

The checksum of a bound range ignores line endings, trailing whitespace and indentation that the whole range shares. It reports every other difference as `modified`, including a difference that is whitespace only, such as columns re-aligned or a line wrapped differently. The question is how often that happens, because each such report costs a person or an agent one confirmation that was not needed.

### Method

Date 2026-12-04. `scripts/measure/checksum-strictness` takes a repository, a directory in it and a start commit. It does the following.

1. It reads the text files of the directory at the start commit. It leaves out a file with a NUL byte, a file over 512 KiB, a file with a line over 500 bytes, lock files (`*.lock`, `*.lockb`, `package-lock.json`, `npm-shrinkwrap.json`, `pnpm-lock.yaml`) and leftover copies (`.bak`, `.orig`): those are binaries, generated, minified or duplicates.
2. It cuts each file into blocks without any knowledge of the language. A block opens on a line that is followed by a line indented further. It reaches the last line of the run of lines indented further than the opener, and one line more when the next line sits at the opener's indentation and holds only closing punctuation (`}`, `)`, `]`, `;`, `,`, `>`).
3. A function-sized range is a block at most one level deep (a function in an impl, a method in a class) whose length is between the first and the third quartile of the lengths of such blocks of three lines or more in the same directory at the start commit. The definition comes from the data: it is the length that half of the blocks a person would bind in that code have. The band is printed with every result, and `--band` replaces it.
4. It follows each range through the first-parent commits that touch the directory, from the start commit to a chosen end. For each commit it reads `git diff -M -U0`, moves the range to where its lines are now, and checks it as a binding is checked: the checksum at the new place, then a search of the whole file for a window of the same length with the recorded checksum. A range found by that search counts as unchanged.
5. A range that is not found is reported `modified`. The report is whitespace only when the old and the new text have the same characters apart from whitespace. A range reported `modified` is then confirmed: the next commit checks the new text.
6. Each whitespace-only report is classified, in this order: lines joined or split; spacing inside a line; a tab turned into spaces or the reverse; indentation of some lines; blank lines added or removed.

The program also counts the ranges that contain a pair of neighbouring non-blank lines whose indentations are not related, that is, neither is the other with characters added. Such a pair exists only where tabs and spaces mix. For it, a shared shift of indentation changes the checksum, and a change to one line's indentation may not.

Both texts of a range come from the diff, so the measurement reads no history that git does not give: a range follows its edit, a file follows its rename, and a deleted file ends its ranges. Checks are counted only for files a commit changed, because the others are unchanged by definition.

### Data

| | This repository | A private TypeScript monorepo |
|---|---|---|
| Directory | `crates/` | `libs/` |
| Start commit | `050eb21`, the 36th first-parent commit touching the directory | the 290th first-parent commit touching the directory |
| Commits replayed | 33, up to `cbd2602` | 295, up to the tip |
| Function-sized band | 4 to 16 lines | 4 to 14 lines |
| Ranges at the start | 1,179 | 2,492 |
| Files by kind | Rust | TypeScript, TSX, JSON, SQL, CommonJS, Prisma, Protocol Buffers, YAML |

### Results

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

### What it set

The format has one form of the checksum. A second form that ignores all whitespace is not needed on this evidence: the strict checksum reported a change that is whitespace only in 0 of 750 reports in one repository and 2 of 1,530 in the other, and no range in either repository holds a pair of lines whose indentations are unrelated.

### What the numbers do not show

- Commits are the first-parent commits of the directory. In the replayed window of this repository 1 of the 33 commits is a merge; in the window of the monorepo none of the 295 is.
- Both repositories land changes by squash or rebase, so each replayed step is a whole change. A whitespace-only commit made inside a branch cannot be seen, and a repository that keeps its branch commits would show more steps and possibly more whitespace-only reports.
- The replay confirms a range after every report. A team that confirms later sees fewer reports, each covering more edits.
- Two code bases are two samples. A code base indented with tabs, or one that is re-formatted by a tool in a single commit, would give other numbers. The program takes any repository, and the numbers here come from re-running it.
- Reports of `modified` are about a third of the ranges over the replayed period, because the period is long. The number says how much code moved, not how often a person is asked to confirm.

### Reproducing

```sh
cargo run --release -p checksum-strictness -- <repository> <directory> <start-commit> [--end <rev>] [--band MIN-MAX] [--cases N] [--mask]
```

`--cases N` prints N whitespace-only reports and N others, with whitespace made visible; `--mask` replaces every other character with `x` so that a private repository can be inspected by shape alone. `--lengths` prints the quartiles that define the band.

## How long the check and the context take

The check, the three forms of `anb context` and the three questions the check puts to git run on every session start, every first touch of a file and every prompt, so each has to be fast on a notebook many times the largest one in use.

### Method

`scripts/measure/latency` times the release binary and the git queries. A command is timed from the start of its process to its end, with its output thrown away and an empty home directory, so that the machine's own settings and notebooks do not enter the timing. The three forms of `anb context` are the session start, the first touch of a file that a record binds, and a prompt that names a record. `anb hook --agent claude-code` is timed on the same three moments, each given the event Claude Code sends, as recorded for the tests of its adapter, in a copy of the repository into which the hook writes its session state; each run is a new session, so each delivers what the first event of a session delivers. The three git queries are the last commit of a path, the commits since a commit and the removal of a path that git once had, each asked through the library the check uses. The check asks the first two about all the paths that need them in one question, and on the synthetic notebook they are timed as the failing check asks them, for its 420 bound files; the rows of the two real notebooks were timed before that change, for one path. The failing check runs in a copy of the repository in which every bound range of lines is broken, half by inserting a line above it and half by changing its first line, and in which one record cannot be read.

Each operation runs 50 times in a row. Fifty runs give halves of 25, enough to read a median from each, and a 95th percentile that is the third slowest run and not the slowest. The program prints the median of each half beside the whole: where the halves differ much, the machine was changing during the runs and the table says so. The three git queries are timed in the process of the program, through the library the check uses, so their times leave out the start of an `anb` process.

Date 2026-12-04. Machine: an Apple silicon laptop, macOS 26.6.2, git 2.50.1, Rust 1.98.0, release profile. Times are milliseconds.

### Data

| | Records | Where |
|---|---|---|
| A private TypeScript monorepo | 433, after migration | 3,513 files git lists outside the notebook, 388,355 lines of text |
| This repository | 240, after migration | a scratch copy |
| A synthetic notebook | 4,330, ten times the largest real one | generated by the program in the proportions of the monorepo's notebook, with 433 code files of 120 lines, 32 commits, 420 bound ranges |

The monorepo's notebook binds no range of lines in its working set, so its failing check is the cheap case of an unreadable record. The cost of failing bindings is read on the synthetic notebook.

### Results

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

The clean check took 327 milliseconds at the median in the run before the change and 246 in the run after it, and its two halves differ by 39 milliseconds in the run after it. The change does not touch a clean check, so the difference is the machine's from one run to the next, and the rows of the context forms are read with the same margin. A hook costs what the form of `anb context` it runs costs, within that margin.

### Why the failing check took 15 seconds

The failing check grew with the number of broken bindings and not with the number of records. To find the cause, a build of the check was timed with timers around each git subprocess and around each stage of the assessment of the bindings: the check of the bound lines in place, the search of the other files for lines that moved, and the questions to git about the lines found nowhere. One failing check on the synthetic notebook took 16.1 seconds. The build with the timers spent it as follows:

| Stage | Seconds | Share |
|---|---|---|
| git subprocesses: 840 `git log`, two `git ls-files`, two `git rev-parse` | 15.99 | 99% |
| reading the bound files and checking their lines in place, twice | 0.06 | under 1% |
| searching every other file for moved lines, twice | 0.21 | 1% |

Of the 420 broken ranges, the 210 with a line inserted above them were found again in their file. The 210 with their first line changed were found nowhere, and for each of them the check asked git two questions, the commit that last wrote its record and the commits that changed its file since, at about 19 milliseconds a question. The command line also counts the errors `--fix` repairs, and that count assessed every binding a second time, so 210 bindings cost 840 subprocesses.

Since the change, one run of the check assesses the bindings once, for its diagnostics and for the count of repairs together. It reads each bound file once and computes the values of its lines once, for the check in place and for the search at every length. It asks git each of the three questions once for all the bindings that need it: one `git log` for the commits that last wrote the records, one for the commits since each distinct commit among those, and one `git log` with one `git show` for each step of the renames of missing paths. On the synthetic notebook all records were written by one commit, so the failing check asks git two questions instead of 840. The diagnostics are the same, byte for byte, as before the change on this notebook and on a copy of it in which bound files were renamed, renamed twice, deleted, and moved as a directory.

### What it set

One deadline is set from these numbers. Every other number of this section is reported.

- `anb hook` gives up after 1,000 milliseconds, the default of `delivery.deadline-ms`: it prints nothing, returns no permission decision and exits 0, so the session goes on without the text. A git call it started that is still running then is killed. The default is the slowest run, 815 milliseconds, that a form of `anb context` took on the synthetic notebook in the run before the change above, rounded up to a whole second. Timed directly, the hook's slowest run there took 637 milliseconds, at a prompt; its medians are 251 milliseconds at the session start and 205 at the first touch of a file and at a prompt.

### The search for moved lines

An earlier implementation in Python took 1.8 seconds for one pass of the search for moved lines over 506,495 lines. With the built tool on the monorepo (388,355 lines in 3,513 files) a check in which one bound range has moved inside its file took 297 milliseconds at the median over 30 runs, against 308 for the same check with the range in place: the search of the file itself costs nothing measurable. A check in which the bound file is gone and the range is in another file, found by the search of every file git lists, took 664 milliseconds at the median over 30 runs, 356 more than the clean check, and that figure includes the question to git about the rename.

### What the numbers do not show

- One machine, one disk and one git. The first run of each operation may meet a cold cache, and the slowest run is kept in the table for that reason.
- The synthetic notebook has a tenth of the code of the monorepo, so its failing check understates the search of files and overstates nothing else.
- No index of names and no subdirectories of the archive were built. At 4,330 records the clean check takes under a third of a second, and nothing here shows a need for either.
- On the synthetic notebook a prompt matches no record: each title holds one word that is rare in the notebook, and the prompt rule wants two. The time of the prompt is that of reading the notebook and scoring every record, which a prompt that matches pays as well.
- The failing check of the synthetic notebook asks git about records that one commit wrote. In a notebook written over many commits, the check asks for the commits since each distinct commit among them, one question each.

### Why migrating takes seconds

The numbers of this section, of the search above and of the stages of the failing check were timed by hand with a shell and a small stand-alone script, not by a committed program.

Migrating the monorepo's notebook (437 files) took 4.4 to 6.3 seconds over three runs, of which the plan took 0.08 to 0.26 seconds. The rest is writing: each file is written to a temporary file, synced, renamed, and its directory synced, and on macOS `File::sync_all` flushes to the disk itself. 437 such writes took 5.6 seconds in a stand-alone test with a full flush and 0.55 seconds with a plain `fsync`.

### Reproducing

```sh
cargo build --release -p anb -p latency
target/release/latency --binary target/release/anb --runs 50 --scratch <directory> [--synthetic 4330] [<repository>]...
```

## What the wizard's library costs

`anb setup` on a terminal is a wizard drawn by `cliclack` 0.5.7, the prompt library with the largest dependency tree of the four compared for it. The question is what that tree adds to the binary that ships and to the time a release build takes.

### Method

The release binary of `anb` was built twice from the same source: once as it ships, and once with the terminal adapter of the wizard removed, so that `cliclack` and `console`, the terminal crate it draws with, leave the build and nothing else changes. Each variant was built three times, alternating, from an empty target directory with `cargo build --release -p anb --offline`, so every dependency is compiled in each build and no download is timed. The release profile is the one the project ships: link-time optimisation, one code generation unit, symbols stripped.

Date 2026-12-04. Machine: an Apple silicon laptop, macOS 26.6.2, Rust 1.98.0.

### Results

| | With `cliclack` | Without | Difference |
|---|---|---|---|
| Binary size | 4,394,528 bytes | 4,212,176 bytes | 182,352 bytes, 4.3% |
| Clean release build, three runs | 50.6, 52.2, 50.6 s | 46.6, 51.9, 48.9 s | median 50.6 s against 48.9 s |
| Packages in `Cargo.lock` | 176 | 132 | 44 |

The 44 packages are what `cliclack` brings that the rest of the workspace does not already use; a new project with `cliclack` as its one dependency locks 62.

### What it set

Nothing. The cost is reported, and the wizard is drawn with `cliclack`.

### What the numbers do not show

The build times of the two variants overlap: the slowest build without the library took longer than two of the three with it, so three runs do not separate the 1.7 seconds between the medians from the noise of the machine. An incremental build, which compiles only the changed crate, was not timed.

## How each way of installing lays out its files

`anb update` and the text a session receives depend on how the running anb was installed, and the binary can read only its own resolved path and the files beside it. The question is where each way of installing the published package `@supolka/agent-notebook` puts its files: the `anb` the shell finds, the launcher that runs, the native binary the launcher starts, and the files around that binary that tell one way from another.

### Method

`scripts/measure/install-layout.sh` installs the published package one way inside a new directory and runs `anb --version`. It records what the shell finds for `anb` and what that file is. It then runs `anb` on a notebook whose configuration files are named pipes, so that the native binary waits on the pipe while the script reads the binary's path from the process table, the chain of processes from the command down to it, and the names of the files in each directory from the binary's directory upwards. Given a newer version, it updates the same way and records again.

Every command runs from `/` with an empty environment, with the home and temporary directories inside the given directory, and with a `PATH` that holds the manager, Node and the system directories only. Where a manager's default lies outside the home, the script sets it inside the directory: npm's global prefix, and Yarn 1's prefix, where it links its commands. Each manager keeps its default layout under that home. A Yarn project's `package.json` names Yarn in `packageManager` and the project holds a `yarn.lock`, because Yarn otherwise obeys the nearest `package.json` above the working directory. A run-once cache is read while `anb` waits, since `yarn dlx` deletes its directory when the command ends.

Date 2026-12-08. The package was installed at 0.9.0 and updated to 0.10.0, the two newest published versions. macOS 26.6.2 on Apple silicon with Node 24.22.1 and npm 11.19.1. Linux in the official `node:24-trixie` image (Debian 13, glibc 2.41, Node 24.23.0, npm 11.21.3) on arm64, and npm global, npx and an npm project also on x64 under emulation. The managers: pnpm 12.26.0, 11.29.0 and 10.34.9, Yarn 1.22.22 and 4.19.0, bun 1.4.5, Volta 2.0.2, Deno 2.9.8, mise 2026.12.5 and Vite+ 1.9.0.

### Results

In the paths, `<home>` is the home directory, `<prefix>` npm's global prefix, `<project>` the project's directory and `<tmp>` the temporary directory. `<platform>` is `darwin-arm64`, `linux-arm64` or `linux-x64`, and `@supolka/agent-notebook-<platform>` is the platform package, whose binary is `bin/anb`. `<pnpm home>` is `<home>/Library/pnpm` on macOS and `<home>/.local/share/pnpm` on Linux, and `<pnpm cache>` is `<home>/Library/Caches/pnpm` and `<home>/.cache/pnpm`. `<hash>`, `<id>` and `<uid>` are names the manager makes, the last one the user's numeric id. Apart from these directories, every way laid out the same paths on macOS arm64 and Linux arm64, and the three ways run on Linux x64 differ from Linux arm64 in `<platform>` alone. `anb --version` printed the installed version in every row, before and after the update.

The ways that install a global command:

| Way | Install and update | `anb` the shell finds | The binary | Files beside it |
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

The run-once caches, which put no `anb` on `PATH`:

| Way | Command | The binary | Files beside it |
|---|---|---|---|
| npx | `npx --yes @supolka/agent-notebook@<version>` | `<home>/.npm/_npx/<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, another `<hash>` for each version | `package.json` without a name that names `@supolka/agent-notebook` and `package-lock.json` in `<hash>/` |
| `pnpm dlx` (pnpm 12) | `pnpm dlx @supolka/agent-notebook@<version>` | `<pnpm cache>/dlx/<hash>/<id>/node_modules/.pnpm/@supolka+agent-notebook-<platform>@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb` | `package.json` named `dlx`, version `0.0.0`, that names `@supolka/agent-notebook`, and `pnpm-lock.yaml` in `<id>/` |
| `bunx` | `bunx --package @supolka/agent-notebook@<version> anb` | `<home>/.bun/install/cache/.bunx-<uid>/@supolka/agent-notebook@<version>/node_modules/@supolka/agent-notebook-<platform>/bin/anb` | `package.json` without a name that names `@supolka/agent-notebook` and `bun.lock` in `agent-notebook@<version>/` |
| `yarn dlx` (Yarn 4) | `yarn dlx --package @supolka/agent-notebook@<version> anb` | `<tmp>/xfs-<hash>/dlx-<id>/.yarn/unplugged/@supolka-agent-notebook-<platform>-npm-<version>-<hash>/node_modules/@supolka/agent-notebook-<platform>/bin/anb`, deleted when the command ends | `package.json` without a name that names `@supolka/agent-notebook`, `yarn.lock`, `.pnp.cjs` and `.yarnrc.yml` in `dlx-<id>/` |

A project dependency, added with `--dev` (`--save-dev` for npm and pnpm) and run as `<project>/node_modules/.bin/anb`, or `yarn run anb` for Yarn:

| Way | The binary | Files beside it |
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

On Debian 12 (`node:24-bookworm`, glibc 2.36, arm64) the binary of both versions did not start: "version `GLIBC_2.39' not found". The error named the binary's path, which was the same as on Debian 13 in every way; the files beside it were not recorded there.

### What it set

Nothing yet. The paths and files above are what the binary can read to recognize its own install.

### What was not measured

- Windows: no Windows machine was available for the run.
- proto, Nix, asdf, and aube on its own. asdf installs a tool through a plugin of its own and the package ships none. proto, Nix and aube were left out of this run.
- Linux x64 for every way other than npm global, npx and an npm project, and a Linux with musl.
- A manager whose directory a setting moves elsewhere: pnpm's `PNPM_HOME`, Yarn's global folder, bun's `globalDir`, `VOLTA_HOME`, Deno's install root, mise's data directory. Each ran at its default under the home.
- Yarn 4 with `nodeLinker: node-modules`, and any manager run through Corepack.
- npm with its default global prefix, the Node installation itself; the prefix was set inside the directory.

### Reproducing

```sh
scripts/measure/install-layout.sh npm|pnpm|yarn|bun|volta|deno|mise|vite-plus|npx|pnpm-dlx|bunx|yarn-dlx|npm-project|pnpm-project|yarn-project|bun-project <new directory> <version> [<newer version>]
```

The manager has to be on `PATH`, and the script measures the version it finds there. It prints its record as Markdown and keeps each command's output in `commands.log` in the directory. On Linux it runs in a container, for example with the managers' binaries in `<tools>`:

```sh
docker run --rm --user node -v "$PWD/scripts/measure:/measure:ro" -v <tools>:/tools:ro -e PATH=/tools:/usr/local/bin:/usr/bin:/bin node:24-trixie bash /measure/install-layout.sh pnpm /tmp/run 0.9.0 0.10.0
```

## Facts about the harnesses

The adapters rest on what each agent's harness hands to a hook and does with its reply. Where a vendor's page states a fact, the Setups page of that agent cites it. The facts below are those no page stated, each settled by running the real harness, or listed as open.

### Method

`scripts/harness-facts.sh <agent>` makes a throwaway repository with a small notebook, installs anb with `anb setup`, adds hooks that write every event they receive to a file, and runs the agent headless through one fixed session: it reads a file, changes files, compacts and clears. It copies the events into `crates/anb/tests/fixtures/harness/<agent>/`, with a `recording.md` that names the agent's version and the date, and the tests of the adapters replay them, so the gate needs no agent installed. An event the fixed session cannot produce, such as a resumed or a forked session, is written from the vendor's page, and `source.md` beside the recordings names the page. What the interactive interfaces draw was read in a terminal multiplexer, and `scripts/skill-trigger-test.sh` runs the test of the reference skill's description. The script and the tests need the agents installed and signed in and spend model calls, so the gate does not run them.

Date 2026-12-04, with Claude Code 2.1.336 and Codex 0.172.0. Pi was not run.

### Results

| Fact | Harness | Outcome |
|---|---|---|
| the header above a rule file Claude Code loads through a link | Claude Code 2.1.336 | "Contents of <the file's resolved real path> (project instructions, checked into the codebase):", also for a rule of `local/`, which git ignores |
| a session started in a subdirectory of the repository | Claude Code 2.1.336 | it runs none of the project's hooks and loads no `.claude/rules`; it finds the skills and `CLAUDE.md` |
| the links to the rule directories | Claude Code 2.1.336 | a link whose target git ignores loads; a link whose target is missing is passed over without an error; the link under the home directory was not tested |
| `session_id` after `/clear` and after a compaction | Claude Code 2.1.336 | `/clear` starts a new `session_id`; a compaction keeps it |
| a hook text of 10,001 characters | Claude Code 2.1.336 | saved to a file and replaced in the session by a pointer to it |
| `systemMessage` of a hook | Claude Code 2.1.336 | headless, it is shown for `UserPromptSubmit` and for `SessionStart` after a compaction, and not for `SessionStart` at startup; the interactive interface draws it at startup ("SessionStart:startup says: …") and after a compaction |
| the environment of a session | Claude Code 2.1.336 | `CLAUDE_ENV_FILE` reaches `SessionStart` in a headless session, and `ANB_SESSION` written there reaches later commands |
| what the person sees when the hook command exits 1 | Claude Code 2.1.336 | not recorded |
| the files a patch names, in the event of `apply_patch` | Codex 0.172.0 | the patch is in `tool_input.command`, with relative paths |
| the cap on a hook text | Codex 0.172.0 | counted in bytes: a text of 10,000 bytes passes whole, and one of 10,001 is moved to a file |
| a hook nobody reviewed | Codex 0.172.0 | skipped without a word in `codex exec` |
| `.agents/skills/` from a subdirectory | Codex 0.172.0 | found |
| the session of a shell command | Codex 0.172.0 | `CODEX_THREAD_ID` is set in every shell command and equals the hooks' `session_id` |
| `systemMessage` of a hook | Codex 0.172.0 | absent from the output of `codex exec --json`; the interactive interface runs the `SessionStart` hook when the first prompt is sent and draws the message under that prompt ("Hook · …") |
| the description of the reference skill | Claude Code 2.1.336 | the skill loaded for a task it is for and stayed unloaded for one it is not for, three runs of three |
| the events, the tools, the session and the trust of an extension | Pi | open: no session was run. The extension follows Pi 1.8.0's documentation ([Pi](../setups/pi.md)) |
| `anb setup --rules native` in a clone on Windows whose git makes no links | Windows | open until the first run of the Windows job of CI, which runs the tests of `setup` |
| the hook entries written by hand for agents without an adapter | a harness that reads `.cursor/hooks.json`, GitHub Copilot CLI, Gemini CLI, opencode | not verified: none was installed on the machine ([Other agents](../setups/other-agents.md)) |
| the wizard with `NO_COLOR`, and a note wider than the terminal | none | the gate runs the wizard in a pseudo-terminal of 100 columns and holds that `NO_COLOR` removes every colour; a note wider than the terminal was not tested |
