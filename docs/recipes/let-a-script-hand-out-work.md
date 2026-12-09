---
title: Let a script hand out work
description: 'A shell loop picks the open task with the highest priority from anb list --json, starts it, and runs the agent with "Do the current task." Recorded with OpenCode and a method of the team''s own.'
---

Recorded with OpenCode and a method of the team's own. The settings shown are `--json` for the script and `close.records = "archive"`.

A script can choose the task and tell the agent nothing more than "Do the current task." It reads the open tasks with `anb list tasks --json`, picks one and runs `anb start` on it. From then on `anb context` in that working tree names that task, and an agent that runs `anb context` when it starts opens on it. anb has no adapter for OpenCode and writes no hook for it, so here the block that `anb setup --agent agents-md` writes into `AGENTS.md` is what asks the agent to run `anb context`, and `anb context <path>` before it changes a file.

## Method in two files

The method's settings declare a priority for tasks and archive a task's records when the task is closed. [Settings](../documentation/settings.md) defines `close.records` and declared fields:

<!-- fixture: webhook-delivery -->
<!-- run: printf '[fields.priority]\non = ["task"]\nvalues = ["p0", "p1", "p2", "p3"]\n\n[close]\nrecords = "archive"\n' > anb.toml -->

<!-- output -->
```text
$ cat anb.toml
[fields.priority]
on = ["task"]
values = ["p0", "p1", "p2", "p3"]

[close]
records = "archive"
$ anb setup --agent agents-md --extends anb.toml
       Wrote .agent-notebook/config.toml
             extends = ["anb.toml"]
             1 field declared by it: priority
   Unchanged .agent-notebook/.gitignore
       Wrote AGENTS.md
             the agent-notebook block
```

`--agent agents-md` wrote the block and no hook and no skill. The method itself is a paragraph after the block:

<!-- run: printf '\n## Our method\n\nTasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done.\n' >> AGENTS.md -->

```markdown
## Our method

Tasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done.
```

The team writes its tasks with a priority:

<!-- output -->
```text
$ anb add task "Honour Retry-After on 429 and 503" --field priority=p1 --body "Wait the time the Retry-After header names before the next attempt, never more than one day."
       Added task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             author: Alice Baker (git user.name)
$ anb add task "Add a delivery dashboard" --field priority=p3
       Added task.add-a-delivery-dashboard
             .agent-notebook/tasks/task.add-a-delivery-dashboard.md
             author: Alice Baker (git user.name)
```

<!-- run: perl -pi -e 's/^(created: .*)$/$1\npriority: p2/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md -->

The replay task already in the notebook gets `p2` in its file, and the setup is committed:

<!-- output -->
```text
$ git add --all
$ git commit --quiet --message "Set up agent-notebook with our method"
```

## A loop that starts tasks

One turn of the loop is three lines:

```sh
task=$(anb list tasks --json | jq -rs 'map(select(.fields.priority)) | sort_by(.fields.priority) | .[0].name')
anb start "$task"
opencode run "Do the current task."
```

`anb list tasks --json` prints one JSON object for each open task, so `jq -s` reads them as one array. The tasks without a priority drop out, and `p0` sorts before `p1` as text. [JSON output](../documentation/json-output.md) gives the fields of each object. The first two lines, run here as one, and what `anb context` prints after them:

<!-- output -->
```text
$ anb start "$(anb list tasks --json | jq -rs 'map(select(.fields.priority)) | sort_by(.fields.priority) | .[0].name')"
     Started task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             assignee: Alice Baker
$ anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

That is the text the agent reads when it follows the block. The task's name is in it, and nobody typed it into the agent.

## A run with OpenCode

On 2026-12-08 one turn of this loop ran in a repository set up as above, with OpenCode 2.4.6. The run added `--standalone`, `--auto` and flags for the model and for JSON output to `opencode run`. The loop picked the Retry-After task, at `p1`, and started it. The agent's first words:

```text
I'll inspect the current task and the retry implementation, then make and verify the requested change.
```

- Its first shell commands were `anb --help` and `anb context`.
- It ran `anb context src/retry.ts` before its first patch, as the block asks.
- It ran `anb bind`, `anb log` and `anb close --outcome`, and the task is in `.agent-notebook/archive/`.

No hook ran in this setup, so everything the agent learned from the notebook it fetched with those commands.

## Closing archives its records

With `close.records = "archive"`, `close` moves the records that name the task to the archive with it. A note written while the task is current names the task:

<!-- output -->
```text
$ anb add note "Retry-After is read as seconds or as an HTTP date"
       Added note.retry-after-is-read-as-seconds-or-as-an-http-date
             .agent-notebook/notes/note.retry-after-is-read-as-seconds-or-as-an-http-date.md
             author: Alice Baker (git user.name)
             task: task.honour-retry-after-on-429-and-503
$ anb close --outcome "Done: a 429 or 503 waits the Retry-After time, at most one day."
      Closed task.honour-retry-after-on-429-and-503
             .agent-notebook/archive/tasks/task.honour-retry-after-on-429-and-503.md
    Archived note.retry-after-is-read-as-seconds-or-as-an-http-date
```

[Tasks](../documentation/tasks.md) describes `close` and its options for one task.
