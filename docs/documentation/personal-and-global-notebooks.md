---
title: Personal and global notebooks
description: 'Where a record that is yours and not the team''s goes: local/ in one clone, or the global notebook in the home directory, what a project gets from each, the Claude Code rules link, and anb move.'
---

A rule like "ask me before running the slow suite" is yours, not the team's, and your agent should still follow it. Put it in `.agent-notebook/local/` to keep it in this clone, or in the global notebook, `~/.agent-notebook/`, to keep it for every project on your machine. Neither is committed. Both hold records in the same format as the shared notebook, and a session lists your rules under a heading of their own, apart from the repository's.

## local/ in one clone

`anb add --local` writes the record under `.agent-notebook/local/`, in the same four directories as the shared notebook. git ignores the directory through the line `local/` in `.agent-notebook/.gitignore`, which `anb setup` and `anb migrate` write:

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

Whenever an `anb` command creates `local/`, it also writes `local/.gitignore` holding `*`, so `local/` stays out of git in a notebook whose outer `.gitignore` lacks the line. Ignored means only that git leaves the files out of commits. Nothing encrypts them: anyone who can read your disk can read them, and a record that was committed before it moved here is still in the commits that held it.

`local/` holds more than records:

| Path | Holds |
|---|---|
| `.gitignore` | `*`, which keeps the directory out of git on its own |
| `tasks/`, `rules/`, `decisions/`, `notes/` | your records |
| `archive/` | your records that have ended |
| `config.toml` | this machine's settings; [Settings](settings.md#what-a-person-may-set-locally) says which keys it may set |
| `files/<task>/` | the working files of a task ([Tasks](tasks.md#working-files)) |
| `state/` | the current task of this working tree, one file for each session, and the lock a writing command takes |

A personal record works in this clone as a shared one does. A personal rule that names no path is listed at session start where `delivery.rules` lists rules ([Settings](settings.md#every-setting)), a personal rule or decision bound to a file is listed the first time a session works with that file, and `anb check` reads `local/` whole. `anb list` marks each one `(local)`, and `anb list --local` lists only them.

A committed record may not refer to a record or a path under `local/` ([Records](records.md#references-and-links)).

## Global notebook

`anb setup --global` creates `~/.agent-notebook/` with its `config.toml`. Until it exists, every command with `--global` refuses with `no-notebook`. It has the same layout as a project's notebook, and it isn't in any repository. So a global record has no bindings (`anb add --global` takes no `--path`), and a global task records no branch.

In every project on the machine, the session-start text lists the titles of the global notebook's rules that name no path. Its decisions, notes and tasks stay where they are. `anb list --global` lists them, `anb show <name> --global` reads one when the project has no record of that name, and `start`, `log` and `close` with `--global` work on its tasks, with a current task of their own.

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

`anb setup --global --rules native` puts a link, `rules/agent-notebook`, in Claude Code's configuration directory and points it at the global notebook's rules. Its reply says what the link is for: Claude Code loads those rules in every project on this machine. `anb setup --global --rules list` or `--rules off` removes the link. `anb setup --remove` in a project keeps it, because every project on the machine reads it; its reply names `anb setup --global --remove`, which removes it.

<!-- run: mkdir -p ~/.claude && printf '{}\n' > ~/.claude.json -->

<!-- output -->
```text
$ anb setup --global --rules native
      Linked ~/.claude/rules/agent-notebook -> ~/.agent-notebook/rules
             1 rule without paths, 171 characters in its file: Claude Code loads it in every project on this machine
```

The link goes into `~/.claude` unless `anb setup --global --claude-config-dir <DIR>` names another directory; the directory is recorded as `claude-config-dir` in the global notebook's `config.toml`, and every later setup uses it ([Settings](settings.md#claude-codes-configuration-directory)). Setup links only into a directory that is Claude Code's: one that holds `.claude.json`, or for `~/.claude`, one with `~/.claude.json` beside it. Otherwise `anb setup --global --rules native` and `anb setup --global --claude-config-dir <DIR>` refuse with `not-claude-config-dir`, and a project's setup skips the link and says why. A plain `anb setup --global` needs no Claude Code directory. `anb` reads `CLAUDE_CONFIG_DIR` only to mention it in setup's reply; it does not link there.

A project set up with `--rules native` links its shared and personal rules for Claude Code as well, and makes the global link where the global notebook exists ([Setup](setup.md#rules-loaded-by-claude-code)).

## Moving a record

`anb move` takes one or more records to the shared notebook (`--shared`), under `local/` (`--local`) or to the global notebook (`--global`). The file moves unchanged, and the reply says what git will see:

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

The names in one command move together, so a record and the records it refers to can cross in one step; the help line of a `local-reference` refusal names that command. A decision bound to the service's code can't leave the repository:

<!-- output -->
```text
$ anb move --global decision.every-failed-attempt-is-retried-except-a-410
error[project-reference]: decision.every-failed-attempt-is-retried-except-a-410 is bound to paths of this repository
 |
 = note: src/retry.ts#L5-L11
 = help: the global notebook stands in no repository; keep the record here, or remove its paths first
```

A record that moves to the shared notebook is new to git, and your team gets it with the commit that adds it. One that leaves it shows as a deleted file in the next commit, and the earlier commits still hold it.
