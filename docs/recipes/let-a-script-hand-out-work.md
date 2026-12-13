---
title: Let a script hand out work
description: 'If a shell loop already hands out your backlog, a small change makes each turn start a task in the notebook, so the agent starts on it and gets what earlier turns decided about the files it opens.'
---

Uses: [OpenCode](https://opencode.ai/) with a process of your own, set up with `anb setup --agent agents-md --extends anb.toml`.

If you already have a script that hands your backlog to an agent one item at a time, each turn can start out knowing what the turns before it decided. A small addition to the loop tells the agent which task it's on, and OpenCode gets the decisions that earlier turns recorded about the files it opens. If you don't hand out work with a script, go to [Start with your own process](index.md#start-with-your-own-process) instead.

<!-- fixture: webhook-delivery -->

## Set it up

Your backlog items become tasks in the notebook, and a field you define puts them in order. Ours is a priority, declared in `anb.toml` at the root of the repository:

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
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
             extends = ["anb.toml"]
             1 field declared by it: priority
   Unchanged .agent-notebook/.gitignore
       Wrote AGENTS.md
             the agent-notebook block
```

agent-notebook has no hook for OpenCode. Setup writes a block into `AGENTS.md` instead, which asks the agent to run `anb context` when it starts and `anb context <path>` before it changes a file.

## Tell your agent what to record

Put your method under that block. Ours ends with a sentence that asks each turn to record what it chose:

<!-- run: printf '\n## Our method\n\nTasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done. What you decide is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why>" --path <file>#L<first>-L<last>`).\n' >> AGENTS.md -->

```markdown
## Our method

Tasks carry a priority, p0 first. A script starts the task you work on. Do that task, log what you did, and close it with its outcome when it is done. What you decide is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why>" --path <file>#L<first>-L<last>`).
```

## Start a task in each turn

Write each backlog item as a task with its priority, for example `anb add task "Honour Retry-After on 429 and 503" --field priority=p1`, and commit. One turn of the loop then looks like this:

<!-- run: anb add task "Honour Retry-After on 429 and 503" --field priority=p1 --body "Wait the time the Retry-After header names before the next attempt, never more than one day." && anb add task "Add a delivery dashboard" --field priority=p3 && perl -pi -e 's/^(created: .*)$/$1\npriority: p2/' .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md && git add --all && git commit -qm "Set up agent-notebook with our method" -->

```sh
task=$(anb list tasks --json | jq -rs 'map(select(.fields.priority)) | sort_by(.fields.priority) | .[0].name')
anb start "$task"
opencode run "Do the current task."
```

The first line picks the open task with the highest priority. `anb start` makes it the current task in this working tree, and "Do the current task." is the whole prompt. If you already have a loop with its own way of picking work, `anb start` and that prompt are all you add.

## What a second turn gets

Say the first turn took the `Retry-After` task. Its agent changed `src/retry.ts` and closed the task, as it did in our run, and because of the method's last sentence it also recorded what it chose as a decision. The second turn starts the replay task. The commands that the block asks its agent to run print this:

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
Read them before you change or explain what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more.md
```

An agent that runs the second command, as the block asks, has both decisions before it changes the file. The second of them was written one turn earlier.

## Make it yours

The field and its order are up to you. Call it `severity`, give it your own values and change the `jq` filter to sort them, or keep whatever your loop does to pick work. If your backlog lives in a file of your own and you want to keep it there, leave your loop as it is and add only `anb setup --agent agents-md` and the method's last sentence. That sentence asks each turn to record its decisions, and the block asks the next turn's agent to read them. The loop works the same for any agent that reads `AGENTS.md`; put its command in place of `opencode run`. Run one loop at a time, though: `anb start` locks nothing, so a second loop in another working tree could start the same task.

## What your teammates get

A task's priority is a line in its file, so anyone can change it in a pull request. A teammate on Claude Code or Codex gets the current task and the decisions through that agent's hooks, once one of you has run `anb setup --agent claude-code` or `anb setup --agent codex`. On Codex they also review the project's hooks once.

## When we ran it

We ran one turn with OpenCode. The loop picked the `p1` task, and the agent ran `anb context src/retry.ts` before its first change, as the block asks, then logged its work and closed the task. Leave `close.records` at `"keep"` for a loop like this. With `"archive"`, closing a task also archives the notes and decisions that name it, and the next turn would not get them.

[JSON output](../documentation/json-output.md) lists the fields `anb list --json` prints, and [Recipes](index.md) lists the others.
