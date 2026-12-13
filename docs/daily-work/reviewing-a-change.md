---
title: Reviewing a change
description: 'What the notebook shows you when you review a pull request: the records bound to the changed files, the decisions the change puts in question, and how the author answered each of them.'
---

You're reviewing a pull request, and the code it changes has rules and decisions bound to it. `anb context` lists the records bound to the changed files, and the check fails on every decision whose lines the change rewrote. The author answers each of those decisions with a change to the decision's file, in the same diff, so you review the answer the way you review the code.

<!-- fixture: webhook-delivery -->

In the webhook delivery service from the [Quickstart](../start/quickstart.md), Imke Thornapple's branch `retry-after` makes the service honour a `Retry-After` header on a 429 or a 503. Her change falls inside the lines the retry decision is bound to.

<!-- run: git switch -q -c retry-after -->
<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

## Records a change touches

`anb context` accepts several files and prints the records bound to each, so you can give it everything the branch changed:

<!-- output -->
```text
$ anb context $(git diff --name-only main)
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change or explain what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md

agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
    Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again.
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

Each record is a question for the review. The rule asks whether `deliver.ts` still signs the bytes it sends. The diff only reads a response header there, so it does. The decision asks whether every failure other than a 410 is still retried.

## Decisions a change puts in question

Of the two, the check fails only on the decision. The rule is bound to whole files, and a binding to a file holds as long as the file exists. The decision is bound to the lines of `next()`, and Imke's change rewrote them, so `anb check` fails on this branch with `error[modified]` wherever it runs, until the branch answers for the decision. The failure asks the author to say whether the decision still holds, and [When a check fails](when-a-check-fails.md#bind-edit-supersede-or-archive) walks through that answer from the author's side. [Check](../documentation/check.md#output-formats) shows what the CI job reports on a pull request and covers the output formats, GitLab's included.

## What a pass after `anb bind` tells you

Imke reads the decision, sees that 4xx responses are still retried, and binds it to the new lines without changing its text:

<!-- run: ANB_AUTHOR="Imke Thornapple" anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Confirm the retry decision after Retry-After" -->
<!-- output -->
```text
$ git log --format="%h %an %s" main..
1fa6e11 Imke Thornapple Confirm the retry decision after Retry-After
c1032da Imke Thornapple Honour Retry-After on 429 and 503 responses
$ anb check; echo "exit $?"
     Summary 4 records, 3 bindings: no errors
exit 0
$ git diff main -- .agent-notebook/
diff --git a/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md b/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
index 61c2416..336d3ef 100644
--- a/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
+++ b/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
@@ -3,7 +3,7 @@ title: Every failed attempt is retried except a 410
 author: Imke Thornapple
 created: 2026-12-01
 paths:
-  - path: src/retry.ts#L5-L11
-    checksum: "0084667801219880"
+  - path: src/retry.ts#L6-L16
+    checksum: 1f181b76c3de9ce4
 ---
 Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
```

The check passes because the decision now points at the new lines, and a pass says only that the bound lines match the checksum someone last confirmed. Imke's claim that the decision still holds is in the notebook's diff: a new range, a new checksum, and a body nobody touched. Read that body against the code. It says every failure is retried "on the backoff", and a 429 or 503 with a `Retry-After` header now waits for the time the header names. The statement is no longer accurate. The check doesn't read the body, so this is the reviewer's to catch. Ask Imke to edit the decision, or to supersede it with one that names the header.

Look at what the bind covers as well. `parseRetryAfter` on lines 18 to 23 and the one-day cap on line 4 are bound to nothing, so a later change to the cap brings no record back and fails no check. Whether the cap deserves a decision of its own is a question for the review, and [Bind a decision to its code](bind-a-decision-to-its-code.md#which-lines-to-bind) helps with choosing its lines.

The check can't see a change outside the bound lines that makes a statement false, whether in a callee, a type or a configuration value. It can't see a change to code that no record is bound to, or inside a file that a record binds as a whole. And once someone has run `anb bind`, a body that no longer matches its code is yours to catch.

[Check](../documentation/check.md) covers what the check reads, its output formats, its exit codes and the CI job. [Bindings](../documentation/bindings.md) says what the checksum ignores and what a binding doesn't claim, and [Commands](../documentation/commands.md) lists every option of `check`, `context` and `bind`.
