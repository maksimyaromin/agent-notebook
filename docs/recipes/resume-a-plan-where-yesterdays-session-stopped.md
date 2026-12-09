---
title: Resume a plan where yesterday's session stopped
description: 'Superpowers with Claude Code: the agent keeps its plan as a task in the notebook and logs where it stops, so the next session opens on the first unchecked step and the last log entry.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview), [Superpowers](https://github.com/obra/superpowers), `anb setup --level session`.

[Superpowers](https://github.com/obra/superpowers) turns a brainstorm into a design and the design into a plan of checkbox steps. With agent-notebook, Claude Code keeps that plan as a task in the repository and logs where it stops, so the next session opens on the next unchecked step and the last log entry, and nobody has to retell where the work stood. That holds for your own session tomorrow and for a teammate's on a clone of the branch. You set it up once: a paragraph in `CLAUDE.md` that tells the agent where designs and plans go, and the notebook at the session level.

## Set up

Install Superpowers by following its own instructions. Set up the notebook at the session level:

<!-- fixture: webhook-delivery -->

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

At this level setup writes one hook entry, for the start of a session, and turns off the text that comes the first time in a session the agent works with a file. The hook then brings no decisions about a file, and the agent gets them by running `anb context <path>` itself. Leave out `--level session` to have the hook bring them as well.

The paragraph in `CLAUDE.md` tells the agent where each piece of Superpowers' work goes:

```markdown
## Designs and plans

Designs and plans live in the notebook in `.agent-notebook/`, written with `anb`, and not under `docs/superpowers/`. A design from brainstorming is a note of its task (`anb add note "<topic> design" --task <task> --body-file <file>`). An implementation plan is a task whose body is the plan with its checkbox steps (`anb add task "<feature>" --body-file <file>`), made current with `anb start`. When a step is done, check its box in the task's file, and log each stop with `anb log`. What the design decides becomes a decision bound to the code once the code exists (`anb add decision "<decision>" --path <file>`). Finishing the branch ends with `anb close --outcome`.
```

## Text a new session starts with

Below is the state a first session leaves behind, built by hand on the webhook service: Alice Baker's task with four checkbox steps, the first one ticked, started and logged. `anb context` prints the same text the session-start hook gives the next session:

<!-- run: git add --all && git commit -qm "Set up agent-notebook" && printf '%s\n' '- [x] 1. Add a failing test: a 429 with Retry-After: 120 is retried 120 seconds later' '- [ ] 2. Give next() a fourth argument, the Retry-After value, and use it on 429 and 503' '- [ ] 3. Cap the wait at one day' '- [ ] 4. Pass the header from send() in src/deliver.ts' | anb add task "Honour Retry-After on 429 and 503" --body-file - && anb start task.honour-retry-after-on-429-and-503 && anb log "Stopped after step 1: the new test fails as it should. Resume at step 2." -->

<!-- output -->
```text
$ cat .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
---
title: Honour Retry-After on 429 and 503
author: Alice Baker
assignee: Alice Baker
created: 2026-12-01
---
- [x] 1. Add a failing test: a 429 with Retry-After: 120 is retried 120 seconds later
- [ ] 2. Give next() a fourth argument, the Retry-After value, and use it on 429 and 503
- [ ] 3. Cap the wait at one day
- [ ] 4. Pass the header from send() in src/deliver.ts
- 2026-12-01 Alice Baker: Stopped after step 1: the new test fails as it should. Resume at step 2.
$ anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Next step (2 of 4): 2. Give next() a fourth argument, the Retry-After value, and use it on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Stopped after step 1: the new test fails as it should. Resume at step 2.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

The next step is the first unchecked box, counted among all the boxes, and the log entry is the last line of the file. [Tasks](../documentation/tasks.md#steps-and-log) describes how steps and log entries are read.

## What your team shares

The plan, its ticked boxes and its log are one file in `.agent-notebook/tasks/`, committed with the code. On any branch but the default one, `anb start` also writes the branch into that file, so a teammate who clones the branch opens on the same next step. The design note is committed beside the task, and the decisions the agent writes once the code exists stay with the code they describe: when someone changes that code, the check fails until they answer for the decision.

## When we ran it

We gave Claude Code one message on a copy of the service: brainstorm the Retry-After change with Superpowers, write the plan, do its first step and stop. The session wrote the design as a note and the plan as a task with checkbox steps, ticked the first, and logged where it stopped. The next session was a new Claude Code process, told only to carry on with the plan. Its session-start text already named step 2 and the last log entry, so it read the task and the design note and worked through the rest of the plan. It ticked every box, closed the task with an outcome, and bound the retry decision to the new lines of `next()`, the answer that [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md) leaves to a person. The tests passed and the check was clean. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the run.

[What a session receives](../documentation/what-a-session-receives.md) explains when the session-start text is printed again, after `/clear` or a compaction, and `session-start.log-entries` in [Settings](../documentation/settings.md) sets how many log entries it shows. [Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) shows the same task kept by hand.
