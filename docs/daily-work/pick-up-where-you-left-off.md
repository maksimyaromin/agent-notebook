---
title: Pick up where you left off
description: 'Start a task, log where you stopped, and the next session opens on its next step and your last entry, after a clear, the next day or in another clone of its branch.'
---

A task you start becomes the current task of your working tree, and every session that starts there with anb's hooks opens on it: the title, the next unchecked step and the last entry of its log. So tomorrow's session opens on the step you reached and the last thing you logged, and the log entry is where you tell it where you stopped.

<!-- fixture: webhook-delivery -->

## Start a task

Alice picks up "Let a customer replay failed deliveries from the dashboard" on a branch of its own. `anb start` takes the task's name, or words that begin words of its title:

<!-- output -->
```text
$ git switch --quiet --create feat/replay
$ anb start replay
     Started task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
             assignee: Alice Baker
             branch: feat/replay, written to the task
```

`start` made Alice the assignee, since the task had none, and wrote the branch into the task. [Tasks](../documentation/tasks.md) covers when a branch is recorded and how a session finds its task.

## Steps and log

A task's steps are the checkboxes in its body, and anyone edits them like any Markdown. Alice writes four and checks the first one, the question the task left open.

<!-- run: perl -0pi -e 's/(drops the replay\.\n)/$1\n- [x] decide whether a replay keeps the delivery id\n- [ ] add a replay endpoint to the dashboard API\n- [ ] send a replay through deliver.ts with a new id\n- [ ] show replays in the delivery list\n/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md -->

When she stops, she logs what she settled and what comes next. The next session reads that entry before anything else:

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

`anb context` prints the text a session starts with. Where anb is set up for your agent, its session-start hook prints the same text when a session starts, and again after `/clear` or a compaction, so a cleared session and tomorrow's session open on the same lines. An agent working on the task logs the same way, with `anb log` from its shell. [What a session receives](../documentation/what-a-session-receives.md) gives each harness's moments, and `session-start.log-entries` in [Settings](../documentation/settings.md) sets how many entries the text carries.

## Commit a task with its code

The task is a file in the repository, and its log lives in that file. Once you commit it with the code and push the branch, it reaches every clone of that branch:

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

The new worktree has no current task until someone starts one there, and starting one changes nothing in the first. git checks a branch out in one worktree at a time; once the first worktree has moved off `feat/replay`, a worktree that checks it out finds the replay task by its branch, the same way a clone does.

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

The outcome became the last entry of the log, and the branch was removed from the task. No session opens on a closed task. `close` warns when steps are still unchecked and closes the task anyway. [Decide what stays](decide-what-stays.md) is about what outlives the task.

[Tasks](../documentation/tasks.md) covers how the current task is found, by session, working tree and branch, and every option of `close`. [Resume a plan where yesterday's session stopped](../recipes/resume-a-plan-where-yesterdays-session-stopped.md) shows an agent picking up a plan at its next step.
