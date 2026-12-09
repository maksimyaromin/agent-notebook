---
title: Bring an agent anb has no setup for
description: 'One session-start entry written by hand runs anb context in an agent anb has no adapter for. Recorded with Qwen Code, with and without its folder trusted.'
---

Recorded with Qwen Code, no method. The setting shown is one hook entry written by hand.

`anb setup` has no adapter for Qwen Code. `anb setup --agent none` writes the notebook and nothing outside it, and one entry in Qwen Code's project settings, `.qwen/settings.json`, runs `anb context` when a session starts. In the recorded run that entry ran once the folder was trusted, and the agent's first step was to read the file of the current task.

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

The entry passes on the plain text `anb context` prints. A host that reads a JSON reply needs that text inside the field it reads; [Setup](../documentation/setup.md) covers an agent anb has no adapter for.

The run below had a task started before the session, and `anb context` prints what the entry passes on to it:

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

That text is all the entry brings. The signing rule and the retry decision are bound to paths, so they come with `anb context <path>`, which no entry here runs. [What a session receives](../documentation/what-a-session-receives.md) describes which records come at session start and which at the first touch of a file.

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

## Untrusted folder

On 2026-12-08, Qwen Code 0.29.7 was given "Do the current task." in this repository. The hook did not run, and Qwen Code printed:

```text
Project hooks in .qwen/settings.json were not loaded: the folder is not explicitly trusted. Enable security.folderTrust.enabled and trust the folder to run them.
```

The agent began with `glob` and `git status`, read files, and made the change. Qwen Code also rewrote `.qwen/settings.json` in the repository during that session.

## Trusted folder

The run was repeated with folder trust enabled and the folder trusted in Qwen Code's own settings in the home directory, which stood in for the person's choice.

- The hook ran `anb context` after `anb start` and before any action of the agent.
- The agent's first tool call read `.agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md`, the file the session-start text names. In the untrusted run it had begun with `glob` and `git status`.
- Qwen Code's output does not include the hook's text. That the text reached the model is shown only by that first read.
- The agent never ran `anb context src/retry.ts` or any other `anb` command, and it changed `src/retry.ts`, `src/deliver.ts` and `test/retry.test.ts`.
- `anb check` after the session reported `error[modified]` on the retry decision and asked for `anb bind` if the decision still holds. [When a check fails](../daily-work/when-a-check-fails.md) takes it from there.

## Which agents take one entry

An agent whose hooks run a shell command when a session starts, and give its output to the model, takes this one entry. For an agent without such hooks, `anb setup --agent agents-md` writes a block into `AGENTS.md` that asks the agent to run `anb context` itself, and [Let a script hand out work](let-a-script-hand-out-work.md) runs that setup with OpenCode.
