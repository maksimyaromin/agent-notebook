---
name: anb
description: Use when a task asks what a team decided or knows, or asks to find, read or write a task, rule, decision or note in `.agent-notebook/`; when a line that begins `agent-notebook:` appears in the session; or when `anb` refuses a command or `anb check` prints a diagnostic such as error[modified].
metadata:
  managed-by: anb
---

# agent-notebook

`.agent-notebook/` holds what a team knows about this repository, one Markdown file per record, and `anb` writes the files. `anb <command> --help` lists the options of a command, and [references/commands.md](references/commands.md) shows every command with one reply.

## Records

| Type | Directory | What it holds | When a session receives it |
|---|---|---|---|
| task | `tasks/` | a piece of work with its steps and its log | at session start, while it is the current task |
| rule | `rules/` | a standing instruction for whoever works here | at session start when it names no path, otherwise on the first touch of a file its paths match |
| decision | `decisions/` | a choice that was made, and why | on the first touch of a file it is bound to, or when a search finds it; where `delivery.prompt` is on, also when a message matches its title |
| note | `notes/` | a fact, a term or an idea | when a search finds it; where `delivery.prompt` is on, also when a message matches its title |

A record's name is its file name without `.md`. A name never changes, so a rule can have a name that begins with `decision.`. `archive/` holds the records that have ended, `local/` holds records that stay on this machine, and `~/.agent-notebook/` is the global notebook, with the same layout.

A decision bound to seven lines of code:

```markdown
---
title: A charge is never retried
author: Ada
agent: claude-code
created: 2026-12-03
task: task.handle-timeouts-of-the-payment-provider
paths:
  - path: src/gateway.js#L3-L9
    checksum: 087cabf57a444494
---
`charge` sends each charge to the payment provider once and returns its answer, declined or not. A charge sent again after a timeout can take the customer's money twice, so `chargeStatus` asks the provider what became of it instead.
```

## Finding a record

`anb list <text>` lists the records whose name or title has a word that begins with each part of the text. When the first word is `tasks`, `rules`, `decisions` or `notes`, it lists that type only. `anb show <name>` prints a record with the status of each binding and the records that name it. `anb context` prints the text a session starts with, and `anb context <path>` prints the records bound to that file, or to the files under that directory.

## Writing a record

| Command | What it does |
|---|---|
| `anb add <type> "<title>" --body "<text>"` | writes a new record; git's `user.name` is its author and the current task is its task, and `--body-file <file>` takes a longer body |
| `anb bind <name> <binding>` | binds a record to code, or binds it again after the code changed |
| `anb start <task>` | makes a task the current task of this working tree |
| `anb log "<entry>"` | appends a dated entry to the log of the current task |
| `anb close --outcome "<how it ended>"` | closes the current task and moves it to the archive |
| `anb archive <name>` | moves a record that has ended to the archive |
| `anb move <name> --local` | moves a record to `local/`; `--global` moves it to the global notebook and `--shared` brings it back |

A rule or a decision gives its reason in its body, so write the body in the command that adds the record. To change the text of a record later, edit its file: its name, its author and its date stay as they are, and `anb check` reads the result. `anb add --supersedes <name>` is for a record the team replaces with another one. The new record gets its own name and date, and the old one moves to the archive.

## Bindings

A binding is one item of a record's `paths`, and it has one of two shapes:

```yaml
paths:
  - src/shipping/**
  - path: src/gateway.js#L11-L17
    checksum: 1b6e83c2240f8885
```

A bare string is a file, a directory or a pattern, written from the repository root in the syntax Claude Code reads in the `paths` of a rule. A directory is written as `dir/**`. A mapping binds lines of one file, named with GitHub's fragment `#L<first>-L<last>`, and holds the checksum of those lines. `anb add --path` and `anb bind` compute the checksum. A rule takes patterns only, and lines belong to a decision.

## Diagnostics

`anb check` reports each problem as `error[code]: what is wrong` with its place in the record. Its `= note:` lines give facts, and its `= help:` lines give a command that runs as written. When a command refuses, or `check` prints a code you do not know, read [references/messages.md](references/messages.md).

A failing binding is `moved`, `modified` or `deleted`. `anb check --fix` rewrites a moved binding that has one new place. For the other two, read the record and the change that the help line names, then repair the record in one of three ways:

1. When it still holds, `anb bind <name> '<path>#L<first>-L<last>'` binds it to the lines as they are now.
2. When it no longer holds, edit it, or write the record that replaces it with `anb add <type> "<title>" --supersedes <name>`.
3. When the code it describes is gone, `anb archive <name>` ends it.

## Lines that begin with `agent-notebook:`

By default, a hook that `anb setup` installs adds a text that begins with `agent-notebook:` when a session starts, and the first time you read or change a file with your file tools, point a search tool at that file, or name it in a shell command. A file you reach any other way brings nothing until you run `anb context <path>`. Where `delivery.prompt` is on, a message that matches a record adds one too. The text names the current task with its next step and its last log entry, the rules of this repository, or the records bound to the file in hand, each by its name and title. `anb show <name>` prints any of them whole. Where no hook runs, `anb context` prints the same texts.
