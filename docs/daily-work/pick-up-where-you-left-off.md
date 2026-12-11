---
title: Pick up where you left off
description: 'Start a task and log where you stop, and the next session opens with the task''s next step and your last entry: after a clear, the next morning, or on another clone of the branch.'
---

You stopped halfway through a change yesterday. Or you cleared the session, or opened the branch on another machine. If the work is a task, each of those sessions opens with the task's next step and the last thing you logged. The hook that `anb setup` installed prints both when the session starts, and an agent without hooks gets them from `anb context`.

<!-- fixture: webhook-delivery -->

## Start a task

In the webhook delivery service from the [Quickstart](../start/quickstart.md), Alice picks up the task "Let a customer replay failed deliveries from the dashboard" on a new branch. `anb start` finds a task by its name or by the beginnings of words in its title, so `replay` is enough:

<!-- output -->
```text
$ git switch --quiet --create feat/replay
$ anb start replay
     Started task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
             assignee: Alice Baker
             branch: feat/replay, written to the task
```

`start` assigns the task to whoever starts it, unless it already has an assignee. [Tasks](../documentation/tasks.md#which-task-is-current) explains when the branch is recorded and how a session finds its task.

## Steps and log

A task's steps are the checkboxes in its body, and you edit them like any Markdown. Alice writes down her steps and ticks off the first, a question the task had left open. If your method already produces plans, the plan can be the task: in [Resume a plan where yesterday's session stopped](../recipes/resume-a-plan-where-yesterdays-session-stopped.md#tell-your-agent-what-to-record), the checkbox steps of a plan written with a pack of planning skills become the task's steps.

<!-- run: perl -0pi -e 's/(drops the replay\.\n)/$1\n- [x] decide whether a replay keeps the delivery id\n- [ ] add a replay endpoint to the dashboard API\n- [ ] send a replay through deliver.ts with a new id\n- [ ] show replays in the delivery list\n/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md -->

When she stops, she logs what she decided and what comes next, and the next session starts with that entry:

<!-- output -->
```text
$ anb log "A replay is a new delivery with its own webhook-id and carries the original id in webhook-replay-of. Next: the replay endpoint in the dashboard API."
      Logged task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             2026-12-01 Alice Baker: A replay is a new delivery with its own webhook-id and carries the original id in webhook-replay-of. Next: the replay endpoint in the dashboard API.
$ anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Next step (2 of 4): add a replay endpoint to the dashboard API
  Last log entry (2026-12-01, Alice Baker): A replay is a new delivery with its own webhook-id and carries the original id in webhook-replay-of. Next: the replay endpoint in the dashboard API.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
```

`anb context` shows the text a session starts with. The hook prints it again after the session is cleared or compacted, so a cleared session and tomorrow's session open on the same lines. [What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) lists those moments for each agent. An agent working on the task logs the same way, by running `anb log` in its shell. The `session-start.log-entries` [setting](../documentation/settings.md#every-setting) controls how many entries the text includes.

## Commit a task with its code

Commit the task with the code and push the branch, and every clone of that branch has the task and its log:

<!-- output -->
```text
$ git commit --quiet --all --message "Plan the replay"
```

On a fresh clone with `feat/replay` checked out, nobody has to run `anb start`: the session finds the task by the branch recorded in it ([Clone a branch and pick up its task](../recipes/clone-a-branch-and-pick-up-its-task.md#pull-on-your-other-machine)).

## A second working tree

Each working tree has its own current task. When Alice opens a second worktree for an unrelated fix, the replay task stays where it was:

<!-- output -->
```text
$ git worktree add --quiet ../webhook-backoff -b fix/backoff
$ (cd ../webhook-backoff && anb context)
agent-notebook: no current task
$ anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Next step (2 of 4): add a replay endpoint to the dashboard API
  Last log entry (2026-12-01, Alice Baker): A replay is a new delivery with its own webhook-id and carries the original id in webhook-replay-of. Next: the replay endpoint in the dashboard API.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
```

Starting a task in the new worktree changes nothing in the first.

## Close a task

When the work is done, `close` records the outcome and moves the task to the archive. By default it refuses to close a task without `--outcome`; the `close.require-outcome` [setting](../documentation/settings.md#every-setting) controls that.

<!-- run: perl -pi -e 's/- \[ \]/- [x]/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md && git commit -qam "Replay failed deliveries from the dashboard" -->

<!-- output -->
```text
$ anb close --outcome "Done: the dashboard replays a failed delivery as a new delivery that names the original in webhook-replay-of."
      Closed task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/archive/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
$ anb context
agent-notebook: no current task
```

The outcome becomes the last entry in the log, and `close` removes the branch from the task. If some steps are still unchecked, it warns you and closes the task anyway. [Decide what stays](decide-what-stays.md) is about what outlives the task.

[Tasks](../documentation/tasks.md) covers how the current task is found, by session, working tree and branch, and every option of `close`. [Resume a plan where yesterday's session stopped](../recipes/resume-a-plan-where-yesterdays-session-stopped.md) shows an agent picking up a plan at its next step.
