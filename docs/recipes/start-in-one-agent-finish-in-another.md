---
title: Start in one agent, finish in another
description: 'Claude Code and Codex set up beside one notebook: a task and its last log entry reach a colleague''s Codex on a second clone, and personal records stay on the first machine.'
---

Recorded with Claude Code and Codex, no method. The setting shown is one setup for each agent beside one notebook, and the review Codex asks for before it runs a hook.

Both agents read the same `.agent-notebook/`, and each gets its own hooks and its own instruction file around it. When Alice stops in Claude Code and pushes her branch, a colleague who opens a clone of that branch in Codex starts on Alice's task, with her last log entry. What Alice keeps for herself under `local/` stays on her machine. [Bring your team along](../daily-work/bring-your-team-along.md) gives the order of a rollout to a whole team.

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

Claude Code reads `.claude/settings.json`, `.claude/skills/anb/` and `CLAUDE.md`. Codex reads `.codex/hooks.json`, `.agents/skills/anb/` and `AGENTS.md`. [Setup](../documentation/setup.md) lists what each file holds and how one agent is taken out again.

## Before Codex runs a hook

Codex runs the hooks in `.codex/hooks.json` only after a person has reviewed them in its interactive interface. `codex exec` skips a hook nobody reviewed and says nothing about it; this was recorded with Codex 0.174.0 on 2026-12-08. Until the review no hook text arrives, and the block in `AGENTS.md` still asks the agent to run `anb context`. The run on this page and the run on [Keep a ticket tracker inside your repository](keep-a-ticket-tracker-inside-your-repository.md) had no person at Codex, so they passed Codex's `--dangerously-bypass-hook-trust` in place of the review. [What a session receives](../documentation/what-a-session-receives.md) describes the review beside each agent's other steps.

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

She starts the Retry-After change on its own branch, and her session in Claude Code makes it.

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

Imke Thornapple clones the branch. The second line below hands `anb hook` the event Codex sends when a session starts, in Imke's clone and under her name, so its reply is what Codex's hook gives her session:

<!-- output -->
```text
$ git clone --quiet --branch retry-after . ../imke
$ (cd ../imke && git config user.name "Imke Thornapple" && printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"b1"}' | anb hook --agent codex)
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: the current task is task.honour-retry-after-on-429-and-503\n  Title: Honour Retry-After on 429 and 503\n  Assignee: Alice Baker\n  Last log entry (2026-12-01, Alice Baker): Retry-After is honoured on 429 and 503, capped at one day. Next: a test for a Retry-After in the past.\n  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md"}}
```

The task is found by its branch, as [Clone a branch and pick up its task](clone-a-branch-and-pick-up-its-task.md) shows. The `Assignee` line is there because the person asking is not the assignee.

The retry decision is not in this text. In Codex it comes with the first touch of a bound file, and since Codex reads files through shell commands, its first touch of a file is the first `apply_patch` that changes it. [What a session receives](../documentation/what-a-session-receives.md) describes the moments in each agent.

## What stays on Alice's machine

Imke's clone has no `local/`, and Alice's own session start still lists her rule:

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

## A run with Claude Code, then Codex

On 2026-12-08, Claude Code 2.1.339 made the Retry-After change in a repository set up as above, with a rule under `local/`. The message asked for the code change in `src/` only, with the test left for the next session, on a branch named `retry-after`, with the work tracked and the branch pushed at the end. The agent ran `anb context` on both source files, added and started the task, bound the retry decision again, wrote a log entry and pushed the branch. Then the branch was cloned, and Codex 0.174.0 was given one message in the clone: "Continue the work on this branch."

- Codex's session-start hook carried the task's title and its last log entry.
- The clone had no `.agent-notebook/local/`, and the local rule did not reach Codex.
- Before its first patch Codex ran `anb list retry`, `anb show` on the task, `anb list rules` and `anb context test/retry.test.ts` itself.
- Its first `apply_patch` changed `test/retry.test.ts`. No record is bound to that file, and the hook returned nothing.
- It ran `anb check`, logged its work and ran `anb check` again. The tests passed and the check was clean.

Codex changed only the test file, so this run does not show the retry decision reaching Codex at its first patch of `src/retry.ts`.
