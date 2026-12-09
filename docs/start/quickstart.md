---
title: Quickstart
description: 'Install anb, run the default setup in a repository, and follow a rule, a decision and a task from the first session to a failing check.'
---

This page runs the default setup in one repository from start to finish. The repository is a small web shop whose team works with Claude Code and GitHub Actions. Every output on the page is what the commands printed in that repository.

<!-- fixture: shop -->

## Install

```sh
npm install -g @supolka/agent-notebook
```

The npm package needs Node.js 20 or later and installs the native binary for the platform. [GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) carry the same binaries for macOS, Linux and Windows, with checksums, and `cargo install --git https://github.com/maksimyaromin/agent-notebook anb` builds one from source. The hooks run `anb` by name, so the binary has to be on `PATH`.

## Set up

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

Setup looks at the repository and takes what it finds: `CLAUDE.md` stands for Claude Code, and `.github/workflows/` for GitHub Actions. For Claude Code it writes two hooks into `.claude/settings.json`, the reference skill into `.claude/skills/anb/` and a short block into `CLAUDE.md`. For GitHub Actions it writes a workflow that runs `anb check` on every pull request. On a terminal, `anb setup` without options opens a wizard with the same selection, which a person can change before anything is written. `--agent` and `--ci` replace what was found, and [Commands](../reference/commands.md) lists every option.

The notebook's settings file has two lines:

<!-- output -->
```text
$ cat .agent-notebook/config.toml
format = 2
min-version = "0.10.0"
```

`format` is the record format. `min-version` is the oldest anb that writes this notebook, and setup writes its own version there. Every other setting has a default, and [Configuration](../reference/configuration.md) lists them. The files are committed with the code:

<!-- output -->
```text
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

## Write a rule and a decision

A rule is a standing instruction. A rule that names no path reaches every session.

<!-- output -->
```text
$ anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart."
       Added rule.prices-are-integers-in-cents
             .agent-notebook/rules/rule.prices-are-integers-in-cents.md
             author: Alice Baker (git user.name)
```

`add` takes the author from git's `user.name` and derives the record's name from the title. A decision records a choice and the reason for it. This one is bound to the eight lines of `src/cart.js` that carry it out:

<!-- output -->
```text
$ anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart."
       Added decision.discounts-apply-to-the-cart-total
             .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
             author: Alice Baker (git user.name)
       Bound src/cart.js#L1-L8
             checksum: 08899d16d90d992e
$ cat .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
---
title: Discounts apply to the cart total
author: Alice Baker
created: 2026-12-01
paths:
  - path: src/cart.js#L1-L8
    checksum: 08899d16d90d992e
---
The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart.
$ git add --all
$ git commit --quiet --message "Record how prices and discounts work"
```

The checksum covers the text of the eight lines, and [Records and files](../reference/records.md#the-checksum) defines it.

## What a session sees

The hooks run `anb hook`, which prints one of three texts into the session. `anb context` prints the same texts in a terminal. When a session starts, or is cleared or compacted, it receives the current task and the titles of the rules:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Prices are integers in cents
```

The first time the agent reads or changes a file, it receives the rules and the decisions bound to that file:

<!-- output -->
```text
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total
Read it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
```

When a person's message shares words with the name or the title of a record, the record is named beside the message:

<!-- output -->
```text
$ anb context --prompt "why is the discount taken from the cart total"
agent-notebook: 1 record matches this message
  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total
`anb show <name>` prints a record.
```

A record that no text delivers is still found by searching: `anb list <text>` searches names and titles, and the records are Markdown files under `.agent-notebook/`.

## Work on a task

A task is a piece of work with a log. `start` makes it the current task of the working tree, and from then on the session-start text carries it with its last log entry:

<!-- output -->
```text
$ anb add task "Show the discount on the receipt"
       Added task.show-the-discount-on-the-receipt
             .agent-notebook/tasks/task.show-the-discount-on-the-receipt.md
             author: Alice Baker (git user.name)
$ anb start receipt discount
     Started task.show-the-discount-on-the-receipt
             .agent-notebook/tasks/task.show-the-discount-on-the-receipt.md
             assignee: Alice Baker
$ anb log "The receipt prints the subtotal, the discount and the total."
      Logged task.show-the-discount-on-the-receipt
             2026-12-01 Alice Baker: The receipt prints the subtotal, the discount and the total.
$ anb context
agent-notebook: the current task is task.show-the-discount-on-the-receipt
  Title: Show the discount on the receipt
  Last log entry (2026-12-01, Alice Baker): The receipt prints the subtotal, the discount and the total.
  File: .agent-notebook/tasks/task.show-the-discount-on-the-receipt.md

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Prices are integers in cents
```

`close` writes the outcome and moves the task to the archive:

<!-- output -->
```text
$ anb close --outcome "Done: the receipt shows the discount on a line of its own."
      Closed task.show-the-discount-on-the-receipt
             .agent-notebook/archive/tasks/task.show-the-discount-on-the-receipt.md
$ git add --all
$ git commit --quiet --message "Show the discount on the receipt"
```

## The check

Bob Carter renames the subtotal in `src/cart.js` and commits the change.

<!-- run: sed 's/subtotal/sum/g' src/cart.js > cart.js && mv cart.js src/cart.js && git -c user.name="Bob Carter" commit -qam "Call the subtotal a sum" -->

The lines under the decision are no longer the lines it was bound to, so the check fails, and it exits with 1. The workflow that setup wrote runs the same check on the pull request that carries the commit.

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md:7:15
  |
6 |   - path: src/cart.js#L1-L8
7 |     checksum: 08899d16d90d992e
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/cart.js changed in 1 commit since the decision was written: 5756a37 (Bob Carter, 2026-12-01) Call the subtotal a sum
  = help: `git diff 31778ac HEAD -- src/cart.js` shows the change
  = help: if the decision still holds, run `anb bind decision.discounts-apply-to-the-cart-total 'src/cart.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 2 records, 1 binding: 1 error, 0 warnings
```

A session that starts now is told about the error:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Prices are integers in cents

Check: 1 error. Run `anb check`.
```

The decision still holds after a rename, so `bind` records the new text of the lines. A change that makes a decision untrue is repaired in the record instead: it is edited, replaced by a newer record with `anb add --supersedes`, or archived.

<!-- output -->
```text
$ anb bind decision.discounts-apply-to-the-cart-total 'src/cart.js#L1-L8'
       Bound decision.discounts-apply-to-the-cart-total
             path: src/cart.js#L1-L8
             checksum: 0fc3b20c77778a9f
             replaces checksum: 08899d16d90d992e
$ anb check
     Summary 2 records, 1 binding: no errors
```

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

[Records and files](../reference/records.md) describes the format of a record and its bindings, [Configuration](../reference/configuration.md) every setting, and [Commands](../reference/commands.md) every command.
