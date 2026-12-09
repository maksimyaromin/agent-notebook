---
title: Resume a plan where yesterday's session stopped
description: 'If you plan with Superpowers, the plan becomes a task in your repository, and the next session, yours tomorrow or a teammate''s on the branch, starts with its next unchecked step and the last log entry.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview) with [Superpowers](https://github.com/obra/superpowers), set up with `anb setup --agent claude-code --level session`.

If you plan with [Superpowers](https://github.com/obra/superpowers), you can stop a plan halfway and nobody has to retell where it stood. Tomorrow's session, or a teammate's on a clone of the branch, starts with the plan's next unchecked step and the line the last session wrote about where it stopped. If you don't use Superpowers, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Set it up

With `anb` installed ([Setup](../documentation/setup.md#install-anb)), run setup and commit what it writes:

<!-- output -->
```text
$ anb setup --agent claude-code --level session
       Wrote .agent-notebook/config.toml
             delivery.first-touch = false
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             1 hook entry: SessionStart
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
```

<!-- run: git add --all && git commit -qm "Set up agent-notebook" -->

`--level session` installs only the hook that runs when a session starts. Leave it out and the agent also gets the rules and decisions about a file the first time it opens that file. In a `CLAUDE.md` you already keep, setup adds its block after your text.

## Tell your agent what to record

Superpowers saves its designs and plans under `docs/superpowers/`. Paste this into `CLAUDE.md`, under the block setup wrote, and the plan becomes a task in the notebook instead: one file with the plan's checkbox steps and a dated log of where each session stopped. `anb start` makes it the current task, the one a new session in this working tree starts with, and `anb close` ends it with a line on how the work went.

```markdown
## Designs and plans

Designs and plans live in the notebook in `.agent-notebook/`, written with `anb`, and not under `docs/superpowers/`. A design from brainstorming is a note of its task (`anb add note "<topic> design" --task <task> --body-file <file>`). An implementation plan is a task whose body is the plan with its checkbox steps (`anb add task "<feature>" --body-file <file>`), made current with `anb start`. When a step is done, check its box in the task's file, and log each stop with `anb log`. Finishing the branch ends with `anb close --outcome`.
```

## Plan, do one step, and stop

Ask for the work as you would anyway. This is the message we sent Claude Code, less one sentence that told the agent nobody would answer its questions or approve the plan, so it chose for itself:

```text
I want the service to honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day. Brainstorm it, write the plan, do the first step of the plan only, then stop and leave a note of where you stopped.
```

When the session ended, the working tree held the design, the plan and the test the first step added:

<!-- run: printf '%s\n' '- [x] 1. Add a failing test: a 429 with Retry-After: 120 is retried 120 seconds later' '- [ ] 2. Give `next()` a fourth argument, the Retry-After value, and use it on 429 and 503' '- [ ] 3. Cap the wait at one day' '- [ ] 4. Pass the header from send() in src/deliver.ts' | anb add task "Honour Retry-After on a 429 or 503" --body-file - && anb start task.honour-retry-after-on-a-429-or-503 && anb add note "Retry-After design" --task task.honour-retry-after-on-a-429-or-503 --body "On a 429 or 503 with a Retry-After header, the next attempt waits the time the header names, at most one day, in place of the backoff. Every other status keeps the backoff." && printf '\n%s\n' 'test("a 429 with Retry-After: 120 is retried 120 seconds later", () => {' '  assert.deepEqual(next(429, 0, now, "120"), { kind: "retry", at: new Date("2026-03-02T10:02:00Z") });' '});' >> test/retry.test.ts && anb log "Stopped after step 1: the new test fails as it should. Resume at step 2." -->

<!-- output -->
```text
$ git status --short
 M test/retry.test.ts
?? .agent-notebook/notes/note.retry-after-design.md
?? .agent-notebook/tasks/task.honour-retry-after-on-a-429-or-503.md
```

## Open tomorrow's session

Start a new session the next morning. Its hook prints this into the session before you type anything, and `anb context` prints the same at a terminal:

<!-- output -->
```text
$ anb context
agent-notebook: the current task is task.honour-retry-after-on-a-429-or-503
  Title: Honour Retry-After on a 429 or 503
  Next step (2 of 4): 2. Give `next()` a fourth argument, the Retry-After value, and use it on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Stopped after step 1: the new test fails as it should. Resume at step 2.
  File: .agent-notebook/tasks/task.honour-retry-after-on-a-429-or-503.md
```

The next step is the first unchecked box, and the last log entry is the last line of the task's file. We told the second session only "Carry on with the Retry-After plan.", and it read the task and the design and went on from step 2.

## Make it yours

Nothing in the task depends on Superpowers. A plan from another planner, or one you write by hand, resumes the same way as long as its steps are checkbox items in the task: `anb add task "<feature>" --body-file plan.md`, then `anb start`. To have the agent also record what the design decides, so it comes back with the code it is about, add the sentence our run had:

```markdown
What the design decides becomes a decision bound to the code once the code exists (`anb add decision "<decision>" --path <file>`).
```

## What your teammates get

When the plan runs on a branch other than the default one, `anb start` writes the branch into the task, so a teammate who clones that branch starts with the same next step and log entry; all they need on their machine is `anb`. A teammate on [Codex](https://github.com/openai/codex) gets the same text when one of you runs `anb setup --agent codex` and they review the project's hooks in Codex once.

## When we ran it

With the decision sentence in its paragraph, the first session wrote the design as a note and the plan as a task, did step 1 and logged where it stopped. The second session, a new process, worked through steps 2 to 4, checked every box and closed the task. On the way it recorded the plan's choice as a decision bound to the lines of `src/retry.ts` that carry it out, and confirmed that the service's older retry decision still held for the lines it had rewritten. The runs are on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) shows a task kept without a planner, and [Recipes](index.md) lists the others.
