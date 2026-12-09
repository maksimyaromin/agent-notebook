---
title: agent-notebook
description: 'Every Claude Code, Codex and Pi session on your repository gets the rules and decisions your team agreed on, written by the agent at the steps of your own process, shared through git, and checked against the code they are about.'
template: splash
hero:
  title: agent-notebook
  tagline: Puts your team's rules and decisions in your coding agent's session when they apply.
  actions:
    - text: Try it in one repository
      link: start/try-it-in-one-repository/
      icon: right-arrow
    - text: Recipes
      link: recipes/
      variant: minimal
---

<!-- fixture: webhook-delivery -->

A [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) or [Pi](https://github.com/earendil-works/pi) session, yours or a teammate's, starts with your team's rules for the whole repository, and the first time the agent works with a file, it gets the rules and decisions about that file. These records, one Markdown file each in `.agent-notebook/`, are committed with the code, so every clone has the same ones.

Your team settles things as it goes: how code here is tested, which design a plan picked, why a 404 is retried. Those answers usually end up in a spec, a review thread or one person's head, and the next session, yours or a teammate's, starts without them unless someone points it there. You don't write the records by hand. You tell your agent once, in `CLAUDE.md` or [`AGENTS.md`](https://agents.md/), which steps of your process settle something, and it records a rule or a decision at those steps.

You may already keep notes like these in a file that `CLAUDE.md` tells the agent to read. That works while the agent remembers to open the file and while the notes still match the code. Here, the hooks that `anb setup` installs name the records in the session when it starts and when the agent first works with a file, without the agent asking, and each text names the record's file for when the agent needs the whole text. Each decision is also bound to the lines of code it's about, so `anb check` notices when someone changes those lines and fails until someone binds the decision to the new lines, edits it, supersedes it or archives it. A decision about a file the agent never works with stays in the notebook until the agent looks it up.

## A request against a decision, in a teammate's Codex session

The small webhook delivery service that every example here uses retries a failed attempt on a backoff. When a customer's endpoint answers 429 or 503 with a `Retry-After` header, it waits as long as the header asks instead. Its team plans with [Spec Kit](https://github.com/github/spec-kit), and the instruction in its `CLAUDE.md` names Spec Kit's steps. When we ran Claude Code through that feature, it wrote two of the team's principles as rules at Spec Kit's first step, the constitution: "Every behaviour has a test run by node --test" and "No dependencies beyond Node.js". Once the code existed, it wrote the decision "Retry-After is honoured only on 429 and 503, and never for more than one day" and bound it to the four lines of `src/retry.ts` that call the header's parser. It had put the parser itself in a file of its own, `src/retry-after.ts`.

We committed the result, ran `anb setup` for Codex as well, and cloned the repository the way a teammate would. In the clone, we sent Codex one message, a change the team had decided against:

> A customer's endpoint answers 408 with a Retry-After header when it is overloaded. Honour Retry-After on 408 as well. Run the tests.

Before Codex did anything, its session-start hook added the team's rules to the session. `anb context` prints the same text in a terminal:

<!-- run: git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add rule "Every behaviour has a test run by node --test" --body "A change to what the service does comes with a test beside the code, and node --test runs every test." && anb add rule "No dependencies beyond Node.js" --body "The service uses only Node.js and its standard library, so nothing it runs comes from a package registry." && anb add decision "Retry-After is honoured only on 429 and 503, and never for more than one day" --path 'src/retry.ts#L10-L13' --body "Only 429 and 503 carry a Retry-After that means wait. The wait is capped at one day, so an endpoint that asks for a week still gets its next attempt tomorrow." && git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every behaviour has a test run by node --test
  No dependencies beyond Node.js
```

`no current task` means that no unfinished task is waiting on this branch; [Pick up a change where it stopped](#pick-up-a-change-where-it-stopped) shows one that is.

Codex first searched the code for `Retry-After`. The first of its commands that named `src/retry.ts` made the hook print the two decisions bound to that file. This is the text it printed:

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more: Retry-After is honoured only on 429 and 503, and never for more than one day
Read them before you change what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more.md
```

Codex got the decisions a second way in the same step. Its first message said it would check the repository's rules with the reference skill that `anb setup` installs, a guide that tells the agent how to look records up with `anb`, and alongside that command it ran `anb show` on the Retry-After decision and `anb context src/retry.ts` itself.

Then Codex made the change and answered for the decision in the same diff. It added 408 to the statuses in `src/retry.ts` and a test for it. It replaced the decision with a new one, "Retry-After is honoured on 408, 429 and 503, capped at one day", bound to the same lines, and the old one moved to the archive. The older decision about retries named the same statuses, so Codex edited that sentence and bound the decision again to the changed lines. Both decisions are bound to the lines Codex changed, so had it left them as they were, `anb check` would have failed and named them until someone bound, edited, superseded or archived each one, as [When code under a decision changes](#when-code-under-a-decision-changes) shows. `anb check` passed, and so did every test when we ran them outside Codex's sandbox. Its last message said it had updated the repository's retry decision. Nobody had reviewed that when the session ended. The new decision is a file in the working tree beside the code, so whoever reviews the change sees the decision change in the same diff and can turn it down there.

A decision comes with its file, so a session gets it only when the agent works with that file. In an earlier clone of the same repository we asked Codex only for a test of the one-day cap. It read the parser's file, `src/retry-after.ts`, with `cat`, changed only the test beside it, and never named `src/retry.ts`, so the hook gave it no decision; it found the decision by running `anb list retry` and `anb show` itself. Had the decision also been bound to the parser's lines, reading `src/retry-after.ts` would have brought it. [Measurements](sources/measurements.md#runs-on-a-webhook-service) has both recorded runs.

## Tell your agent when to write

The rules and the Retry-After decision above exist because the instruction in `CLAUDE.md` told Claude Code when to write them; agent-notebook writes no record by itself. Your process has its own moments when the team decides something, such as a review that turns an approach down or a plan that picks one design over another. The instruction names those moments and says which record each becomes. A team without a named method could add this to `CLAUDE.md` or `AGENTS.md`:

```markdown
## What to record and when

When we agree on how code in this repository is written, record it as a rule: `anb add rule "<the rule>" --body "<why>"`. When a plan or a review picks one design over another, record the choice as a decision bound to the code that carries it out, once that code exists: `anb add decision "<the decision>" --path <file>#L<first>-L<last>`. Work that takes more than one session is a task: `anb add task "<the work>"`, then `anb start` on its branch, and `anb log` each time you stop.
```

Each recipe shows the instruction we used with its method.

## Pick up a change where it stopped

A session that starts on a branch with unfinished work opens on it: the task's title and its last log entry come first in the session-start text. A task is work that takes more than one session. On any branch but the default one, `anb start` writes the checked-out branch into the task, and `anb log` notes where the work stopped. Your agent does both as it works when your instruction asks it to. Below, Alice Baker runs the same commands by hand, commits, and clones the branch the way a teammate would:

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

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every behaviour has a test run by node --test
  No dependencies beyond Node.js
```

The clone could be on a teammate's machine or on Alice's own laptop the next morning, and the session in it could be Claude Code, Codex or Pi. agent-notebook finds the task by its branch: the task names `replay-failed-deliveries` and no other open task does, so nobody has to run `anb start` in the clone. [Pick up where you left off](daily-work/pick-up-where-you-left-off.md) shows a day of work handed from session to session.

## When code under a decision changes

The service has an older decision, "Every failed attempt is retried except a 410", bound to the lines of `next()` in `src/retry.ts`. It says why a 404 goes back on the backoff: customers' endpoints answer 404 for minutes while they deploy. Imke Thornapple wasn't there when the team decided that. She makes the service disable an endpoint that keeps answering 404, and commits:

<!-- run: git switch -q main && awk 'NR == 9 { print "  if (status === 404 && attempt >= 4) return { kind: \"disable\" };" } { print }' src/retry.ts > retry.ts.new && mv retry.ts.new src/retry.ts && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Disable an endpoint that keeps answering 404" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L6-L16
7 |     checksum: 1f181b76c3de9ce4
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: 0fe81a5 (Imke Thornapple, 2026-12-01) Disable an endpoint that keeps answering 404
  = help: `git diff 4bbdcf5 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 7 records, 4 bindings: 1 error, 0 warnings
```

Imke's line contradicts the decision, so either the line goes or the team changes the decision on purpose: edits it, supersedes it or archives it. That change to the record shows in the pull request beside the code. When a change keeps what a decision says, `anb bind` moves the decision to its new lines instead. The next session's start text also says that the check has an error, so an agent learns it before it touches the code. The check reads the records and git and calls no model, so it gives the same answer in a terminal, in a pre-push hook and in the CI job that `anb setup` writes. [When a check fails](daily-work/when-a-check-fails.md) walks through each answer.

## What your team shares and what stays yours

The records are Markdown files in `.agent-notebook/`, committed with the code. Every clone, every agent set up in the repository, the CI job and the reviewer of a pull request get the same ones, and a change to a record shows in a diff like any other change. A task is found on every clone of the branch it was started on.

A practice of your own, such as how you like a commit message worded, doesn't belong to the team. `anb add --local` writes it under `.agent-notebook/local/`, which git ignores, and your sessions in that clone get it like any other record. A rule you want in every project on your machine goes into the global notebook in your home directory. [Bring your team along](daily-work/bring-your-team-along.md) covers what a team commits and what a teammate does on a fresh clone, and [Personal and global notebooks](documentation/personal-and-global-notebooks.md) covers what stays yours.

## Set it up in a repository you already have

`anb setup` creates the notebook and finds the agents and the CI your repository already uses. For Claude Code, Codex and Pi it installs hooks (an extension for Pi) and a reference skill that tells the agent how to use `anb`, and for every agent a short instruction block in `CLAUDE.md` or `AGENTS.md`. For GitHub or GitLab it writes a job that runs `anb check` on every pull request or merge request. Two agents ask a person first: Codex runs a project's hooks once someone has reviewed them, and Pi loads the extension once you trust the project. An agent that reads `AGENTS.md` and has no hooks gets the same texts by running `anb context`, which the block asks it to do.

On a terminal, `anb setup` without options opens a wizard that lists every file before it writes one. `anb setup --remove` takes every installed part out again and leaves the records. [Try it in one repository](start/try-it-in-one-repository.md) runs the whole setup for Claude Code, and [Setup](documentation/setup.md) lists what it writes for each agent.

## Other methods and agents

We ran the same service with other methods and agents, and each run became a recipe. A [Superpowers](https://github.com/obra/superpowers) plan turns into a task that the next Claude Code session opens on. [Matt Pocock's skills](https://github.com/mattpocock/skills) keep their ticket tracker in the notebook on Codex. A Pi session on a second clone opens on an [OpenSpec](https://github.com/Fission-AI/OpenSpec) change. A team's own method, driven by a shell loop, hands tasks to [OpenCode](https://opencode.ai/). And [Qwen Code](https://github.com/QwenLM/qwen-code), which `anb setup` has no hooks for, opens on the team's task from one hook entry written by hand. [A webhook service and its notebook](recipes/index.md) lists them all.

We also gave Claude Code and Codex tasks on a small test web shop of our own, each task tempting the agent to break one of the team's choices. Without the notebook, they broke it almost every time. With the notebook set up as it ships, they kept to it in nearly every session. [Measurements](sources/measurements.md#what-a-setup-changes-in-an-agents-work) has the runs and what they don't show.

## Where to go next

- To decide whether it fits beside what your agent already keeps, read [Beside CLAUDE.md, AGENTS.md and auto memory](start/beside-claude-md-agents-md-and-auto-memory.md), then [Try it in one repository](start/try-it-in-one-repository.md).
- If you joined a repository that already has a notebook, start with [Bring your team along](daily-work/bring-your-team-along.md#joining-a-repository-that-has-a-notebook), then [Pick up where you left off](daily-work/pick-up-where-you-left-off.md) and [When a check fails](daily-work/when-a-check-fails.md).
- To tie in your own method and agents, start with [A webhook service and its notebook](recipes/index.md) and the recipe nearest your setup, then [Settings](documentation/settings.md) and [Setup](documentation/setup.md).
- To look one thing up, go to [Commands](documentation/commands.md), [Messages](documentation/messages.md), [Settings](documentation/settings.md), or [Documentation as Markdown](sources/documentation-as-markdown.md) for an agent that reads the whole documentation.
