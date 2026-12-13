# Commands

Every `anb` command with its synopsis, its options and one reply. `anb <command> --help` prints the same options.

## Contents

- Options of every command
- anb setup
- anb check
- anb add
- anb bind
- anb show
- anb list
- anb start
- anb log
- anb close
- anb archive
- anb restore
- anb move
- anb context
- anb hook
- anb migrate
- anb skill
- anb update

## Options of every command

| Option | Meaning |
|---|---|
| `--json` | Print the typed fields as JSON |
| `--notebook <PATH>` | Use the notebook in this directory instead of .agent-notebook; ANB_NOTEBOOK by default |

## anb setup

Create the notebook, and install anb into the agents and the CI this repository uses.

```text
anb setup [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--yes` | Install the default setup without questions |
| `--agent <AGENT>` | Install for this agent in place of the agents found; once for each, `none` for no agent: `claude-code`, `codex`, `pi`, `agents-md`, `none` |
| `--level <LEVEL>` | What a session receives: the session-start and first-touch texts, or the session-start text alone: `full`, `session` |
| `--rules <RULES>` | How rules reach a session: as a list of titles, loaded by Claude Code itself through links, or not at all: `list`, `native`, `off` |
| `--ci <FORGE>` | Run the check in this forge's CI in place of the forge found; `none` for no CI: `github`, `gitlab`, `none` |
| `--git-hook` | Run the check before every push from this clone |
| `--extends <FILE>` | Add a settings file to `extends` |
| `--global` | Create the global notebook; with --rules, link its rules where Claude Code loads them in every project, or remove that link |
| `--claude-config-dir <DIR>` | Claude Code's configuration directory, where the link to the global notebook's rules goes; without this flag, anb uses the one recorded earlier, else ~/.claude |
| `--remove` | Take out every part anb installed, or the parts of the agents named |
| `--check` | List what setup would write, write nothing, and exit 1 when an installed part differs |

One reply:

```text
$ anb setup --yes
       Found .claude/, .github/workflows/
       Wrote .agent-notebook/config.toml
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             3 hook entries: SessionStart, UserPromptSubmit, PreToolUse
       Wrote .claude/skills/anb/
   Unchanged CLAUDE.md
             it imports AGENTS.md
       Wrote AGENTS.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
```

## anb check

Check every record and binding of the notebook against the code.

```text
anb check [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--fix` | Apply every repair that needs no judgment, then report what is left |
| `--output-format <OUTPUT_FORMAT>` | The encoding of the report: `full`, `concise`, `json`, `sarif`, `github`, `gitlab` |
| `--output-file <PATH>` | Write the report to this file and the full report to standard output |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
  |
7 | paths:
8 |   - path: src/gateway.js#L3-L9
  |           ^^^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/gateway.js changed in 1 commit since the decision was written: 4be1a07 (Ada, 2026-12-09) feat: retry a charge with a request key
  = help: `git diff 3b12d9b HEAD -- src/gateway.js` shows the change
  = help: if the decision still holds, run `anb bind decision.a-charge-is-never-retried 'src/gateway.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 12 records, 9 bindings: 1 error, 0 warnings
```

## anb add

Write a new record.

```text
anb add [OPTIONS] <TYPE> <TITLE>
```

| Option | Meaning |
|---|---|
| `<TYPE>` | The type of the record: `task`, `rule`, `decision`, `note` |
| `<TITLE>` | The title, the one line a reader gets before opening the file |
| `--body <TEXT>` | The body of the record |
| `--body-file <PATH>` | Read the body from this file, or from standard input with - |
| `--path <BINDING>` | Bind the record to a path or a pattern, or to lines as <path>#L<first>-L<last> |
| `--link <TARGET>` | Link a record name, a URL or a path of the repository |
| `--tag <TAG>` | Tag the record |
| `--field <NAME=VALUE>` | Set a declared field |
| `--task <NAME>` | Name the task the record comes from; the current task by default |
| `--no-task` | Name no task, not even the current one |
| `--supersedes <NAME>` | Name the record this one replaces, which moves to the archive |
| `--assignee <NAME>` | Name the person who works on the task |
| `--name <SLUG>` | Name the record with this slug instead of the title's |
| `--agent <NAME>` | Name the agent that writes the record; ANB_AGENT by default |
| `--local` | Write the record under local/, on this machine only |
| `--global` | Write the record in the global notebook in the home directory |

One reply:

```text
$ anb add decision "A charge is never retried" --path src/gateway.js#L3-L9 --body "A charge sent again after a timeout can take the customer's money twice."
       Added decision.a-charge-is-never-retried
             .agent-notebook/decisions/decision.a-charge-is-never-retried.md
             author: Ada (git user.name)
             task: task.handle-timeouts-of-the-payment-provider
       Bound src/gateway.js#L3-L9
             checksum: 087cabf57a444494
```

## anb bind

Write or replace a binding of a record and compute its checksum.

```text
anb bind [OPTIONS] <RECORD> [BINDING]...
```

| Option | Meaning |
|---|---|
| `<RECORD>` | The name of the record |
| `<BINDING>` | A path or a pattern, or lines as <path>#L<first>-L<last> |
| `--replace <BINDING>` | The binding the first new binding replaces |
| `--remove <BINDING>` | Remove this binding from the record |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb bind decision.a-charge-is-never-retried src/gateway.js#L3-L9
       Bound decision.a-charge-is-never-retried
             path: src/gateway.js#L3-L9
             checksum: 087cabf57a444494
             replaces checksum: 1c97f4f4f9b3c5b9
```

## anb show

Print a record with what its file cannot say about itself.

```text
anb show [OPTIONS] <NAME>
```

| Option | Meaning |
|---|---|
| `<NAME>` | The name of the record |
| `--global` | Look in the global notebook as well, when the project has no record of that name |

One reply:

```text
$ anb show decision.a-charge-is-never-retried
decision.a-charge-is-never-retried
  type: decision
  file: .agent-notebook/decisions/decision.a-charge-is-never-retried.md
  bound to: src/gateway.js#L3-L9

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

## anb list

List records by type, text, tag, person, path, task or field.

```text
anb list [OPTIONS] [TEXT]...
```

| Option | Meaning |
|---|---|
| `<TEXT>` | tasks, rules, decisions or notes, then text whose every part begins a word of the name or the title |
| `--tag <TAG>` | Select the records with this tag |
| `--author <NAME>` | Select the records this person wrote |
| `--assignee <NAME>` | Select the tasks assigned to this person |
| `--path <PATH>` | Select the records bound to this file; a directory stands for the files under it |
| `--task <NAME>` | Select the records that name this task |
| `--field <NAME[=VALUE]>` | Select the records that carry a declared field, or carry it with a value as <name>=<value> |
| `--archive` | List the archive as well |
| `--local` | List only the records under local/ |
| `--global` | List the global notebook in the home directory |
| `--limit <N>` | Print at most this many records |

One reply:

```text
$ anb list decisions charge
decision.a-charge-is-never-retried  A charge is never retried
decision.a-charge-status-is-never-cached  A charge status is never cached
2 decisions
```

## anb start

Make a task the current task.

```text
anb start [OPTIONS] <TASK>...
```

| Option | Meaning |
|---|---|
| `<TASK>` | The task's name, or text whose every part begins a word of its name or title |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb start handle timeouts
     Started task.handle-timeouts-of-the-payment-provider
             .agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md
             assignee: Ada
             branch: feat/provider-timeouts, written to the task
             next step (2 of 3): look up the charge status after a timeout
```

## anb log

Append an entry to the log of a task.

```text
anb log [OPTIONS] <TEXT>
```

| Option | Meaning |
|---|---|
| `<TEXT>` | The entry; it may have several lines |
| `--task <NAME>` | The task whose log it goes to; the current task by default |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb log "The provider completed the charge after the request timed out. A status lookup found it."
      Logged task.handle-timeouts-of-the-payment-provider
             2026-12-03 Ada/claude-code: The provider completed the charge after the request timed out. A status lookup found it.
```

## anb close

Write a task's outcome and move it to the archive.

```text
anb close [OPTIONS] [TASK]
```

| Option | Meaning |
|---|---|
| `<TASK>` | The task to close; the current task by default |
| `--outcome <TEXT>` | How the task ended: done, dropped or replaced, and why |
| `--with-records` | Move the records that name the task to the archive as well |
| `--keep-records` | Keep the records that name the task in the working set |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb close --outcome "Done: a timeout triggers a status lookup. The charge is never sent again."
      Closed task.handle-timeouts-of-the-payment-provider
             .agent-notebook/archive/tasks/task.handle-timeouts-of-the-payment-provider.md
        Kept decision.a-charge-is-never-retried
             it names this task and stays in the working set
```

## anb archive

Move records to the archive.

```text
anb archive [OPTIONS] <NAME>...
```

| Option | Meaning |
|---|---|
| `<NAME>` | The names of the records |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb archive note.provider-status-codes
    Archived note.provider-status-codes
             .agent-notebook/archive/notes/note.provider-status-codes.md
```

## anb restore

Move records from the archive back to the working set.

```text
anb restore [OPTIONS] <NAME>...
```

| Option | Meaning |
|---|---|
| `<NAME>` | The names of the records |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb restore note.provider-status-codes
    Restored note.provider-status-codes
             .agent-notebook/notes/note.provider-status-codes.md
```

## anb move

Move records between the shared notebook, local/ and the global notebook.

```text
anb move [OPTIONS] <--shared|--local|--global> <NAME>...
```

| Option | Meaning |
|---|---|
| `<NAME>` | The names of the records, moved together |
| `--shared` | Move them to the shared notebook, committed with the code |
| `--local` | Move them under local/, on this machine only |
| `--global` | Move them to the global notebook in the home directory |

One reply:

```text
$ anb move note.provider-status-codes --shared
       Moved note.provider-status-codes
             from: .agent-notebook/local/notes/note.provider-status-codes.md
             to: .agent-notebook/notes/note.provider-status-codes.md
             git: a new file; it reaches the team when it is committed
```

## anb context

Print the text a session starts with, or what a file or a message brings to it.

```text
anb context [OPTIONS] [PATH]...
```

| Option | Meaning |
|---|---|
| `<PATH>` | Print the rules and decisions bound to these files instead; a directory stands for the files under it |
| `--prompt <TEXT>` | Print the records whose names and titles share words with this message instead |
| `--global` | Use the global notebook in the home directory |

One reply:

```text
$ anb context
agent-notebook: the current task is task.handle-timeouts-of-the-payment-provider
  Title: Handle timeouts of the payment provider
  Next step (2 of 3): look up the charge status after a timeout
  Last log entry (2026-12-03, Ada/claude-code): The provider completed the charge after the request timed out. A status lookup found it.
  File: .agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Parcel weights include the packaging

Check: 1 error. Run `anb check`.
```

## anb hook

Read a hook event of an agent's harness on standard input and print what it brings to the session.

```text
anb hook [OPTIONS] --agent <AGENT>
```

| Option | Meaning |
|---|---|
| `--agent <AGENT>` | The agent whose harness runs the hook: `claude-code`, `codex`, `pi` |

One reply:

```text
$ anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}

```

## anb migrate

Rewrite a format 1 notebook in format 2.

```text
anb migrate [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--global` | Migrate the global notebook in the home directory, after a copy of it beside it |
| `--dry-run` | Print every move and every field change, and write nothing |

One reply:

```text
$ anb migrate
    Migrated 1 record to format 2
             working set: 0 tasks, 1 rule, 0 decisions, 0 notes
       Wrote .agent-notebook/config.toml
             min-version = "0.12.0"
        Next anb check
```

## anb skill

Print the reference skill, or write it into a directory.

```text
anb skill [OPTIONS] [DIRECTORY]
```

| Option | Meaning |
|---|---|
| `<DIRECTORY>` | The directory to write SKILL.md and its references into |
| `--check` | Compare the directory with the skill instead of writing it, and exit 1 when they differ |

One reply:

```text
$ anb skill .claude/skills/anb
       Wrote .claude/skills/anb
```

## anb update

Install the version the notebook requires.

```text
anb update [OPTIONS] [VERSION]
```

| Option | Meaning |
|---|---|
| `--yes` | Install without asking; use only with a person's consent |

One reply:

```text
$ anb update --yes
   Installed anb 0.12.0
             path: /home/ada/.local/share/npm/bin/anb
```
