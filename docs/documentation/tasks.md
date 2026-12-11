---
title: Tasks
description: 'How the current task of a session is found, what start, log and close write, what a session sees of a task, and what close does with the records that name it.'
---

A task records a piece of work in progress, including where it stopped. The next session to open on it, yours or a teammate's on another clone, starts with the task's title, its next step and the last entry of its log. Whoever works on the task, you or the agent, adds to that log with `anb log`.

To find the current task, `anb` asks the session, then the working tree, then the branch. `anb start` writes the first two, and the branch answers through a field that's committed in the task. `anb close` ends a task with an outcome and keeps or archives the records that name it.

## Which task is current

The first of these places that answers decides:

| Place | Written by | Holds |
|---|---|---|
| the session | `anb start` run inside an agent's session | the task of that session, in `local/state/sessions/<id>` |
| the working tree | `anb start` | the task and the branch checked out when it ran, in `local/state/task`; it counts only while that branch is checked out, and on every branch when it ran on a detached HEAD, which records no branch |
| the branch | the task's own `branch` field | the one open task whose `branch` names the checked-out branch |

Only an open task counts: a task in the archive is never current.

The session comes first so that two agents in the same working tree can work on different tasks. `anb` knows which session it's in from `ANB_SESSION`, which the hooks of Claude Code and Pi export, or from `CODEX_THREAD_ID`, which Codex sets in every shell command ([Settings](settings.md#environment-variables)). A session's file is removed `session.forget-after-days` after its last change.

When you run `anb start` in your own terminal, it sets the working tree's file, and a new session falls back to that. Switch to another branch and it stops counting. Switch back and the task is current again.

The branch answers in every clone. The `branch` field is committed with the task, so a fresh clone of that branch, on another machine or in another agent, finds the task without any file under `local/`. Here Alice starts the replay task on its branch, logs where she stopped, and commits:

<!-- fixture: webhook-delivery -->
<!-- run: printf '\n- [x] list failed and held deliveries on the dashboard\n- [ ] send a delivery again under a new id\n- [ ] show the replay beside the original\n' >> .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md -->
<!-- run: git commit -qam "Plan the replay task" && git switch -q -c replay-from-dashboard -->

<!-- output -->
```text
$ anb start replay
     Started task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
             assignee: Alice Baker
             branch: replay-from-dashboard, written to the task
             next step (2 of 3): send a delivery again under a new id
$ anb log "The dashboard lists failed and held deliveries. Sending one again waits on the delivery id: a receiver that deduplicates on it would drop a replay that kept it."
      Logged task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             2026-12-01 Alice Baker: The dashboard lists failed and held deliveries. Sending one again waits on the delivery id: a receiver that deduplicates on it would drop a replay that kept it.
```

<!-- run: git commit -qam "Log where the replay work stands" -->

A second clone of the branch has no state of its own, and it finds the same task through the `branch` field:

<!-- output -->
```text
$ git clone -q --branch replay-from-dashboard . ../second-clone
$ (cd ../second-clone && anb context)
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Next step (2 of 3): send a delivery again under a new id
  Last log entry (2026-12-01, Alice Baker): The dashboard lists failed and held deliveries. Sending one again waits on the delivery id: a receiver that deduplicates on it would drop a replay that kept it.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
```

`anb context` prints the text a session-start hook prints. The next step is the first unchecked box. The text includes the last entries of the log, as many as `session-start.log-entries` sets ([Settings](settings.md#every-setting)), and it names the assignee when that's someone other than the person asking.

If two open tasks name the same branch, the branch can't answer. The session-start text then names both and asks for `anb start <name>`, and `anb check` warns with `shared-branch`. If none of the places answers, the text says `no current task`, and everything else works as usual.

## What start writes

`anb start` takes a task's name, or text in which every word begins a word of one open task's name or title, like `anb start replay` above. It records the task for the working tree and, when it runs inside a session, for that session. Other working trees aren't affected. In the task's file it writes:

- `assignee`, the person who starts the task, if the task has none. That person is `ANB_AUTHOR` when it's set, and git's `user.name` otherwise.
- `branch`, the checked-out branch, if `start.record-branch` is on ([Settings](settings.md#every-setting)) and the branch isn't the repository's default one. The default branch is the one `origin`'s HEAD names, or else `init.defaultBranch`, `main` or `master`.

Starting a closed task is refused with `closed-task`; `anb restore` reopens it.

## Steps and log

A task's steps are the task-list items in its body, `- [ ]` and `- [x]`, at any indentation. An item inside a fenced code block is a quotation and doesn't count. You check a box by editing the file: `anb` reads the steps and never writes them.

The log is the run of dated list items at the end of the body:

```markdown
- 2026-12-01 Alice Baker/claude-code: The 429 branch is in; the cap at 24 hours waits for a test.
```

Each entry has the form `- <date> <author>[/<agent>]: <text>`. `anb log` appends one to the current task, or to the task named with `--task`, and leaves every other byte of the file as it was. The author is found the same way as a record's author. The agent comes from `ANB_AGENT`, or is `codex` in a command Codex runs. An entry can span several lines, but a blank line inside it is left out, because it would end the log there.

## Closing a task

`anb close` ends the current task, or the task you name:

1. It appends the outcome as the last log entry. `--outcome` is required while `close.require-outcome` is on ([Settings](settings.md#every-setting)); without it `close` refuses with `no-outcome`.
2. It removes the `branch` field, so no clone of the branch finds a closed task.
3. It moves the file to `archive/tasks/`, or to `local/archive/tasks/` for a personal task.
4. It stops the task being current, in the working tree and in every session that named it.
5. It warns if steps are still unchecked, and closes the task anyway.

The records that belong to a task are the ones whose `task` field names it: decisions, notes and child tasks alike. A record that names the task only in `links` or in its body isn't one of them. By default they stay in the working set when the task closes. Set `close.records` to `"archive"` to archive them with the task, or choose for one close with `--with-records` or `--keep-records`, which override the setting. Back in Alice's clone, a decision written while the task was current names it, and `close` keeps it:

<!-- output -->
```text
$ anb add decision "A replay gets a new delivery id" --body "A receiver that deduplicates on the delivery id would drop a replay that kept it. The replay names the delivery it repeats."
       Added decision.a-replay-gets-a-new-delivery-id
             .agent-notebook/decisions/decision.a-replay-gets-a-new-delivery-id.md
             author: Alice Baker (git user.name)
             task: task.let-a-customer-replay-failed-deliveries-from-the-dashboard
$ anb close --outcome "Replaced: sending again moves into the dashboard redesign. The listing is in, and the decision on the delivery id stands."
      Closed task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/archive/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
        Kept decision.a-replay-gets-a-new-delivery-id
             it names this task and stays in the working set
warning: 2 steps are unchecked
$ anb context
agent-notebook: no current task
```

A closed task keeps its whole log in the archive, with the outcome as the last entry. `anb restore` moves it back to `tasks/`, where `anb start` can pick it up again.

## Working files

A task's working files go in `.agent-notebook/local/files/<task>/`: drafts, logs, the output of a run, anything the work produced that nobody else needs. `anb show` on the task lists them with their sizes. `close` leaves them where they are and names the directory in its reply. They're under `local/`, so git ignores them and no other clone has them.

## Parent tasks

On a task, the `task` field names its parent. `anb add task` fills it in with the current task, as it does for any record, and `--no-task` leaves it out. `anb show` on the parent lists every record that names it, child tasks included, and `close --with-records` archives the children along with the parent.

## Work without tasks

You can use agent-notebook without tasks: rules, decisions, notes, bindings and the check all work the same with `tasks/` empty. A record written while no task is current has no `task` field, and the session-start text says `no current task`. If you track work in another tool, leave tasks out. If you do use them, a method can declare its own fields on tasks ([Records](records.md#declared-fields)).

[Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) walks through a day of work with these commands, and [Commands](commands.md) lists every option of [`start`](commands.md#anb-start), [`log`](commands.md#anb-log) and [`close`](commands.md#anb-close).
