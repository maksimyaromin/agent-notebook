---
title: Clone a branch and pick up its task
description: 'If you plan changes with OpenSpec on Pi, each change becomes a task that knows its branch, and whoever pulls or clones the branch starts a session with the change and the last log entry without typing a command.'
---

Uses: [Pi](https://github.com/earendil-works/pi) with [OpenSpec](https://github.com/Fission-AI/OpenSpec), set up with `anb setup --agent pi`.

If you plan changes with [OpenSpec](https://github.com/Fission-AI/OpenSpec) and work in [Pi](https://github.com/earendil-works/pi), each change can become a task that knows its branch. Whoever pulls or clones that branch, on another machine or another day, starts a session with the change and the line the last session wrote about where it stopped, without typing a command first. If you don't use OpenSpec, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Set it up

Install OpenSpec as its own instructions say; `openspec init --tools pi --scope project` puts its skills in `.agents/skills/`, where Pi finds them. Then, with `anb` installed, set up the notebook for Pi and commit:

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

The extension setup writes gives each Pi session the notebook's text before your first prompt. Pi asks you once to trust the project, and runs its extensions from then on.

## Tell your agent what to record

A task is the notebook's record of a piece of work: a file with its steps and a dated log of where each session stopped. Paste this into [`AGENTS.md`](https://agents.md/), after the block setup wrote, and the agent keeps one for each OpenSpec change, from the proposal until the change is archived:

```markdown
## OpenSpec and agent-notebook

OpenSpec keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. A change is a task that links its directory (`anb add task "<change>" --link openspec/changes/<name>/`), made current with `anb start` when the change is proposed. When the change is archived, the task is closed with `anb close --outcome`.
```

## Start the change on its branch

Create the branch before you start the task. `anb start` makes the task current, the one a session in this working tree starts with, and on any branch but the default one it also writes the branch's name into the task:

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
```

<!-- run: git add --all && git commit -qm "Start the Retry-After change" && git clone -q --branch retry-after . ../laptop -->

## Log where you stop

Tell the agent to stop for the day and it logs where the work stands. The entry goes into the commit with the code:

<!-- output -->
```text
$ anb log "Task 1.1 of the change is done: next() takes the Retry-After value. Parsing the header is next."
      Logged task.honour-retry-after-on-429-and-503
             2026-12-01 Alice Baker: Task 1.1 of the change is done: next() takes the Retry-After value. Parsing the header is next.
```

<!-- run: git commit -qam "Log where the Retry-After change stopped" -->

## Pull on the other machine

Here a second directory, `../laptop`, stands in for your other machine: a checkout of the repository that already has the branch from the day before. A `git pull` there brings the code and the log entry, and `anb context` prints what a Pi session in that checkout starts with:

<!-- output -->
```text
$ (cd ../laptop && git pull --quiet && anb context)
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Task 1.1 of the change is done: next() takes the Retry-After value. Parsing the header is next.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

If the branch is new on that machine, `git switch retry-after` after the pull does the same. `anb` takes the open task whose `branch` field names the branch checked out, so the checkout needs no state of its own, and a fresh clone of the branch starts the same way. A task you made current there yourself with `anb start` comes before it while you stay on that branch. When the change is archived, `anb close` moves the task to the archive and removes its `branch` field.

## Make it yours

Any planner that works on a branch fits: name its unit of work where the paragraph names an OpenSpec change, and its directory after `--link`. On [Claude Code](https://code.claude.com/docs/en/overview), run `anb setup --agent claude-code` and paste the paragraph into `CLAUDE.md`; on [Codex](https://github.com/openai/codex), run `anb setup --agent codex` and keep it in `AGENTS.md`. To have the agent also record what `design.md` decides and which code carries each capability, add the sentences our run had:

```markdown
What `design.md` decides is a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). The code of a capability gets a note bound to it that links the capability's spec (`anb add note "<capability>" --path <file> --link openspec/specs/<capability>/spec.md`).
```

## What your teammates get

A teammate who pulls or clones the branch starts with the same task and log entry. On their machine they install `anb` and OpenSpec, as on yours, and trust the project in Pi once; the skills, the extension and the paragraph come with the repository. Each working tree keeps its own current task under `.agent-notebook/local/`, which git ignores, so your `anb start` never changes theirs.

## When we ran it

A person made the branch and started the task, and two Pi sessions proposed the change with OpenSpec, did its first task, committed it and logged where they stopped. In a fresh clone of the branch, a new session asked only "What is this branch for, and what is left to do?" started with the task and its last log entry, and its answer named the change and listed the tasks left. In another session in that clone, with the project not trusted, no extension ran, and the agent fetched the task itself with `anb context` and gave the same answer. The runs are on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) shows a task kept without a planner, and [Recipes](index.md) lists the others.
