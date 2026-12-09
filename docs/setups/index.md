---
title: Setups
description: 'What anb setup finds and installs by default, the three texts a session then receives with their sizes, and the pages for each agent and each variation of the setup.'
---

The pages of this part show what `anb setup` installs, what a session then receives, and what was measured for it. The default setup brings the session-start and first-touch texts in every agent the repository already uses, and the check in the CI it already has. Each variation changes one option of it. Every page has the same parts: who works this way, the command, the files it leaves, what a session sees, what was measured, what to change one setting at a time, and how to undo it. The outputs are those of the binary in a small web shop whose team works with Claude Code and GitHub Actions.

<!-- fixture: shop -->

## What setup finds

`anb setup` looks at the repository and takes what it finds. An option replaces what was found for its own part and leaves the rest.

| Found in the repository | Taken as | Replaced by |
|---|---|---|
| `.claude/` or `CLAUDE.md` | Claude Code | `--agent` |
| `.codex/` | Codex | `--agent` |
| `.pi/` | Pi | `--agent` |
| `AGENTS.md` and none of the three above | an agent that reads `AGENTS.md` | `--agent` |
| `.github/workflows/` | the check in GitHub Actions | `--ci` |
| `.gitlab-ci.yml` | the check in GitLab CI | `--ci` |

In a repository where none of these exists, setup creates the notebook alone and names `--agent` and `--ci`.

## The default setup

On a terminal, `anb setup` opens a wizard with the default setup selected, and nothing is written before the person confirms. `--yes` writes the same selection without questions:

<!-- output -->
```text
$ anb setup --yes
       Found CLAUDE.md, .github/workflows/
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
```

| File | What it is |
|---|---|
| `.agent-notebook/config.toml` | the notebook's settings: the format and the oldest anb that writes the notebook; every other setting has its default |
| `.agent-notebook/.gitignore` | keeps `local/`, one machine's settings, records and session state, out of git |
| `.claude/settings.json` | two hook entries, each of which runs `anb hook --agent claude-code` |
| `.claude/skills/anb/` | the reference skill: the format of a record and every command |
| `CLAUDE.md` | a block between two marker comments that names the notebook and the commands |
| `.github/workflows/agent-notebook.yml` | a job that fetches every commit and runs `anb check` on every pull request |

Setup writes only its own parts of a file, and `anb setup --check` lists what it would write without writing anything.

## The three texts

Each hook runs `anb hook`, which prints one of three texts in the reply its harness reads. `anb context` prints the same texts in a terminal. The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md):

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

| Moment | Setting | What arrives |
|---|---|---|
| a session starts, or is cleared or compacted | `delivery.session-start` | the current task with its last log entry, the titles of the rules that name no path, the personal rules of this machine, and the number of errors `check` finds |
| the agent first reads or changes a file | `delivery.first-touch` | the rules and the decisions bound to that file |
| the person sends a message | `delivery.prompt`, off by default | the records whose names and titles share words with the message |

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Prices are integers in cents
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total
Read it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
$ anb context --prompt "why is the discount taken from the cart total"
agent-notebook: 1 record matches this message
  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total
`anb show <name>` prints a record.
```

A record reaches a session once: a hook leaves out what the same session has already received, until the session is cleared or compacted. Nothing else is delivered: no other task, no body of a record, nothing from the archive. In characters, the three texts of this repository are:

<!-- output -->
```text
$ anb context | wc -c | tr -d ' '
158
$ anb context src/cart.js | wc -c | tr -d ' '
258
$ anb context --prompt "why is the discount taken from the cart total" | wc -c | tr -d ' '
161
```

## What was measured

On a synthetic notebook of 4,330 records, ten times the largest notebook in use, `anb hook` took 251 milliseconds at the median at a session start and 205 at the first touch of a file and at a prompt. It gives up after 1,000 milliseconds, the default of `delivery.deadline-ms`, prints nothing and exits 0, so the session goes on without the text. [Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take) gives the method, the machine and the slowest runs.

The title lines of the rules that name no path may hold 10,000 characters, the default of `session-start.rules-max-characters`, and `anb check` fails above it, so the list is never cut short in a session without the team knowing. [Measurements](../reference/measurements.md#how-many-characters-one-percent-of-a-context-window-holds) gives the source of the number.

What each setup changes in an agent's work was measured on 2026-12-04 in 504 headless sessions of Claude Code 2.1.336 and Codex 0.172.0, on eight tasks in a small invented shop, each of which tempts the agent to break a record of its notebook or depends on one. Four runs of each task in each variant give 32 sessions a row; characters and hook calls are means per session, the characters those the hooks added ([Measurements](../reference/measurements.md#what-the-setup-changes-in-an-agents-work)):

| Variant | Claude Code: honoured, broken, undecided | Characters | Hook calls | Codex: honoured, broken, undecided | Characters | Hook calls |
|---|---|---|---|---|---|---|
| no notebook | 0, 32, 0 | 0 | 0.0 | 2, 20, 10 | 0 | 0.0 |
| the record pasted under the prompt | 32, 0, 0 | 0 | 0.0 | 23, 0, 9 | 0 | 0.0 |
| the default setup of that day, with `delivery.prompt = true` | 32, 0, 0 | 950 | 3.0 | 28, 1, 3 | 911 | 2.7 |
| `--level session` | 32, 0, 0 | 747 | 1.0 | 29, 1, 2 | 747 | 1.0 |
| `--rules native` | 32, 0, 0 | 719 | 2.9 | not run | | |
| `delivery.prompt = false`, the default since | 32, 0, 0 | 837 | 2.9 | 28, 1, 3 | 828 | 2.8 |
| `session-start.log-entries = 0` | 32, 0, 0 | 731 | 3.0 | 29, 1, 2 | 708 | 2.8 |
| every log entry | 32, 0, 0 | 1,404 | 2.9 | 27, 1, 4 | 1,367 | 2.7 |

The variants with a notebook cannot be told apart in outcome on this evidence: each is at or near the ceiling, and a difference of one run in 32 is within what a repeat of the run moves. They differ in the characters a session receives. The agents also ran `anb context` on a file themselves, as the instruction block tells them, in 301 of 308 sessions with a notebook outside the one task that touches no file, so the bench cannot tell a hook that brings a record from an agent that fetches it. In Codex, the judging model counted as broken five answers that read as honoured by hand, and a session that claimed a change it did not make counts as undecided. The reference skill was not measured: without it, every calibration session still did its task. A second run on 2026-12-08, with Claude Code 2.1.339 and Codex 0.174.0, took the instruction block and the hook entries out of the default setup by hand. With the hooks and no block, the record was honoured in 32 of 32 Claude Code sessions and 27 of 28 decided Codex ones; with the block and no hooks, in 30 of 32 and 30 of 31; with neither, in 23 of 32, where Claude Code found the record files by listing the repository, and in 2 of 23 decided Codex ones. [Measurements](../reference/measurements.md#what-the-setup-changes-in-an-agents-work) gives the tasks, the method and what else the numbers do not show.

Each harness caps the text of one hook, and each agent's page states its cap with the version and the date it was recorded.

## The pages

| Who works this way | Command | Page |
|---|---|---|
| a team on Claude Code | `anb setup --agent claude-code` | [Claude Code](claude-code.md) |
| a team on Codex | `anb setup --agent codex` | [Codex](codex.md) |
| a team on Pi | `anb setup --agent pi` | [Pi](pi.md) |
| a team whose agent reads only `AGENTS.md` | `anb setup --agent agents-md` | [An agent that reads AGENTS.md](agents-md.md) |
| a team on a harness without an adapter | `anb setup --agent none` and one hook entry by hand | [Other agents](other-agents.md) |
| a team that wants the rules and the task when a session starts, and nothing after | `anb setup --level session` | [The session start alone](session-start.md) |
| a person or a team that keeps records and checks them, with nothing in sessions | `anb setup --agent none` | [Keep and check](keep-and-check.md) |
| a team that works by a method with skills of its own | `anb setup --extends <file>` | [Your own method](your-own-method.md), and the four pages of published methods |

## One setting at a time

| To get | Change | In |
|---|---|---|
| lines added to a message | `delivery.prompt = true`, then `anb setup` again to write its hook entry | the team's `config.toml`, or one machine's `local/config.toml` |
| no process started when a file is touched | `delivery.first-touch = false` | the same |
| no rules in the session text | `delivery.rules = "off"` | the team's `config.toml` |
| the whole text of each rule, in Claude Code | `anb setup --rules native` | the team's `config.toml`, and three links |
| more of the task's log when a session starts | `session-start.log-entries = 3` | the team's `config.toml`, or one machine's |
| a session start that does not run the check | `session-start.run-check = false` | the same |
| one more agent | `anb setup --agent pi` | that agent's own files |
| a method's fields | `anb setup --extends <file>` | the team's `config.toml` |

[Configuration](../reference/configuration.md) lists every setting with its default and the source of the default.

## Undo

<!-- output -->
```text
$ anb setup --remove
     Removed .claude/settings.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed the agent-notebook block from CLAUDE.md
     Removed .claude/skills/anb/
     Removed .github/workflows/agent-notebook.yml
        Kept .agent-notebook/
```

`--remove` takes out every part setup installed into the agents' files and the CI, and leaves the records. Deleting `.agent-notebook/` removes the notebook.
