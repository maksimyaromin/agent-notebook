---
title: When a check fails
description: 'An error from anb check means the code under a decision changed. Read the decision and the change, then bind it again, edit it, supersede it or archive it.'
---

`anb check` fails when the code a decision is bound to has changed since the decision was written. The check sees that the lines changed. Whether the decision is still true is for someone who reads it to say, and the error keeps that reading short: it names the change, prints the command that shows it, and prints the command that records your answer.

You meet the error wherever the check runs: in your terminal, in a hook before a push, in CI, or as a line at the start of an agent's session. [Check](../documentation/check.md) describes each of those places and what the check prints there.

<!-- fixture: webhook-delivery -->

## What error[modified] says

In the webhook service, Imke taught the retry logic to honour `Retry-After` on 429 and 503 responses and committed the change. The function she edited carries the decision "Every failed attempt is retried except a 410", and the decision is bound to it. Alice runs the check:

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

The arrow points into the record, at the checksum that no longer matches any lines in the repository. The note names the commits that touched `src/retry.ts` since the decision was written, each with its author, date and message. The first help line is the `git diff` that shows exactly that change. The second is the command to run if the decision still holds.

Until someone answers, a session that anb's hooks start in this repository opens with the count of errors. An agent that first touches `src/retry.ts` in a session gets the decision with a warning beside it; [What a session receives](../documentation/what-a-session-receives.md) says what counts as a first touch in each harness. `anb context` prints both texts:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Check: 1 error. Run `anb check`.
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
    Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again.
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

## Read a decision, then its change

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

`show` marks the binding `modified`. The help line's `git diff` starts at the commit that last wrote the decision, which here is the one before Imke's:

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

The decision is about which failures end a delivery. After the change, every status except 410 is still retried, 4xx included, and an attempt with no answer still goes on the backoff. A 429 or a 503 that carries `Retry-After` now waits as long as the endpoint asks, up to 24 hours, before it is retried. Nothing that used to be retried has become final, so the decision holds.

## Bind, edit, supersede or archive

No message makes this choice for you. Each answer leaves a change in the record that a reviewer can read:

| What you found | What you do |
|---|---|
| The decision holds as written | `anb bind <name> '<path>#L<first>-L<last>'` binds it to the lines as they are now |
| The decision holds, but its text no longer matches the code | edit the body, then bind it |
| The team now chooses differently | `anb add decision "<title>" --supersedes <name>` writes the new decision, and the old one moves to the archive |
| The code it describes is gone | `anb archive <name>` |

The second row is a matter of how exact you want the text. The body says failures are retried "on the backoff", and a 429 with `Retry-After` no longer is. A team that keeps its decisions word for word edits that sentence in the same commit. Alice keeps the wording, since the decision's point is which failures are final.

`next()` now spans lines 6 to 16, and Alice binds the decision to them. [Tie a decision to its code](tie-a-decision-to-its-code.md) is about choosing those lines.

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

`bind` replaced the failing binding and recorded the new checksum. The record's diff is two lines, the path and the checksum, and it goes into the same pull request as the code, where a reviewer sees that someone read the decision and kept it ([Reviewing a change](reviewing-a-change.md)). The reference skill gives an agent the same answers, so an agent that meets the error can make the same repair; whoever reviews the pull request sees which answer it chose.

A superseded decision stays readable in the archive, and [Decide what stays](decide-what-stays.md) walks through one.

## Lines that moved

A binding is `moved` when its lines still exist, unchanged, in another file. When they exist in one other file only, `anb check --fix` repairs it without asking you anything; when they turn up in several, [Messages](../documentation/messages.md#moved) says how to choose. Alice renames `src/retry.ts` to `src/backoff.ts` and commits:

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

[Check](../documentation/check.md) gives the reach of `--fix`, and [Bindings](../documentation/bindings.md) defines all four statuses, `deleted` among them, with what git adds to a failing one. [Messages](../documentation/messages.md#modified) lists every diagnostic with its repair.
