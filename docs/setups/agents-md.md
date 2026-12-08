---
title: An agent that reads AGENTS.md
description: 'The block anb setup writes into AGENTS.md for an agent without hooks or without an adapter, and what the agent does with it.'
---

This page is for a team whose agent has no hooks, or whose agent anb has no adapter for, and reads its instructions from `AGENTS.md`. Setup takes a repository this way when it has `AGENTS.md` and none of `.claude/`, `CLAUDE.md`, `.codex/` and `.pi/`, and `--agent agents-md` names it in any repository. The repository on this page is a small web shop whose instructions are in `AGENTS.md`.

<!-- fixture: agents-md -->

## Set up

<!-- output -->
```text
$ anb setup --yes
       Found AGENTS.md
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote AGENTS.md
             the agent-notebook block
$ cat AGENTS.md
# Shop

A web shop: a catalog, a cart and payments. `node --test` runs the tests.

<!-- agent-notebook:begin -->
This repository keeps what the team knows in `.agent-notebook/`, one Markdown file per record: `rules/`, `decisions/`, `notes/` and `tasks/`. `archive/` holds records that have ended.
Before you decide how something should work, look for a record: `anb list <text>` searches names and titles, and the files are plain Markdown.
If no line beginning `agent-notebook:` was printed when this session started, run `anb context` now, and run `anb context <path>` before you change a file.
`anb --help` lists the commands.
<!-- agent-notebook:end -->
```

## The files it leaves

| File | What it is |
|---|---|
| `.agent-notebook/config.toml`, `.agent-notebook/.gitignore` | the notebook's settings, and the line that keeps `local/` out of git |
| `AGENTS.md` | the block between the two marker comments, after the file's own text |

No hook and no skill is written. `anb skill <directory>` writes the reference skill into a directory where an agent reads skills.

## What a session sees

The agent reads the block as part of its instructions in every session. The block tells it where the records are and how to search them, and to run `anb context` when it starts and `anb context <path>` before it changes a file. Those commands print the texts a hook would deliver. The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md):

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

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
```

The agent runs these commands itself, so the texts arrive when it follows the block, and each run prints the whole text again. No text arrives beside a person's message, because the block names no command for a message. `anb list <text>` searches the names and titles of the records:

<!-- output -->
```text
$ anb list discount
decision.discounts-apply-to-the-cart-total  Discounts apply to the cart total
1 record
```

## What was measured

The block, in characters, and what the agent reads in this repository when it follows the block's two commands:

<!-- output -->
```text
$ sed -n '/<!-- agent-notebook:begin -->/,/<!-- agent-notebook:end -->/p' AGENTS.md | wc -c | tr -d ' '
574
$ anb context | wc -c | tr -d ' '
158
$ anb context src/cart.js | wc -c | tr -d ' '
258
```

On a synthetic notebook of 4,330 records, `anb context` took 252 milliseconds at the median at a session start and 203 for a file ([Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take)).

## One setting at a time

| To get | Change |
|---|---|
| a block without the line that asks for `anb context` | `delivery.session-start = false` in `config.toml`, then `anb setup` again |
| more of the task's log in `anb context` | `session-start.log-entries = 3` in `config.toml`, or in one machine's `local/config.toml` |
| hooks in an agent that has an adapter | `anb setup --agent claude-code`, `--agent codex` or `--agent pi` |

## Undo

<!-- output -->
```text
$ anb setup --remove
     Removed the agent-notebook block from AGENTS.md
        Kept .agent-notebook/
$ cat AGENTS.md
# Shop

A web shop: a catalog, a cart and payments. `node --test` runs the tests.
```

`--remove` takes the block out of `AGENTS.md` and leaves the file's own text and the notebook.
