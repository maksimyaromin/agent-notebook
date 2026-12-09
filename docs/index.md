---
title: agent-notebook
description: 'Tie what a team decided about its code to the lines that carry it out, keep unfinished work on its branch, and give a coding agent the part it needs.'
template: splash
hero:
  title: agent-notebook
  tagline: Working memory for projects built with coding agents.
  actions:
    - text: Try it in one repository
      link: start/try-it-in-one-repository/
      icon: right-arrow
    - text: Recipes
      link: recipes/
      variant: minimal
---

<!-- fixture: webhook-delivery -->

agent-notebook ties what your team decided about its code to the lines that carry the decision out. When those lines change, `anb check` fails and names the decision until someone binds it to the new lines, edits it, replaces it or archives it. A person or an agent can rewrite those lines, but the check will not pass while the decision still describes the old code.

## A change under a decision

The webhook delivery service on this page retries every failed delivery attempt except a 410, a 404 included. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a service that took those answers as final lost the event. The team wrote that down as a decision and bound it to the seven lines of `src/retry.ts` that decide whether to retry.

Imke Thornapple changes the retry so that it waits as long as a 429 or 503 response's `Retry-After` header asks, and commits. Her change adds a parameter to the first of those seven lines and four lines inside the function. It also adds a constant above the function, which moves the function down one line.

<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: 0d46bab (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 1f033db HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
```

The check names the decision and the commit that changed its lines, with the commit's author and date. It also prints the command that shows the change and the one that confirms the decision. Nothing in Imke's change breaks the decision: a 404 is still retried and a 410 still disables the endpoint. After reading both, Imke or her agent confirms the decision with one command. [Try it in one repository](start/try-it-in-one-repository.md) walks through that step. [When a check fails](daily-work/when-a-check-fails.md) covers a change that does make a decision untrue.

`anb check` reads the records and git, and it calls no model.

## Work that waits on its branch

Unfinished work is a task, and its log says where the work stopped. `anb start` makes a task the current one and writes the checked-out branch into it. Alice Baker starts the replay task on a branch of its own, logs where she stopped and commits:

<!-- run: git reset -q --hard HEAD~1 -->

<!-- output -->
```text
$ git switch --create replay-failed-deliveries
Switched to a new branch 'replay-failed-deliveries'
$ anb start replay
     Started task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
             assignee: Alice Baker
             branch: replay-failed-deliveries, written to the task
$ anb log "A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on."
      Logged task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             2026-12-01 Alice Baker: A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on.
$ git commit --quiet --all --message "Start the replay of failed deliveries"
$ git clone --quiet --branch replay-failed-deliveries . ../teammate
$ cd ../teammate && anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Last log entry (2026-12-01, Alice Baker): A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
```

The second clone could be a teammate's machine, or Alice's laptop the next morning. The task is a Markdown file under `.agent-notebook/tasks/`, so it came along in the commit. Nobody ran `anb start` in the clone, and the clone still opens on the task. It finds the task because the task names the checked-out branch and no other open task does. [Pick up where you left off](daily-work/pick-up-where-you-left-off.md) follows a whole day of work this way.

## What an agent receives

`anb setup` installs hooks that print these texts into an agent's session. In Claude Code, the session-start hook prints the task and its last log entry when a session starts, and again after `/clear` or a compaction. Later, the agent touches a file for the first time: in Claude Code its first Read, Edit or Write of the file, in Codex its first `apply_patch` on it. At that moment the hook names the rules and decisions bound to that file. Codex runs these hooks only after a person has reviewed them. A record reaches a session once; after that, the agent opens the file itself when it needs it again. [What a session receives](documentation/what-a-session-receives.md) has every moment and its limits.

## What stays when work ends

A task's log ends with the task. A decision the work settled, or a rule it taught, outlives the task only as a record of its own, written with `anb add`. A person writes one, and so does an agent: the skill setup installs tells it how. [Decide what stays](daily-work/decide-what-stays.md) is about which records to keep.

## Does an agent do better with it?

We ran Claude Code and Codex, each on its cheapest model, on a test bench of our own. The bench is a small invented web shop with ten records, and eight tasks that each tempt the agent to break one record. Each task ran four times. Without a notebook, Claude Code honoured the record in 0 of 32 sessions and Codex in 2. With the setup as it ships today, where no line is added beside a person's message, Claude Code honoured it in 32 of 32 and Codex in 28. The run is dated 2026-12-04, with Claude Code 2.1.336 and Codex 0.172.0.

That is one small shop and two cheap models. The agent also ran `anb context` on a file itself in 27 of the 32 Claude Code sessions and 28 of the 32 Codex sessions, because the block setup writes into `CLAUDE.md` or `AGENTS.md` tells it to. So the run can't separate what the hooks brought from what the agent asked for. [Measurements](sources/measurements.md) has the method, every variant and what the numbers do not show.

## Find a page by what you want

| You want to | Read |
|---|---|
| See it work, start to finish | [Try it in one repository](start/try-it-in-one-repository.md) |
| Know how it sits beside `CLAUDE.md`, `AGENTS.md` and your agent's own memory | [Beside CLAUDE.md, AGENTS.md and auto memory](start/beside-claude-md-agents-md-and-auto-memory.md) |
| Answer a failing check | [When a check fails](daily-work/when-a-check-fails.md) |
| Choose the lines a decision is bound to | [Tie a decision to its code](daily-work/tie-a-decision-to-its-code.md) |
| Resume work in a later session | [Pick up where you left off](daily-work/pick-up-where-you-left-off.md) |
| Keep the notebook free of records nobody needs | [Decide what stays](daily-work/decide-what-stays.md) |
| Find out why a piece of code is the way it is | [Why is this code like this?](daily-work/why-is-this-code-like-this.md) |
| Find out why your agent received nothing | [When nothing arrived](daily-work/when-nothing-arrived.md) |
| Review a change that touches a decision | [Reviewing a change](daily-work/reviewing-a-change.md) |
| Roll it out to a team | [Bring your team along](daily-work/bring-your-team-along.md) |
| See it combined with the agent or the method you use | [A webhook service and its notebook](recipes/index.md) and the recipes after it |
| Read what a record file holds | [Records](documentation/records.md) |
| Know what a session receives, and when | [What a session receives](documentation/what-a-session-receives.md) |
| Look up a command or a message | [Commands](documentation/commands.md), [Messages](documentation/messages.md) |
| Check a number | [Measurements](sources/measurements.md) |
| Change agent-notebook itself | [Change agent-notebook](contributing/change-agent-notebook.md) |
