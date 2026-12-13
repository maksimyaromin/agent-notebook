---
title: Start in one agent, finish in another
description: 'Stop in Claude Code, and a teammate''s Codex session on a clone of your branch starts with your task and your last log entry, and gets the decisions with the files.'
---

Uses: Claude Code and Codex with any process, set up with `anb setup --agent claude-code --agent codex`.

If you work in Claude Code and a teammate works in Codex, or you use both yourself, you can stop halfway through a change and finish it in the other agent. Push your branch, and a Codex session on a clone of it starts with your task and the last thing your session logged. The decisions arrive with the files they're about. If you don't use Codex alongside Claude Code, go to [Start with your own process](index.md#start-with-your-own-process) instead.

<!-- fixture: webhook-delivery -->

## Set it up

Setup takes `--agent` once for each agent:

<!-- output -->
```text
$ anb setup --agent claude-code --agent codex
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
```

Each agent gets its own hooks, a skill that teaches it the `anb` commands, and a short block in the instruction file it reads, `CLAUDE.md` or `AGENTS.md`. If you already keep one of those files, the block goes after your text. Commit what setup wrote.

<!-- run: git add --all && git commit -qm "Set up agent-notebook for Claude Code and Codex" -->

## Work in Claude Code, and stop

The handoff goes through a task: a record of the change in progress, with a log of where each session stopped. This is the message we sent to Claude Code:

```text request
Honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day. Do the code change in src/ only and leave the test for the next session. Work on a branch named retry-after, track the work, and push it to origin when you stop.
```

Claude Code created the branch, added a task and started it there, made the change, and before it pushed, wrote where it stopped into the task's log with `anb log`. The entry is logged under your name.

<!-- run: git switch -qc retry-after && anb add task "Honour Retry-After on 429 and 503" && anb start task.honour-retry-after-on-429-and-503 && git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb log "Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past." && git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

## Open your branch in Codex

Your teammate clones the branch. When their Codex session starts, the hook gives it the text that `anb context` prints in the clone:

<!-- run: git clone -q --branch retry-after . ../teammate -->

<!-- output -->
```text
$ cd ../teammate && anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

Codex gets this task because the task names its branch and the clone is on that branch. The retry decision isn't in this text. It's bound to lines of `src/retry.ts`, so Codex gets it the first time in the session it works with that file, through a patch or a shell command that names it. Codex runs a project's hooks only after a person has reviewed them once. That review, plus installing `anb`, is all your teammate has to do on their own machine.

## Make it yours

Any two agents that setup knows can hand over this way, in either direction. For a teammate on Pi, run `anb setup --agent pi`. They trust the project in Pi once, and their session starts with your task too. [Setup](../documentation/setup.md#add-a-second-agent) covers adding an agent to a repository that already has one.

## When we ran it

Claude Code kept the change as a task because the message said "track the work". In a clone of the branch we told Codex to continue the work. It started from the task and the last log entry, wrote the missing test, logged it, and left `anb check` clean.

[What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) says, for each agent, what counts as working with a file, and [Recipes](index.md) lists the others.
