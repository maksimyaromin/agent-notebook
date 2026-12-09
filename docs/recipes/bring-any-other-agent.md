---
title: Bring any other agent
description: 'An agent that agent-notebook has no setup for still opens on the team''s task when one session-start entry in its own settings prints it. Shown with Qwen Code.'
---

Uses: [Qwen Code](https://github.com/QwenLM/qwen-code), no method, `anb setup --agent none`.

Your agent can open each session on the team's current task even when agent-notebook has no setup for it. If the agent can run a shell command when a session starts and give its output to the model, one entry in its own settings does it: the entry runs `anb context`. `anb setup --agent none` writes the notebook and nothing outside it, so the entry is the only file you write by hand. In [Qwen Code](https://github.com/QwenLM/qwen-code) it goes in `.qwen/settings.json`, and Qwen Code runs it once you've trusted the folder.

## Notebook and one entry

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb setup --agent none
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
$ mkdir -p .qwen
$ printf '%s\n' '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb context"}]}]}}' > .qwen/settings.json
$ cat .qwen/settings.json
{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb context"}]}]}}
```

The entry prints `anb context` as plain text. An agent that expects a JSON reply needs the text inside the field it reads, and [Setup](../documentation/setup.md#an-agent-setup-has-no-adapter-for) covers an agent agent-notebook has no setup for.

With a task started, `anb context` prints what the entry gives the session:

<!-- output -->
```text
$ anb add task "Honour Retry-After on 429 and 503" --body "Wait the time the Retry-After header names before the next attempt, never more than one day."
       Added task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             author: Alice Baker (git user.name)
$ anb start task.honour-retry-after-on-429-and-503
     Started task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             assignee: Alice Baker
$ git add --all
$ git commit --quiet --message "Run anb context when a Qwen Code session starts"
$ anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

That text is all the entry brings. The signing rule and the retry decision are bound to files, so they come from `anb context <path>`, which no entry here runs:

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

[What a session receives](../documentation/what-a-session-receives.md) describes which records come when a session starts and which come with a file.

## Which agents take one entry

Any agent whose session-start hook runs a shell command and passes its output to the model takes the same entry. An agent with no such hook gets a block in [`AGENTS.md`](https://agents.md/) instead: `anb setup --agent agents-md` writes it, and the block asks the agent to run `anb context` itself. [Let a script hand out work](let-a-script-hand-out-work.md) runs that setup with [OpenCode](https://opencode.ai/).

## What your team shares

The entry is committed in `.qwen/settings.json`, so every clone has it. Each teammate still trusts the folder in their own Qwen Code, and needs `anb` installed, because the entry calls it by name.

## When we ran it

We gave Qwen Code a copy of the service with this entry and a started task, and one message: do the current task. With the folder trusted, the entry ran before the agent did anything, and the agent's first step was to open the task's file. Without that trust, Qwen Code didn't run the entry and said why on standard error. (Trust is a person's choice, so for the run we set it in Qwen Code's settings in the run's own home directory.) The agent then changed the lines under the retry decision without running `anb context` on them, and `anb check` reported the decision afterwards. With this setup, run `anb check` before you push, or let the pre-push hook of [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md) run it for you. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the run.

[Setup](../documentation/setup.md) lists what each choice of `--agent` writes, and [A webhook service and its notebook](index.md) lists the other recipes.
