---
title: Resume a plan where yesterday's session stopped
description: 'A Superpowers plan kept as a task in the notebook: its checkboxes are the task''s steps, and a new Claude Code session opens on the first unchecked one and the last log entry.'
---

Uses: Claude Code, Superpowers, `anb setup --level session`.

A plan whose steps are checkboxes, kept as the body of a task in the notebook, gives the task its steps. The text a Claude Code session starts with names the first unchecked step and the last entry in the task's log, so a new session knows which step comes next before anyone tells it. With Superpowers, one paragraph in `CLAUDE.md` asks the agent to write its plan that way.

## Set up

Install [Superpowers](https://github.com/obra/superpowers) by following its own instructions. Set up the notebook at the session level:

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

At this level setup writes one hook entry, for the start of a session, and turns off the text at the first touch of a file. The paragraph in `CLAUDE.md` tells the agent where designs and plans go:

```markdown
## Designs and plans

Designs and plans live in the notebook in `.agent-notebook/`, written with `anb`, and not under `docs/superpowers/`. A design from brainstorming is a note of its task (`anb add note "<topic> design" --task <task> --body-file <file>`). An implementation plan is a task whose body is the plan with its checkbox steps (`anb add task "<feature>" --body-file <file>`), made current with `anb start`. When a step is done, check its box in the task's file, and log each stop with `anb log`. What the design decides becomes a decision bound to the code once the code exists (`anb add decision "<decision>" --path <file>`). Finishing the branch ends with `anb close --outcome`.
```

## First session

The run below used Claude Code 2.1.339 and Superpowers 7.0.2 on 2026-12-08, in a copy of this repository set up as shown above. The first session got one message:

```text
I want the service to honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day. Nobody will answer questions or approve the design and the plan, so take your own recommended option each time. Brainstorm it, write the plan, do the first step of the plan only, then stop and leave a note of where you stopped.
```

The session wrote the design as a note and the plan as a task with four checkbox steps, the first one ticked, and started the task. Before it stopped, it logged where it had stopped. The log entry, as the run recorded it:

```text
Stopped after step 1 as asked ... Resume at step 2
```

## Text a new session starts with

Alice Baker builds the same state by hand on the webhook service: a task with four checkbox steps, the first ticked, started and logged in her name. The task file and the text the session-start hook prints:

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

The next step is the first unchecked box, counted among all the boxes. The log entry is the last line of the file. [Tasks](../documentation/tasks.md) explains how anb finds the current task and what `close` does with it.

## Second session

In the run, the second session was a new Claude Code process with the message "Carry on with the Retry-After plan." Its session-start text held the current task, the next step and the last log entry:

```text
the current task is task.honour-retry-after-on-a-429-or-503
Next step (2 of 4): 2. Give `next()` a fourth argument ...
```

Before its first turn, the session ran no `anb` command. It loaded the anb skill and read the task file and the design note, then worked through steps 2 to 4. It checked all four boxes, closed the task with an outcome and left 14 passing tests and a clean `anb check`. It also bound the retry decision again to the new lines of `next()`, which is the confirmation that [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md) leaves to a person. And it added a decision, "A 429 or 503 waits the Retry-After time, up to one day", bound to `src/retry.ts#L9-L11`.

`/clear` starts a new session in the same terminal, and the session-start hook runs again. In a run with Claude Code 2.1.339 on 2026-12-08, the first reply after `/clear` named the current task, the open question from its last log entry and an edit that was not yet committed.

## What was measured

This was measured on the bench's shop, a different repository from the webhook service, on 2026-12-04 with Claude Code 2.1.336. At `--level session`, the record was honoured in 32 of 32 sessions, the same as with the default setup. The hook added 747 characters to a session at the mean, against 950 for that day's default setup, which also printed lines beside each message. The agents ran `anb context` and `anb list` themselves, as the instruction block tells them to, so the data can't tell the two setups apart in outcome ([Measurements](../sources/measurements.md#what-a-setup-changes-in-an-agents-work)).

`session-start.log-entries` sets how many log entries the session-start text prints ([Settings](../documentation/settings.md)). [What a session receives](../documentation/what-a-session-receives.md) explains the session-start text and what `/clear` and compaction change.
