---
title: Clone a branch and pick up its task
description: 'anb start writes the branch into the task, so a fresh clone of that branch opens on the task and its last log entry. Recorded with Pi and OpenSpec.'
---

Recorded with Pi and OpenSpec. The setting shown is `start.record-branch`, which [Settings](../documentation/settings.md) defines.

On any branch but the repository's default one, `anb start` writes the checked-out branch into the task file. Commit it, and a fresh clone of that branch opens on the task: the session-start text names it with its last log entry, and nobody runs `anb start` again. The working tree's own note of its current task stays in `.agent-notebook/local/`, which git does not carry, so on a new machine or in a new directory the branch in the task file is what finds the task.

## Pi, OpenSpec and a notebook

OpenSpec is installed and initialised as its own instructions say. In the run on this page, `openspec init --tools pi --scope project` wrote OpenSpec's skills into `.agents/skills/`, where Pi finds skills. The notebook is set up for Pi:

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

The extension in `.pi/extensions/` passes Pi's events to `anb hook` and hands the session-start text to the session before its first prompt. Pi loads a project's extensions only after the person trusts the project. Until then the block in `AGENTS.md` is what asks the agent to run `anb context`. [What a session receives](../documentation/what-a-session-receives.md) describes both.

The team's paragraph in `AGENTS.md` ties an OpenSpec change to a task:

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

`start` made Alice the assignee and wrote `branch: retry-after` into the task. The day ends with a log entry of where the work stopped:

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

The clone has no record of a current task, so anb takes the one open task whose `branch` is the checked-out branch. [Tasks](../documentation/tasks.md) gives the order in which anb looks for the current task, and what it prints when two open tasks name the same branch. When a session in a clone opens with no task, [When nothing arrived](../daily-work/when-nothing-arrived.md) gives the order in which to look.

## A run with Pi

On 2026-12-08, Pi 1.8.0 worked in this setup with OpenSpec 2.3.0. A person had created the branch and started the task, as above. A first session was asked to propose the change with OpenSpec for the current task, and a second to apply only the first task of the change, commit it on the branch and stop for the day. The agent logged where it stopped with `anb log`, in this entry, shortened with … where the record of the run is:

```text
Completed OpenSpec task 1.1 … Retry-After parsing and response integration remain.
```

Then the branch was cloned, and in the clone a new session was asked "What is this branch for, and what is left to do?", with no `anb start`. Trusting the project is Pi's question to a person, and nobody sat at this run. The clone session ran first with Pi's `--no-approve` flag, then again with `--approve` in place of a person's trust.

With `--no-approve`, no hook ran. The agent ran `anb context`, `anb list` and `anb show` itself first, and described the task: task 1.1 done and the steps left.

With `--approve`, the extension handed the session the task in its session-start text. The hook prints that text on four lines. The record of the run keeps it only shortened with …, and joins its lines with " / ":

```text
agent-notebook: the current task is task.honour-retry-after-on-429-and-503 / Title: … / Last log entry (…): Completed OpenSpec task 1.1 … / File: …
```

The agent's answer named what the branch is for, said that one of the change's five tasks was done and listed what was left.

## A closed task has no branch

`anb close` removes the `branch` field when it moves a task to the archive, so a closed task is not found by its branch. In an earlier run on the same day, where the agent made the task itself and was then asked to archive the OpenSpec change, it closed the task in the same session, and the session on the fresh clone opened on no current task.
