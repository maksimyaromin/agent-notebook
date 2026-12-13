---
title: Hold a push until a person confirms
description: 'Run setup once in your clone, and a push that changes the code under a decision stops, names the decision and gives you the command that lets it through.'
---

Uses: git alone with any process, set up with `anb setup --agent none --git-hook`.

You write your decisions down, in a docs folder or anywhere else, and you'd like a person to look at a decision before a change to its code leaves their laptop. This recipe sets that up using only git. `git push` stops when your commits change the lines a decision is about, names the decision, and gives you the command that answers it. No agent is involved, so it works the same for code you write by hand.

<!-- fixture: webhook-delivery -->

<!-- run: git rm -q .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md && git commit -qm "Start without decisions" && git init -q --bare ../hold-a-push-remote.git && git remote add origin ../hold-a-push-remote.git && git push -q origin main -->

## Set it up

With `anb` [installed](../documentation/setup.md#install-anb), run setup in your clone:

<!-- output -->
```text
$ anb setup --agent none --git-hook
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
   Unchanged .agent-notebook/.gitignore
       Wrote .git/hooks/pre-push
$ cat .git/hooks/pre-push
#!/bin/sh
# managed-by: anb
exec anb check
```

The hook runs `anb check` before git sends anything, and `--agent none` keeps setup out of every agent's files. If your clone already has a pre-push hook of its own, setup refuses to replace it and prints the line to add to yours.

## Record a decision you already have

Pick a decision from your docs folder that's about particular code, and record it with the lines that carry it out. Our service retries a 404 on purpose, because customers' endpoints answer 404 while they deploy, and the code that makes that choice is `next()` in `src/retry.ts`:

<!-- output -->
```text
$ anb add decision "Every failed attempt is retried except a 410" --path 'src/retry.ts#L5-L11' --body "Customers' endpoints answer 404 and 401 for minutes while they deploy, so every status but a 2xx and a 410 is retried on the backoff. Only 410 Gone disables the endpoint at once."
       Added decision.every-failed-attempt-is-retried-except-a-410
             .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
             author: Alice Baker (git user.name)
       Bound src/retry.ts#L5-L11
             checksum: 0084667801219880
$ git add --all
$ git commit -qm "Record the retry decision"
```

The decision is now a file under `.agent-notebook/decisions/` that holds its reason and names those lines.

## Push a change under a decision

Now change those lines and push. Our change makes a 429 or 503 wait as long as its `Retry-After` header says, so it rewrites the first line of `next()` and adds lines inside it:

<!-- run: git apply "$STEPS/retry-after.patch" && git commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ git push origin main
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: d407a76 (Alice Baker, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff ec59724 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
error: failed to push some refs to '../hold-a-push-remote.git'
```

Nothing reached the remote. The report is the same one `anb check` prints anywhere ([Check](../documentation/check.md#a-failing-binding) explains how to read it), and its `help` lines give you the `git diff` that shows your change and the command that answers the decision. Lines that only shift or get indented together still pass. Any other edit inside them stops the push, whether it keeps the decision or breaks it, and the diff tells you which.

## Answer, and push again

Your change only affects how long a 429 or 503 waits. Every failure except a 410 is still retried, so the decision holds. Say so with `anb bind`, which points the decision at the lines that carry it now, then commit and push:

<!-- output -->
```text
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/retry.ts#L6-L16
             checksum: 1f181b76c3de9ce4
             replaces path: src/retry.ts#L5-L11
$ git commit -qam "Confirm the retry decision"
$ git push origin main
     Summary 4 records, 3 bindings: no errors
To ../hold-a-push-remote.git
   8f294f7..beac1e3  main -> main
```

Your answer is a small change to the decision's file, in a commit under your name, and a reviewer reads it next to the code. When a change does make a decision untrue, edit the decision or write the one that replaces it, and push that instead. [When a check fails](../daily-work/when-a-check-fails.md#bind-edit-supersede-or-archive) walks through that choice.

## Make it yours

The hook runs on every push from your clone, including the ones your agent makes, so `anb setup --agent claude-code --git-hook` sets up Claude Code and the hook in one go. To hold every pull request the same way, whoever pushes it, use `anb setup --ci github` or `--ci gitlab`, which writes a job that runs the same check, as [Check](../documentation/check.md#in-ci) shows.

## What your teammates get

The decision and your answer reach them with your commits. The hook itself belongs to your clone. Anyone who wants it in theirs installs `anb` and runs `anb setup --git-hook` there.

[Check](../documentation/check.md#before-a-push) describes the hook and what it reads, and [Recipes](index.md) lists the others.
