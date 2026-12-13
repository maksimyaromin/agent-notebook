---
title: When a check fails
description: '`anb check` failed with error[modified]: someone changed the code a decision is bound to. How to read the decision and the change, and then bind it again, edit it, supersede it or archive it.'
---

`anb check` failed with `error[modified]`. Someone changed code a decision is bound to, and the check won't pass until somebody says whether the decision still holds. You read the decision, read the change, and answer. When the decision holds as written, the answer is one command. Either way it ends up as a change to the decision's file in the same pull request as the code, so later sessions get a decision that matches what the code does.

You'll meet this error wherever the check runs: in your terminal, in the pre-push hook, in CI. An agent's session also starts with the number of errors. [Check](../documentation/check.md) covers each of those places. The check can fail for other reasons too, such as a broken field in a record or a link to a record that doesn't exist, and if git itself fails in the repository it stops with `error[git-failed]` and checks nothing. [Messages](../documentation/messages.md) lists every diagnostic with its repair.

<!-- fixture: webhook-delivery -->

## What error[modified] says

The example is the webhook delivery service from the [Quickstart](../start/quickstart.md). Imke changed its retry logic to honour `Retry-After` on 429 and 503 responses and committed. The decision "Every failed attempt is retried except a 410" is bound to the function she edited, so the check fails:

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
  = note: src/retry.ts changed in 1 commit since the decision was written: c1032da (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 45b79c1 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
```

The report gives you what you need to act: the decision, the commits that changed its lines, a `git diff` command that shows the change, and the command to run if the decision still holds. [Check](../documentation/check.md#a-failing-binding) goes through it part by part.

Until someone answers, the agents working in the repository get the failure too. A session started through the hooks opens with the number of errors, and when the agent first works with `src/retry.ts`, it gets the decision with a warning beside it. [What a session receives](../documentation/what-a-session-receives.md#at-first-touch-of-a-file) says what counts as working with a file in each agent. `anb context` shows both texts:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Check: 1 error. Run `anb check`.
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
    Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again.
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

## Read before you answer

Start with the decision itself:

<!-- output -->
```text
$ anb show decision.every-failed-attempt-is-retried-except-a-410
decision.every-failed-attempt-is-retried-except-a-410
  type: decision
  file: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
  bound to: src/retry.ts#L5-L11 (modified)

---
title: Every failed attempt is retried except a 410
author: Imke Thornapple
created: 2026-12-01
paths:
  - path: src/retry.ts#L5-L11
    checksum: "0084667801219880"
---
Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
```

Then the change. The `git diff` in the help line starts from the commit that last wrote the decision, here the one before Imke's:

<!-- output -->
```text
$ git diff HEAD~1 HEAD -- src/retry.ts
diff --git a/src/retry.ts b/src/retry.ts
index 6bb39b9..d05a038 100644
--- a/src/retry.ts
+++ b/src/retry.ts
@@ -1,11 +1,23 @@
 export type Next = { kind: "done" } | { kind: "retry"; at: Date } | { kind: "disable" } | { kind: "failed" };
 
 const BACKOFF_MINUTES = [1, 5, 30, 120, 720];
+const MAX_RETRY_AFTER_MS = 24 * 60 * 60_000;
 
-export function next(status: number | null, attempt: number, now: Date): Next {
+export function next(status: number | null, attempt: number, now: Date, retryAfter: string | null = null): Next {
   if (status !== null && status >= 200 && status < 300) return { kind: "done" };
   if (status === 410) return { kind: "disable" };
   if (attempt >= BACKOFF_MINUTES.length) return { kind: "failed" };
+  if ((status === 429 || status === 503) && retryAfter !== null) {
+    const at = parseRetryAfter(retryAfter, now);
+    if (at !== null) return { kind: "retry", at };
+  }
   const minutes = BACKOFF_MINUTES[attempt];
   return { kind: "retry", at: new Date(now.getTime() + minutes * 60_000) };
 }
+
+function parseRetryAfter(value: string, now: Date): Date | null {
+  const seconds = Number(value);
+  const at = Number.isFinite(seconds) ? new Date(now.getTime() + seconds * 1000) : new Date(value);
+  if (Number.isNaN(at.getTime()) || at <= now) return null;
+  return new Date(Math.min(at.getTime(), now.getTime() + MAX_RETRY_AFTER_MS));
+}
```

The decision is about which failures end a delivery. After Imke's change every status except 410 is still retried, 4xx included, and so is an attempt that got no answer. Only the wait is different: a 429 or 503 with `Retry-After` waits as long as the endpoint asks, up to a day. Nothing that was retried before has become final, so the decision holds.

## Bind, edit, supersede or archive

Each answer leaves a change in the record that a reviewer can read:

| What you found | What you do |
|---|---|
| The decision holds as written | `anb bind <name> '<path>#L<first>-L<last>'` binds it to the lines as they are now |
| The decision holds, but a sentence of it no longer matches the code | edit the body, then bind it |
| The team now chooses differently | `anb add decision "<title>" --supersedes <name>` writes the new one and moves the old one to the archive |
| The code it describes is gone | `anb archive <name>` |

Here it's the second row. The body says failures are retried "on the backoff", and that's no longer accurate: a 429 with `Retry-After` waits for the time the header names. So you fix that sentence, then bind the decision to `next()` as it is now, lines 6 to 16. [Bind a decision to its code](bind-a-decision-to-its-code.md#which-lines-to-bind) is about choosing those lines.

<!-- run: perl -pi -e 's/ is retried on the backoff, 4xx included, and so is an attempt that got no answer\./ is retried, 4xx included, and so is an attempt that got no answer. A retry waits on the backoff, or for the time a 429 or a 503 names in Retry-After, at most one day./' .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md -->

<!-- output -->
```text
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/retry.ts#L6-L16
             checksum: 1f181b76c3de9ce4
             replaces path: src/retry.ts#L5-L11
$ anb check
     Summary 4 records, 3 bindings: no errors
$ git commit --quiet --all --message "Confirm the retry decision after Retry-After"
```

The decision's diff now has the rewritten sentence, the new path and the new checksum, and it goes into the same pull request as the code. The reviewer sees which lines the decision is bound to and what it now says, and can judge both against the code. [Reviewing a change](reviewing-a-change.md#what-a-pass-after-anb-bind-tells-you) covers their side.

An agent that runs into this error can do the same. The skill that `anb setup` installs tells it how, and the pull request shows which answer it chose.

A superseded decision stays readable in the archive; [Decide what stays](decide-what-stays.md#when-a-record-stops-being-true) walks through one.

## Lines that moved

A binding is `moved` when its lines still exist, unchanged, in another file. When they exist in one other file only, `anb check --fix` rewrites the binding. When they turn up in several files, `--fix` leaves the binding alone, and the help line gives you the `anb bind ... --replace` that names the right one. For example, rename `src/retry.ts` to `src/backoff.ts` and commit:

<!-- run: git mv src/retry.ts src/backoff.ts && git commit -qm "Call the retry module backoff" -->

<!-- output -->
```text
$ anb check
error[moved]: the bound lines are in another file
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:6:11
  |
6 |   - path: src/retry.ts#L6-L16
  |           ^^^^^^^^^^^^^^^^^^^ now src/backoff.ts#L6-L16
  |
  = help: `anb check --fix` rewrites the binding

     Summary 4 records, 3 bindings: 1 error, 0 warnings
             1 error can be fixed with `anb check --fix`
$ anb check --fix
       Fixed decision.every-failed-attempt-is-retried-except-a-410
             src/retry.ts#L6-L16 -> src/backoff.ts#L6-L16
     Summary 4 records, 3 bindings: no errors
```

[Check](../documentation/check.md#repairs-that-need-no-judgement) lists what `--fix` repairs. [Bindings](../documentation/bindings.md#statuses) defines every status a binding can have, `deleted` included, and what git adds to the report of a failing one. [Messages](../documentation/messages.md#diagnostics) lists every diagnostic with its repair.
