---
title: Personal and global notebooks
description: 'Where to put a record that''s yours and not the team''s: local/ in one clone, or the global notebook in your home directory. What a project gets from each, the Claude Code rules link, and anb move.'
---

Some rules are yours and not the team's. "Ask me before running the slow suite" is one, and your agent should still follow it. Put such a record in `.agent-notebook/local/` to keep it in this clone, or in the global notebook, `~/.agent-notebook/`, to have it in every project on your machine. Neither place is committed. Both hold records in the same format as the shared notebook, and a session lists your rules under a heading of their own, separate from the repository's.

## local/ in one clone

`anb add --local` writes the record under `.agent-notebook/local/`, which has the same directories as the shared notebook. git ignores it because of the line `local/` in `.agent-notebook/.gitignore`, which `anb setup` and `anb migrate` write:

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb add --local rule "Ask me before running the slow suite" --body "The suite starts real HTTP servers and takes minutes. Ask before you run it, and run the unit tests of the file you changed first."
       Added rule.ask-me-before-running-the-slow-suite
             .agent-notebook/local/rules/rule.ask-me-before-running-the-slow-suite.md
             author: Alice Baker (git user.name)
$ git check-ignore -v .agent-notebook/local/rules/rule.ask-me-before-running-the-slow-suite.md
.agent-notebook/.gitignore:1:local/	.agent-notebook/local/rules/rule.ask-me-before-running-the-slow-suite.md
```

Whenever an `anb` command creates `local/`, it also writes a `local/.gitignore` containing `*`. That keeps `local/` out of git even in a notebook whose outer `.gitignore` is missing the line. Ignored means only that git leaves the files out of commits. They aren't encrypted, so anyone who can read your disk can read them, and a record that was committed before it moved here is still in the commits that held it.

`local/` holds more than records:

| Path | Holds |
|---|---|
| `.gitignore` | `*`, which keeps the directory out of git on its own |
| `tasks/`, `rules/`, `decisions/`, `notes/` | your records |
| `archive/` | your records that have ended |
| `config.toml` | this machine's settings; [Settings](settings.md#what-you-can-set-locally) says which keys it may set |
| `files/<task>/` | the working files of a task ([Tasks](tasks.md#working-files)) |
| `state/` | the current task of this working tree, one file for each session, and the lock a writing command takes |

In this clone, a personal record works the way a shared one does. A personal rule that names no path is listed at session start, where `delivery.rules` lists rules ([Settings](settings.md#every-setting)). A personal rule or decision bound to a file is listed the first time a session works with that file. `anb check` reads all of `local/`. `anb list` marks each personal record `(local)`, and `anb list --local` lists only those.

A committed record can't refer to a record or a path under `local/` ([Records](records.md#references-and-links)).

## Global notebook

`anb setup --global` creates `~/.agent-notebook/` with its `config.toml`. Until it exists, every command with `--global` refuses with `no-notebook`. The global notebook is laid out like a project's notebook, but it isn't in any repository. So a global record has no bindings (`anb add --global` takes no `--path`), and a global task records no branch.

In every project on the machine, the session-start text lists the titles of the global rules that name no path. Global decisions, notes and tasks stay where they are until you ask for them. `anb list --global` lists them, and `anb show <name> --global` reads one when the project has no record of that name. `start`, `log` and `close` with `--global` work on global tasks, which have a current task of their own.

<!-- output -->
```text
$ anb setup --global
       Wrote ~/.agent-notebook/config.toml
$ anb add --global rule "Answer in short paragraphs" --body "A reply to me is a few short paragraphs of plain sentences, not a page of bullet points."
       Added rule.answer-in-short-paragraphs
             ~/.agent-notebook/rules/rule.answer-in-short-paragraphs.md
             author: Alice Baker (git user.name)
$ anb context
agent-notebook: no current task

Your rules (2), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Ask me before running the slow suite
  Answer in short paragraphs
```

## Claude Code rules link

`anb setup --global --rules native` puts a link named `rules/agent-notebook` in Claude Code's configuration directory and points it at the global notebook's rules. Claude Code then loads those rules in every project on the machine, as the reply says. To remove the link, run `anb setup --global --rules list` or `--rules off`. `anb setup --remove` in a project keeps it, because every project on the machine reads it; its reply names `anb setup --global --remove`, which does remove it.

<!-- run: mkdir -p ~/.claude && printf '{}\n' > ~/.claude.json -->

<!-- output -->
```text
$ anb setup --global --rules native
      Linked ~/.claude/rules/agent-notebook -> ~/.agent-notebook/rules
             1 rule without paths, 171 characters in its file: Claude Code loads it in every project on this machine
```

By default the link goes into `~/.claude`. If Claude Code's configuration lives somewhere else, name the directory with `anb setup --global --claude-config-dir <DIR>`. It's recorded as `claude-config-dir` in the global notebook's `config.toml`, and every later setup uses it ([Settings](settings.md#claude-codes-configuration-directory)). Setup links only into a directory that is Claude Code's: one that contains `.claude.json`, or, for `~/.claude`, one with `~/.claude.json` next to it. Otherwise `anb setup --global --rules native` and `anb setup --global --claude-config-dir <DIR>` refuse with `not-claude-config-dir`, and a project's setup skips the link and says why. A plain `anb setup --global` needs no Claude Code directory. `anb` reads `CLAUDE_CONFIG_DIR` only to mention it in setup's reply; it doesn't link there.

A project set up with `--rules native` also links its shared and personal rules for Claude Code, and creates the global link if the global notebook exists ([Setup](setup.md#rules-loaded-by-claude-code)).

## Moving a record

`anb move` moves one or more records to the shared notebook (`--shared`), to `local/` (`--local`) or to the global notebook (`--global`). The file moves unchanged, and the reply tells you what git will see:

<!-- output -->
```text
$ anb move --global rule.ask-me-before-running-the-slow-suite
       Moved rule.ask-me-before-running-the-slow-suite
             from: .agent-notebook/local/rules/rule.ask-me-before-running-the-slow-suite.md
             to: ~/.agent-notebook/rules/rule.ask-me-before-running-the-slow-suite.md
             git: nothing; neither place is committed
```

A move that would leave a broken reference is refused before anything is written:

| Refused | Code |
|---|---|
| a record of that name already exists where it goes | `duplicate-name` |
| under `local/`, a record that committed records refer to | `local-reference` |
| to the shared notebook, a record that refers to a record or a path only under `local/` | `local-reference` |
| into or out of the global notebook, a record bound to paths of this repository | `project-reference` |
| into or out of the global notebook, a record that refers to a record left behind in the other notebook, or that one refers to | `project-reference` |
| into or out of the global notebook, a record with a field the destination does not declare for its type | `undeclared-field` |

All the names in one command move together, so a record and the records it refers to can cross in a single step. The help line of a `local-reference` refusal gives you that command. A decision bound to the service's code can't leave the repository:

<!-- output -->
```text
$ anb move --global decision.every-failed-attempt-is-retried-except-a-410
error[project-reference]: decision.every-failed-attempt-is-retried-except-a-410 is bound to paths of this repository
 |
 = note: src/retry.ts#L5-L11
 = help: the global notebook stands in no repository; keep the record here, or remove its paths first
```

A record that moves into the shared notebook is a new file to git, and your team gets it with the commit that adds it. A record that leaves the shared notebook shows up as a deleted file in the next commit, and earlier commits still contain it.
