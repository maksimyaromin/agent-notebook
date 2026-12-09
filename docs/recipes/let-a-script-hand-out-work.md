---
title: Let a script hand out work
description: 'A method of your own in two files, and a shell loop that starts the most urgent open task and runs OpenCode with "Do the current task." The agent finds out which task that is from the notebook.'
---

Uses: [OpenCode](https://opencode.ai/), a method of your own, `anb setup --agent agents-md`.

Your team's own method can be two files: a settings file that declares a priority for tasks and archives a task's records when it closes, and a paragraph in [`AGENTS.md`](https://agents.md/) that says how to work a task. A shell loop then picks the most urgent open task, starts it, and runs [OpenCode](https://opencode.ai/) with one message, `Do the current task.` The agent learns which task that is by running `anb context`, so nobody types the task's name. When the agent closes the task, the notes written for it go to the archive with it. agent-notebook writes no hook for OpenCode. Instead, `anb setup --agent agents-md` writes a block into `AGENTS.md` that asks the agent to run `anb context` when it starts, and `anb context <path>` before it changes a file.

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

The method itself is a paragraph after that block:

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

That's the text the agent reads when it follows the block.

This is one turn, for one agent at a time. agent-notebook keeps no queue and doesn't claim a task for anyone: `anb start` makes a task current in this working tree, and a second loop in another working tree can start the same task.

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

[Tasks](../documentation/tasks.md#closing-a-task) describes `close` and its options for one task.

## What your team shares

The settings file and the paragraph are committed, so every clone works the method the same way, and the priorities are fields in committed task files that anyone can change in a pull request. The archive keeps each closed task with its outcome and the notes written for it.

## When we ran it

We ran one turn of this loop with OpenCode on a copy of the service set up as above. The loop picked the Retry-After task, the most urgent one, and started it. OpenCode began with `anb --help` and `anb context`, which named the task. It ran `anb context src/retry.ts` before its first patch, as the block asks, bound the retry decision to its new lines, logged its work and closed the task, which went to the archive. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the run.

[Bring any other agent](bring-any-other-agent.md) shows an agent whose hooks run `anb context` at the start of a session, and [A webhook service and its notebook](index.md) lists the other recipes.
