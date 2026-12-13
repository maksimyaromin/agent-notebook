---
title: Bring any other agent
description: 'An agent that setup doesn''t know still starts every session with the current task and the rules, with one entry in its own settings. Shown with Qwen Code.'
---

Uses: [Qwen Code](https://github.com/QwenLM/qwen-code) with any process, set up with `anb setup --agent none` and one hook entry.

Setup has adapters for some agents, and yours may not be one of them. If it can run a shell command when a session starts, that's enough: one entry in the agent's own settings makes every session start with the current task and the rules, whichever agent wrote them. If you use Claude Code, Codex or Pi, go to [Start with your own process](index.md#start-with-your-own-process) instead.

<!-- fixture: webhook-delivery -->

## Add one hook entry

Run `anb setup --agent none` in your repository. It writes the notebook, `.agent-notebook/`, and nothing outside it. Then put this in `.qwen/settings.json`, so that Qwen Code runs `anb context` when a session starts and passes what it prints to the model:

```json
{
  "hooks": {
    "SessionStart": [
      { "hooks": [{ "type": "command", "command": "anb context" }] }
    ]
  }
}
```

Qwen Code runs a project's hooks only when folder trust is on (`security.folderTrust.enabled`) and you've trusted the folder.

## Start a session on work in progress

<!-- run: mkdir -p .qwen && printf '%s\n' '{' '  "hooks": {' '    "SessionStart": [' '      { "hooks": [{ "type": "command", "command": "anb context" }] }' '    ]' '  }' '}' > .qwen/settings.json && ANB_AUTHOR="Imke Thornapple" anb add rule "Add no dependency for anything Node.js already ships" --agent claude-code --body "Use Node.js built-ins (node:crypto, fetch, node:test and so on) instead of adding a package for something the runtime already provides. Fewer dependencies means less supply-chain risk and less to upgrade." && anb add task "Honour Retry-After on 429 and 503" --body "Wait the time the Retry-After header names before the next attempt, never more than one day." && anb start task.honour-retry-after-on-429-and-503 && git add --all && git commit -qm "Run anb context when a Qwen Code session starts" -->

Say a teammate's Claude Code session has recorded a rule for the whole team, and you've started the `Retry-After` task with `anb start`. Every new Qwen Code session now gets this text, the same one `anb context` prints in a terminal:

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

The session-start entry doesn't bring decisions. A decision belongs to particular lines of code, and the agent gets a file's decisions by running `anb context <file>`:

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

So ask for that in the instructions your agent reads. If it reads `AGENTS.md`, `anb setup --agent agents-md` writes a block there that asks it to run `anb context <path>` before it changes a file, and the block works alongside the hook entry. If a change slips past anyway, `anb check` fails on it, and [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md#set-it-up) sets up a hook that runs the check before every push.

## Make it yours

The same entry works for any agent whose session-start hook runs a shell command and passes the output to the model. Put it wherever that agent's settings keep hooks. If the agent reads the reply as JSON in the shape Claude Code uses, make the command `anb hook --agent claude-code` instead: it reads the session-start event on standard input and puts the same text in `hookSpecificOutput.additionalContext`. [Setup](../documentation/setup.md#other-agents) covers an agent with no such hook.

## What your teammates get

A teammate's Qwen Code runs the same entry once they've installed `anb`, turned folder trust on and trusted the folder.

## When we ran it

With the folder trusted and a task started, we told Qwen Code "Do the current task." It ran the hook entry before anything else, and the first file it opened was the task's.

[What a session receives](../documentation/what-a-session-receives.md#when-text-arrives) describes which records come when a session starts and which come with a file, and [Recipes](index.md) lists the others.
