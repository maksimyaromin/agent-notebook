---
title: Reviewing a change
description: 'What a passing or failing anb check tells a reviewer about a pull request, which records the changed files touch, and what no check can see.'
---

A passing check tells you that every bound range of lines still matches the checksum someone last confirmed, and that every file a record is bound to still exists. It does not tell you that the statement above those lines is still true. A binding checks that the cited text is unchanged, and the person who runs `anb bind` is the one who says the statement still holds. In review, that claim is yours to read, the same way you read the code.

<!-- fixture: webhook-delivery -->

Imke Thornapple's branch `retry-after` makes the service honour a Retry-After header on a 429 or a 503. The change sits inside the lines of the retry decision:

<!-- run: git switch -q -c retry-after -->
<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

## What a failing check prints in CI

The job that `anb setup --ci github` writes runs `anb check --output-format github` on every pull request. On this branch it fails:

<!-- output -->
```text
$ anb check --output-format github; echo "exit $?"
::group::anb check: 1 annotation
::error file=.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md,line=7,col=15,endColumn=33,title=anb modified::the bound lines have changed%0Asrc/retry.ts changed in 1 commit since the decision was written: 0d46bab (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses%0A`git diff 1f033db HEAD -- src/retry.ts` shows the change%0Aif the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
::endgroup::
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
exit 1
```

The job prints one `::error` line for each error, in the format of GitHub's workflow commands, and then the full report. The job that setup writes fetches the whole history, so the note names the commit that changed the lines, with its author and date. [Check](../documentation/check.md) covers the other formats, GitLab's included, and a job that fetches less.

A failing check is not a defect in the change. It says that the code under a decision moved, and that a person has to say whether the decision still holds. That choice belongs to the author, and [When a check fails](when-a-check-fails.md) walks through it.

## Records a change touches

`anb context` takes several files and prints the records bound to each. Give it the files the branch changed:

<!-- output -->
```text
$ anb context $(git diff --name-only main)
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md

agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
    Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again.
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

Two records come back, and each is a question for the review. The rule asks whether `deliver.ts` still signs the bytes it sends, and the diff only reads a response header there, so it does. The decision asks whether every failure other than a 410 is still retried. The check reports only the decision, because the rule is bound to whole files, and a binding to a file holds as long as the file exists.

## What a pass after anb bind tells you

Imke reads the decision, sees that 4xx answers are still retried, and confirms it:

<!-- run: ANB_AUTHOR="Imke Thornapple" anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Confirm the retry decision after Retry-After" -->
<!-- output -->
```text
$ git log --format="%h %an %s" main..
4b66332 Imke Thornapple Confirm the retry decision after Retry-After
0d46bab Imke Thornapple Honour Retry-After on 429 and 503 responses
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

The check passes now because the decision points at the new lines. The diff of the notebook is where the claim sits: a new range and a new checksum, and a body nobody touched. Read that body against the code. It says every failure is retried "on the backoff", and a 429 or a 503 with a Retry-After header now waits for the time the header names. The statement is no longer quite true, and no check could have said so. The review asks Imke to edit the decision or to supersede it with one that names the header.

Look at what the bind covers as well. `parseRetryAfter` on lines 18 to 23 and the cap of one day on line 4 are bound to nothing, so a later change to the cap reaches no record and no check. Whether the cap deserves a decision of its own is a question for the review, and [Tie a decision to its code](tie-a-decision-to-its-code.md) helps choose its lines.

## What no check sees

- A change outside the bound lines that makes a statement false: a callee, a type, a configuration value.
- Code bound to no record at all.
- Changes inside a file that a record binds as a whole: the check holds such a binding as long as the file exists.
- A body that no longer matches its code after someone ran `anb bind`.

## Documentation for this page

- [Check](../documentation/check.md): what the check reads, its output formats, exit codes and the CI job.
- [Bindings](../documentation/bindings.md): what the checksum ignores, and what a binding does not claim.
- [Commands](../documentation/commands.md): every option of `check`, `context` and `bind`.
