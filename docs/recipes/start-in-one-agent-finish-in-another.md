---
title: Start in one agent, finish in another
description: 'Stop in Claude Code, and a teammate''s Codex session on a clone of your branch starts on your task and your last log entry, and gets the decisions with the files.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview) and [Codex](https://github.com/openai/codex) with any process, set up with `anb setup --agent claude-code --agent codex`.

If you work in [Claude Code](https://code.claude.com/docs/en/overview) and a teammate works in [Codex](https://github.com/openai/codex), you can stop halfway through a change and let them finish it. Push your branch, and their Codex session on a clone of it starts on your task and the last thing your session logged, and gets the team's decisions with the files they are about. If you don't use Codex beside Claude Code, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Set it up

Setup takes `--agent` once for each agent:

<!-- output -->
```text
$ anb setup --agent claude-code --agent codex
   Unchanged .agent-notebook/config.toml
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

Each agent gets its own hooks, the skill that teaches it the `anb` commands, and a short block in the instruction file it reads, `CLAUDE.md` or [`AGENTS.md`](https://agents.md/). An instruction file you already keep gets the block after your text. Commit what setup wrote.

<!-- run: git add --all && git commit -qm "Set up agent-notebook for Claude Code and Codex" -->

## Work in Claude Code, and stop

Codex picks the work up from a task: a record of the change in progress, with a log of where each session stopped. This is the message we sent Claude Code:

```text
Honour a Retry-After header when a customer's endpoint answers 429 or 503: wait the time it names before the next attempt, never more than one day. Do the code change in src/ only and leave the test for the next session. Work on a branch named retry-after, track the work, and push it to origin when you stop.
```

Claude Code made the branch, added a task and started it there, made the change, and wrote where it stopped into the task's log with `anb log`, under your name, before it pushed.

<!-- run: git switch -qc retry-after && anb add task "Honour Retry-After on 429 and 503" && anb start task.honour-retry-after-on-429-and-503 && git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb log "Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past." && git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

## Open your branch in Codex

Your teammate clones the branch. When their Codex session starts, its hook gives it the text `anb context` prints in the clone:

<!-- run: git clone -q --branch retry-after . ../teammate -->

<!-- output -->
```text
$ cd ../teammate && anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

Nobody told Codex which task to take: the task names its branch, and the clone is on it. The retry decision, recorded with the lines of `src/retry.ts` it is about, isn't in this text. Codex gets it the first time in the session it works with that file, through a patch or a shell command that names it. Codex runs a project's hooks only after a person has reviewed them once in Codex, and that review, with `anb` installed, is all your teammate does on their own machine.

## Make it yours

Any two agents that setup knows hand over the same way, in either direction. For a teammate on [Pi](https://github.com/earendil-works/pi), run `anb setup --agent pi`; they trust the project in Pi once, and their session starts with your task too. [Setup](../documentation/setup.md#a-second-agent) covers adding an agent to a repository that already has one.

## When we ran it

The message never named the notebook: "track the work" was enough for Claude Code to keep the change as a task, and it also bound the retry decision to the lines it rewrote. In a clone of the branch, Codex was told only to continue the work: its session started on the task and the last log entry, and it wrote the missing test, logged it and left `anb check` clean. For the run we skipped Codex's review of the hooks with Codex's own flag. The run is on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) gives, for each agent, what counts as working with a file, and [Recipes](index.md) lists the others.
