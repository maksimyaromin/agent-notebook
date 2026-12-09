---
title: Pick up where you left off
description: 'Start a task and log where you stop, and the next session opens on its next step and your last entry: after a clear, the next morning or on another clone of its branch.'
---

You stopped halfway through a change yesterday, or cleared the session, or opened the branch on another machine. A task you started opens each of those sessions: in [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) and [Pi](https://github.com/earendil-works/pi), the hook `anb setup` installed prints the task's next step and the last thing you logged when the session starts, so neither you nor the agent has to work out where you were.

<!-- fixture: webhook-delivery -->

## Start a task

In the webhook delivery service from [Try it in one repository](../start/try-it-in-one-repository.md), Alice picks up "Let a customer replay failed deliveries from the dashboard" on a branch of its own. `anb start` takes the task's name, or words that begin words of its title:

<!-- output -->
```text
$ git switch --quiet --create feat/replay
$ anb start replay
     Started task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
             assignee: Alice Baker
             branch: feat/replay, written to the task
```

`start` makes the person who starts a task its assignee only when it has none. [Tasks](../documentation/tasks.md) covers when a branch is recorded and how a session finds its task.

## Steps and log

A task's steps are the checkboxes in its body, and anyone edits them like any Markdown. Alice writes four and checks the first one, the question the task left open. If your method writes plans, the plan can be the task: [Resume a plan where yesterday's session stopped](../recipes/resume-a-plan-where-yesterdays-session-stopped.md) keeps a [Superpowers](https://github.com/obra/superpowers) plan's checkbox steps as the task's steps.

<!-- run: perl -0pi -e 's/(drops the replay\.\n)/$1\n- [x] decide whether a replay keeps the delivery id\n- [ ] add a replay endpoint to the dashboard API\n- [ ] send a replay through deliver.ts with a new id\n- [ ] show replays in the delivery list\n/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md -->

When she stops, she logs what she decided and what comes next. The next session starts with that entry:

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

`anb context` prints the text a session starts with. The hook prints it again after the session is cleared or compacted, so a cleared session and tomorrow's session open on the same lines. [What a session receives](../documentation/what-a-session-receives.md) lists those moments for each agent. An agent working on the task logs the same way, with `anb log` from its shell, and `session-start.log-entries` in [Settings](../documentation/settings.md) sets how many entries the text holds.

## Commit a task with its code

Commit the task with the code and push the branch, and every clone of that branch has the task and its log:

<!-- output -->
```text
$ git commit --quiet --all --message "Plan the replay"
```

A fresh clone with `feat/replay` checked out finds the task by the branch it records, with no `anb start` ([Clone a branch and pick up its task](../recipes/clone-a-branch-and-pick-up-its-task.md)).

## A second working tree

Each working tree has its own current task. Alice opens a second worktree for an unrelated fix, and the replay task stays where it was:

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

## Close it

When the work is done, `close` writes the outcome and moves the task to the archive. By default it refuses to close a task without `--outcome` (`close.require-outcome` in [Settings](../documentation/settings.md)).

<!-- run: perl -pi -e 's/- \[ \]/- [x]/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md && git commit -qam "Replay failed deliveries from the dashboard" -->

<!-- output -->
```text
$ anb close --outcome "Done: the dashboard replays a failed delivery as a new delivery that names the original in webhook-replay-of."
      Closed task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/archive/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
$ anb context
agent-notebook: no current task
```

The outcome became the last entry of the log, and `close` took the branch out of the task. It warns when steps are still unchecked and closes the task anyway. [Decide what stays](decide-what-stays.md) is about what outlives the task.

[Tasks](../documentation/tasks.md) covers how the current task is found, by session, working tree and branch, and every option of `close`. [Resume a plan where yesterday's session stopped](../recipes/resume-a-plan-where-yesterdays-session-stopped.md) shows an agent picking up a plan at its next step.
