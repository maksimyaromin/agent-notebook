---
title: Reference skill
description: 'What the anb skill in .claude/skills/anb/ or .agents/skills/anb/ holds, where setup writes it, how anb skill --check finds an edited copy, and what it leaves to a skill of your own.'
---

The reference skill tells an agent how to find, read and write records and what each diagnostic asks of it, so you don't explain the tool to your agent. `anb setup` installs it in `.claude/skills/anb/` or `.agents/skills/anb/`: a `SKILL.md` and two references. The `anb` binary renders all three files, so they describe the version that wrote them, and the next `anb setup` writes over any edit to them.

## What it holds

Here Alice has set up the webhook service for [Claude Code](https://code.claude.com/docs/en/overview) and committed the result:

<!-- fixture: webhook-delivery -->
<!-- run: anb setup --agent claude-code --ci none --yes && git add -A && git commit -qm "Set up agent-notebook" -->

<!-- output -->
```text
$ ls .claude/skills/anb .claude/skills/anb/references
.claude/skills/anb:
SKILL.md
references

.claude/skills/anb/references:
commands.md
messages.md
$ head -6 .claude/skills/anb/SKILL.md
---
name: anb
description: Use when a task asks what a team decided or knows, or asks to find, read or write a task, rule, decision or note in `.agent-notebook/`; when a line that begins `agent-notebook:` appears in the session; or when `anb` refuses a command or `anb check` prints a diagnostic such as error[modified].
metadata:
  managed-by: anb
---
```

The agent reads the description to decide when to load the skill. Claude Code loads it for the work it is for and leaves it out of other work ([Measurements](../sources/measurements.md#facts-about-each-agent)). The line `managed-by: anb` marks the directory as one setup wrote.

The body of `SKILL.md` names the four types of record, their directories and when a session receives each; how to find a record with `anb list` and `anb show`; the commands that write; the two shapes of a binding; how to read a diagnostic and the three ways to repair a failing binding; and what the lines that begin with `agent-notebook:` are. The references hold the detail an agent opens only when it needs it. `references/commands.md` gives every command with its options and one reply, and `references/messages.md` gives every diagnostic and refusal with its help line. The [Commands](commands.md) and [Messages](messages.md) pages of this documentation are rendered from the same two files.

## Where setup writes it

| Agent set up | Directory |
|---|---|
| Claude Code | `.claude/skills/anb/` |
| [Codex](https://github.com/openai/codex), [Pi](https://github.com/earendil-works/pi) | `.agents/skills/anb/` |
| `--agent agents-md` | none |

A repository set up for Claude Code and Codex holds both copies, and they are the same files. `anb setup --remove` takes a copy out when its `SKILL.md` has the mark. [Setup](setup.md) lists everything else setup writes.

## When a copy differs

The skill is the binary's text, and two commands compare a copy with it. `anb skill <directory> --check` reports each file that is missing or differs as `skill-differs` and exits with 1. `anb setup --check` reports the whole directory as `setup-differs`. `anb check` does not look at the skill. Here Alice added a line at the end of `SKILL.md`:

<!-- run: printf '%s\n' '' 'Run the tests before every commit.' >> .claude/skills/anb/SKILL.md -->

<!-- output -->
```text
$ anb skill .claude/skills/anb --check
error[skill-differs]: .claude/skills/anb/SKILL.md differs from what anb skill writes
 |
 = help: `anb skill .claude/skills/anb` writes it
$ anb setup --check
       Found .claude/
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
     Writing .claude/skills/anb/
   Unchanged CLAUDE.md
warning: --check: nothing was written
error[setup-differs]: .claude/skills/anb/ differs from what anb setup writes
 |
 = help: run `anb setup`
$ anb skill .claude/skills/anb
       Wrote .claude/skills/anb
$ anb skill .claude/skills/anb --check; echo "exit code $?"
exit code 0
```

`anb skill <directory>` writes the three files and leaves any other file in that directory as it is; `anb setup` does the same to a directory with the mark. Without a directory, `anb skill` prints `SKILL.md`. A newer `anb` may render other text; `anb setup --check` then fails until `anb setup` has written the skill again.

Taking the line `managed-by: anb` out of `SKILL.md` makes the directory yours. From then on `anb setup` refuses with `not-managed` until you move the directory away or put the line back, and `anb setup --remove` leaves it where it is.

## What it leaves to your own skill

The reference skill says what each command does and how to repair what `anb check` reports. It says nothing about when to open a task, what deserves a decision, how to plan a change or who confirms one. That belongs to the method your team works by, in a skill of its own beside `anb`, and that skill is where you ask the agent to write a rule or a decision at the step where your team settles one. Such a skill can bring the fields it needs, such as a priority or a status, with a settings file the notebook names in `extends` ([Settings](settings.md)). [Recipes](../recipes/index.md) shows methods and agents at work on the webhook service.
