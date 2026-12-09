---
title: Let a script hand out work
description: 'If a shell loop already hands out your backlog, two lines make each turn start a task of the notebook, so the agent starts on it and gets what earlier turns decided about the files it opens.'
---

Uses: [OpenCode](https://opencode.ai/) with a process of your own, set up with `anb setup --agent agents-md --extends anb.toml`.

If a script already hands your backlog to an agent one item at a time, each turn can start knowing what the turns before it decided. Two lines in the loop tell the agent which task it is on, and [OpenCode](https://opencode.ai/) gets the decisions earlier turns recorded on the files it opens. If you don't use a script to hand out work, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Set it up

Your backlog items become tasks of the notebook, and a field of your own orders them. Ours is a priority, declared in `anb.toml` at the root of the repository:

```toml
[fields.priority]
on = ["task"]
values = ["p0", "p1", "p2", "p3"]
```

<!-- run: printf '[fields.priority]\non = ["task"]\nvalues = ["p0", "p1", "p2", "p3"]\n' > anb.toml -->

Set up the notebook with that file:

<!-- output -->
```text
$ anb setup --agent agents-md --extends anb.toml
       Wrote .agent-notebook/config.toml
             extends = ["anb.toml"]
             1 field declared by it: priority
   Unchanged .agent-notebook/.gitignore
       Wrote AGENTS.md
             the agent-notebook block
```

agent-notebook has no hook for OpenCode, so setup writes a block into [`AGENTS.md`](https://agents.md/) that asks the agent to run `anb context` when it starts, and `anb context <path>` before it changes a file.

## Tell your agent what to record

Paste your method under that block. The first three sentences are the ones our run had; the last, which we added for this page, asks each turn to record what it chose:

<!-- run: printf '\n## Our method\n\nTasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done. What you decide is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why>" --path <file>#L<first>-L<last>`).\n' >> AGENTS.md -->

```markdown
## Our method

Tasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done. What you decide is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why>" --path <file>#L<first>-L<last>`).
```

## Add two lines to your loop

Write each item of your backlog as a task with its priority, as in `anb add task "Honour Retry-After on 429 and 503" --field priority=p1`, and commit. One turn of the loop is then three lines, and the last two are what you add to a loop you already have:

<!-- run: anb add task "Honour Retry-After on 429 and 503" --field priority=p1 --body "Wait the time the Retry-After header names before the next attempt, never more than one day." && anb add task "Add a delivery dashboard" --field priority=p3 && perl -pi -e 's/^(created: .*)$/$1\npriority: p2/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md && git add --all && git commit -qm "Set up agent-notebook with our method" -->

```sh
task=$(anb list tasks --json | jq -rs 'map(select(.fields.priority)) | sort_by(.fields.priority) | .[0].name')
anb start "$task"
opencode run "Do the current task."
```

The first line picks the open task with the highest priority. `anb start` makes the task current in this working tree, and `Do the current task.` is all the agent is told.

## What the second turn gets

Say the first turn took the Retry-After task. Its agent changed `src/retry.ts` and closed the task, as in our run, and with the method's last sentence it also recorded what it chose as a decision. The second turn starts the replay task, and the two commands the block asks its agent for print this:

<!-- run: anb start task.honour-retry-after-on-429-and-503 && git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add decision "Retry-After is honoured only on 429 and 503, and never for more than one day" --path 'src/retry.ts#L10-L13' --body "Only 429 and 503 carry a Retry-After that means wait. The wait is capped at one day, so an endpoint that asks for a week still gets its next attempt tomorrow." && anb log "Retry-After is honoured on 429 and 503, capped at one day." && anb close --outcome "Done: a 429 or 503 waits the Retry-After time, at most one day." && git add --all && git commit -qm "Honour Retry-After on 429 and 503" && anb start "$(anb list tasks --json | jq -rs 'map(select(.fields.priority)) | sort_by(.fields.priority) | .[0].name')" -->

<!-- output -->
```text
$ anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more: Retry-After is honoured only on 429 and 503, and never for more than one day
Read them before you change what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more.md
```

An agent that runs the second command, as the block asks, gets both decisions before it changes the file, the second written by the turn before.

## Make it yours

The field and its order are yours: call it `severity`, give it your own values, and change the `jq` filter to sort them, or keep your loop's own pick. If your backlog stays in a file of your own, keep your loop and add only `anb setup --agent agents-md` and the method's last sentence: it asks each turn to record its decisions, and the block asks the next turn's agent for them. The loop works the same for any agent that reads `AGENTS.md`, with its own command in place of `opencode run`. It is for one agent at a time: `anb start` locks nothing, so a second loop in another working tree can start the same one.

## What your teammates get

A task's priority is a line in its file that anyone can change in a pull request. A teammate on [Claude Code](https://code.claude.com/docs/en/overview) or [Codex](https://github.com/openai/codex) gets the current task and the decisions through that agent's hooks once one of you runs `anb setup --agent claude-code` or `anb setup --agent codex`; a teammate on Codex also reviews the project's hooks once.

## When we ran it

We ran one turn of this loop with OpenCode, with the first three sentences of the method. The loop picked the `p1` task, and before its first change the agent ran `anb context src/retry.ts`, as the block asks. It confirmed the retry decision for the lines it rewrote, logged its work and closed the task. Our settings also set `[close] records = "archive"`, which moves a task's notes and decisions to the archive when it closes, so the next turn would not get them; this page leaves it out. The run is on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[JSON output](../documentation/json-output.md) gives the fields `anb list --json` prints, and [Recipes](index.md) lists the others.
