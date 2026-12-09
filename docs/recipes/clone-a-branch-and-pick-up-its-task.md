---
title: Clone a branch and pick up its task
description: 'OpenSpec with Pi: a change is a task that knows its branch, so a fresh clone of the branch opens its session on the task and its last log entry.'
---

Uses: [Pi](https://github.com/earendil-works/pi), [OpenSpec](https://github.com/Fission-AI/OpenSpec), `anb setup --agent pi`.

[OpenSpec](https://github.com/Fission-AI/OpenSpec) plans a change as a proposal, a design and a list of tasks in its own directory. With the team's paragraph below, the agent also records the change as a task, and the task knows its branch. Whoever clones that branch, on another machine or on another day, opens a [Pi](https://github.com/earendil-works/pi) session on the task and its last log entry without typing a command first. The branch gets into the task when `anb start` runs on any branch but the repository's default one: it writes the branch's name into the task file, which is committed with the code. [Settings](../documentation/settings.md) describes `start.record-branch`, which is on by default.

## Pi, OpenSpec and a notebook

Install OpenSpec as its own instructions say. `openspec init --tools pi --scope project` writes OpenSpec's skills into `.agents/skills/`, where Pi finds skills. Then set up the notebook for Pi:

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb setup --agent pi
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .pi/extensions/agent-notebook.ts
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
$ git add --all
$ git commit --quiet --message "Set up agent-notebook for Pi"
```

The extension in `.pi/extensions/` passes Pi's events to `anb hook` and gives the session its session-start text with the first prompt. Pi loads a project's extensions only after the person trusts the project. Until then the block in [`AGENTS.md`](https://agents.md/) asks the agent to run `anb context` itself. [What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) describes both.

The team's paragraph in `AGENTS.md` makes an OpenSpec change a task: the agent adds the task with a link to the change's directory when the change is proposed, writes what `design.md` decides as decisions on the code, and closes the task when the change is archived:

```markdown
## OpenSpec and agent-notebook

OpenSpec keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. A change is a task that links its directory (`anb add task "<change>" --link openspec/changes/<name>/`), made current with `anb start` when the change is proposed. What `design.md` decides is a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). The code of a capability gets a note bound to it that links the capability's spec (`anb add note "<capability>" --path <file> --link openspec/specs/<capability>/spec.md`). When the change is archived, the task is closed with `anb close --outcome`.
```

## A task on its branch

Alice creates the branch first and starts the task on it, so that `start` has a branch to write:

<!-- output -->
```text
$ git switch --quiet --create retry-after
$ anb add task "Honour Retry-After on 429 and 503" --link openspec/changes/retry-after/
       Added task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             author: Alice Baker (git user.name)
$ anb start task.honour-retry-after-on-429-and-503
     Started task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             assignee: Alice Baker
             branch: retry-after, written to the task
$ git add --all
$ git commit --quiet --message "Start the Retry-After change"
```

At the end of the day Alice logs where the work stopped:

<!-- output -->
```text
$ anb log "Task 1.1 of the change is done: next() takes the Retry-After value. Parsing the header is next."
      Logged task.honour-retry-after-on-429-and-503
             2026-12-01 Alice Baker: Task 1.1 of the change is done: next() takes the Retry-After value. Parsing the header is next.
$ git commit --quiet --all --message "Log where the Retry-After change stopped"
```

## A fresh clone

On another machine, or in another directory, Alice clones the branch. Nothing under `local/` comes with it, and `anb context` there prints what a session in the clone starts with:

<!-- output -->
```text
$ git clone --quiet --branch retry-after . ../laptop
$ (cd ../laptop && anb context)
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Task 1.1 of the change is done: next() takes the Retry-After value. Parsing the header is next.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

Each working tree keeps its own note of the current task in `local/`, which git ignores. The clone has none, so `anb context` takes the open task whose `branch` is the checked-out branch. `anb close` removes the `branch` field when it moves a task to the archive, so a closed task never opens a session. [Tasks](../documentation/tasks.md#which-task-is-current) gives the order in which the current task is looked for, and what happens when two open tasks name the same branch. When a session in a clone opens with no task, [When nothing arrived](../daily-work/when-nothing-arrived.md) gives the order in which to look.

## What your team shares

The task file, with its log and its branch, is committed, so anyone who clones the branch gets the work in progress: a teammate, a reviewer, or you on a laptop. OpenSpec's change directory is committed beside it, and the task links it. What each working tree marks as current stays in `local/`, so one person's `anb start` never changes another's.

## When we ran it

We set this up with Pi and OpenSpec on a copy of the service. A person made the branch and started the task, and two Pi sessions proposed the change with OpenSpec, did its first task, committed it and logged where they stopped. Then we cloned the branch and asked a new session in the clone what the branch is for and what is left, with no `anb start`. The session started on the task and its last log entry, and its answer named the change, said how far it had got and listed what was left. Pi asks a person to trust a project, and nobody sat at this run, so we approved it with Pi's own flag. In a second run without that approval no extension ran, and the agent fetched the task itself with `anb context` and gave the same answer. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the run.

[Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) shows the same task kept without a method, and [A webhook service and its notebook](index.md) lists the other recipes.
