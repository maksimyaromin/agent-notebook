---
title: Start in one agent, finish in another
description: 'Claude Code and Codex set up beside one notebook: Alice''s task and her last log entry open Imke''s Codex session on a clone of the branch, the decisions come with the files, and what Alice keeps for herself stays on her machine.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview) and [Codex](https://github.com/openai/codex), no method, `anb setup --agent claude-code --agent codex`.

Alice works in [Claude Code](https://code.claude.com/docs/en/overview) and Imke in [Codex](https://github.com/openai/codex), on the same repository. Both agents read the same notebook, so when Alice stops and pushes her branch, Imke's Codex session on a clone of that branch starts on Alice's task and her last log entry. The decisions about a file come to Codex the first time in the session it works with that file, the same as they come to Claude Code. What Alice keeps for herself under `local/` stays on her machine. [Bring your team along](../daily-work/bring-your-team-along.md) gives the order of a rollout to a whole team.

## Two agents, one setup

Setup takes `--agent` once for each agent:

<!-- fixture: webhook-delivery -->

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

Claude Code reads `.claude/settings.json`, `.claude/skills/anb/` and `CLAUDE.md`. Codex reads `.codex/hooks.json`, `.agents/skills/anb/` and [`AGENTS.md`](https://agents.md/). [Setup](../documentation/setup.md#a-second-agent) lists what each file holds and how one agent is taken out again.

## Before Codex runs a hook

Codex runs the hooks in `.codex/hooks.json` only after the person has reviewed them in Codex's interactive interface, and each person does that on their own machine. Until then no hook text arrives, and `codex exec` skips a hook nobody reviewed without saying so. The block in `AGENTS.md` still asks the agent to run `anb context`, so the agent can fetch the same text itself. [What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) describes this step beside each agent's other steps.

## Work in Claude Code

Alice keeps one rule for herself, under `local/`, and commits the setup:

<!-- output -->
```text
$ anb add rule "Run node --test before every commit" --local --body "The tests take two seconds."
       Added rule.run-node-test-before-every-commit
             .agent-notebook/local/rules/rule.run-node-test-before-every-commit.md
             author: Alice Baker (git user.name)
$ git add --all
$ git commit --quiet --message "Set up agent-notebook for Claude Code and Codex"
```

She starts the Retry-After change on its own branch, and her Claude Code session writes it.

<!-- output -->
```text
$ git switch --quiet --create retry-after
$ anb add task "Honour Retry-After on 429 and 503"
       Added task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             author: Alice Baker (git user.name)
$ anb start task.honour-retry-after-on-429-and-503
     Started task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             assignee: Alice Baker
             branch: retry-after, written to the task
```

<!-- run: git apply "$STEPS/retry-after.patch" -->

The change keeps the retry decision, so Alice binds it to the new lines of `next()`; [When a check fails](../daily-work/when-a-check-fails.md) is about that choice. She logs where she stopped and commits:

<!-- output -->
```text
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/retry.ts#L6-L16
             checksum: 1f181b76c3de9ce4
             replaces path: src/retry.ts#L5-L11
$ anb log "Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past."
      Logged task.honour-retry-after-on-429-and-503
             2026-12-01 Alice Baker: Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past.
$ git add --all
$ git commit --quiet --message "Honour Retry-After on 429 and 503 responses"
```

## Second clone, in Codex

Imke Thornapple clones the branch. The second line below gives `anb hook` the event Codex sends when a session starts, in Imke's clone and under her name, so its reply is the text Codex's hook gives her session:

<!-- output -->
```text
$ git clone --quiet --branch retry-after . ../imke
$ (cd ../imke && git config user.name "Imke Thornapple" && printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"b1"}' | anb hook --agent codex)
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: the current task is task.honour-retry-after-on-429-and-503\n  Title: Honour Retry-After on 429 and 503\n  Assignee: Alice Baker\n  Last log entry (2026-12-01, Alice Baker): Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past.\n  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md"}}
```

The task is found by its branch, as [Clone a branch and pick up its task](clone-a-branch-and-pick-up-its-task.md) shows. The `Assignee` line is there because the person asking isn't the assignee.

The retry decision isn't in this text. Codex gets it the first time in the session it works with `src/retry.ts`: when a shell command names the file, as `cat src/retry.ts` does, or when a patch changes it. A file Codex opens without naming it brings nothing until the agent runs `anb context <path>`. [What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) gives these moments for each agent.

## What your team shares

Everything in `.agent-notebook/` except `local/` is committed: the task with its branch and log, the decisions, the team's rules. Imke's clone has no `local/`, and Alice's own session start still lists her rule:

<!-- output -->
```text
$ ls -A ../imke/.agent-notebook
.gitignore
config.toml
decisions
notes
rules
tasks
$ anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Last log entry (2026-12-01, Alice Baker): Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md

Your rules (1), from .agent-notebook/local/rules/ and ~/.agent-notebook/rules/.
  Run node --test before every commit
```

[Personal and global notebooks](../documentation/personal-and-global-notebooks.md) describes what `local/` holds.

## When we ran it

We ran this on a copy of the service with both agents set up and a rule of Alice's under `local/`. Claude Code got one message: make the Retry-After change in `src/`, leave the test for the next session, work on a branch and push it. It made the branch, added and started a task, bound the retry decision to its new lines, logged where it stopped and pushed. In a clone of that branch Codex was told only to continue the work. Its session started on the task and Alice's last log entry, and Alice's local rule wasn't in the clone. The first time Codex named `src/retry.ts` and `src/deliver.ts` in a shell command, to read them, its hook gave it the retry decision and the signing rule. Codex wrote the missing test and closed the task with an outcome. The tests passed and the check was clean. (Codex's hook review needs a person, so we passed Codex's own flag that skips it.) [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the run.

[What a session receives](../documentation/what-a-session-receives.md) describes the texts each agent gets, and [A webhook service and its notebook](index.md) lists the other recipes.
