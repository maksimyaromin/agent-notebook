---
title: Bring any other agent
description: 'An agent that setup doesn''t know still starts every session with the team''s current task and rules, with one entry in its own settings. Shown with Qwen Code.'
---

Uses: [Qwen Code](https://github.com/QwenLM/qwen-code) with any process, set up with `anb setup --agent none` and one hook entry.

If your agent isn't one that setup knows, but it can run a shell command when a session starts, one entry in its own settings starts every session with the team's current task and rules, the ones your teammates' Claude Code sessions recorded included. If you use Claude Code, Codex or Pi, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Add one hook entry

Run `anb setup --agent none` in your repository. It writes the notebook, `.agent-notebook/`, and nothing outside it. Then put this in `.qwen/settings.json`, so that Qwen Code runs `anb context` when a session starts and gives the model what it prints:

```json
{
  "hooks": {
    "SessionStart": [
      { "hooks": [{ "type": "command", "command": "anb context" }] }
    ]
  }
}
```

Qwen Code runs a project's hooks only once its folder trust is on (`security.folderTrust.enabled`) and you've trusted the folder.

## Start a session on your team's work

<!-- run: mkdir -p .qwen && printf '%s\n' '{' '  "hooks": {' '    "SessionStart": [' '      { "hooks": [{ "type": "command", "command": "anb context" }] }' '    ]' '  }' '}' > .qwen/settings.json && ANB_AUTHOR="Imke Thornapple" anb add rule "Add no dependency for anything Node.js already ships" --agent claude-code --body "Use Node.js built-ins (node:crypto, fetch, node:test and so on) instead of adding a package for something the runtime already provides. Fewer dependencies means less supply-chain risk and less to upgrade." && anb add task "Honour Retry-After on 429 and 503" --body "Wait the time the Retry-After header names before the next attempt, never more than one day." && anb start task.honour-retry-after-on-429-and-503 && git add --all && git commit -qm "Run anb context when a Qwen Code session starts" -->

Say a teammate's Claude Code session recorded a rule for the whole team, and you started the Retry-After task with `anb start`. Every new Qwen Code session then gets this text, which is also what `anb context` prints at a terminal:

<!-- output -->
```text
$ anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Add no dependency for anything Node.js already ships
```

## Get decisions with their files

A decision comes with the lines of code it is about, and the entry doesn't bring it. The agent gets a file's decisions when it runs `anb context <file>`:

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

So ask for that in the instructions your agent reads. For an agent that reads [`AGENTS.md`](https://agents.md/), `anb setup --agent agents-md` writes a block there that asks it to run `anb context <path>` before it changes a file, and the block works beside the entry. A change that still slips past fails `anb check`, and [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md) sets up a hook that runs that check before every push.

## Make it yours

Any agent whose session-start hook runs a shell command and passes what it prints to the model takes the same entry, in the place its own settings keep hooks. If the agent reads the reply as JSON in the shape Claude Code uses, make the command `anb hook --agent claude-code`: it reads the session-start event on standard input and puts the same text in `hookSpecificOutput.additionalContext`. [Setup](../documentation/setup.md#an-agent-setup-has-no-adapter-for) covers an agent with no such hook.

## What your teammates get

A teammate's Qwen Code runs the same entry once they've installed `anb`, turned folder trust on and trusted the folder.

## When we ran it

We gave Qwen Code a copy of the service with this entry and a started task, and said only "Do the current task." With the folder trusted, the entry ran before the agent did anything, and the agent's first step was to open the task's file. Nothing asked it for the decisions, and it changed the lines under the retry decision without looking it up, so `anb check` reported the decision afterwards. The run is on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[What a session receives](../documentation/what-a-session-receives.md) describes which records come when a session starts and which come with a file, and [Recipes](index.md) lists the others.
