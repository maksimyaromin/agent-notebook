---
title: Hold a push until a person confirms
description: 'A pre-push hook runs anb check: a push that changes the lines under a decision is refused until a person binds the decision again. No agent is involved.'
---

Uses: no agent, no method, `anb setup --agent none --git-hook`.

You can hold the notebook against the code without any agent. `anb setup --agent none --git-hook` writes one git hook into this clone, and from then on `git push` runs `anb check` first. When a commit has changed the lines under a decision, the push is refused. The error tells whoever pushed which decision to read and which command confirms it.

## Set up

<!-- fixture: webhook-delivery -->

<!-- run: git init -q --bare ../hold-a-push-remote.git && git remote add origin ../hold-a-push-remote.git && git push -q origin main -->

The team's remote here is a bare repository next to the clone, so every push below runs without a forge. The notebook is already in the repository, so setup only has the hook to write:

<!-- output -->
```text
$ anb setup --agent none --git-hook
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .git/hooks/pre-push
$ cat .git/hooks/pre-push
#!/bin/sh
# managed-by: anb
exec anb check
```

Setup writes the hook into this clone only, and every clone that wants the check runs the same command. With `--agent none`, setup writes nothing into any agent's files, so no session receives anything from anb. [Setup](../documentation/setup.md) lists what the other choices write.

## Push that changes a decision's lines

Imke Thornapple commits the Retry-After change and pushes it:

<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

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
  = note: src/retry.ts changed in 1 commit since the decision was written: 0d46bab (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 1f033db HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
error: failed to push some refs to '../hold-a-push-remote.git'
```

The decision was bound to lines 5 to 11 of `src/retry.ts`, and no lines in the repository have that checksum any more. The note names the commit that changed them, its author and its date. The check failed, so the hook refused the push, and nothing reached the remote.

## Read what changed, then confirm

The decision says that every failure except a 410 is retried, 4xx included. Imke reads what her commit changed. Hers is the only commit since the decision was written, so `HEAD~1` shows the same change as the help line's `git diff`:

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

A 404 still goes to the backoff, and a 410 still disables the endpoint. The only change is how long a 429 or a 503 waits. The decision holds, so Imke binds it to the lines `next()` occupies now, 6 to 16, then commits and pushes again:

<!-- output -->
```text
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/retry.ts#L6-L16
             checksum: 1f181b76c3de9ce4
             replaces path: src/retry.ts#L5-L11
$ git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Confirm the retry decision"
$ git push origin main
     Summary 4 records, 3 bindings: no errors
To ../hold-a-push-remote.git
   1f033db..5fef91b  main -> main
```

The check passes, and git sends both commits. The second commit changes two lines of the decision's file, the binding and its checksum, so anyone who reads the history can see who confirmed the decision and when.

## What a refusal tells you

The check compares the bound lines with their checksum. It doesn't know what the decision means. It refused a change that keeps the decision, and it would refuse a change that breaks it in exactly the same way. Only the person who reads the decision and the diff can tell the two apart. When the decision no longer holds, you edit it, supersede it or archive it instead of binding it again, and [When a check fails](../daily-work/when-a-check-fails.md) walks through that choice. What the check reads, its output formats and the same check in CI are described on [Check](../documentation/check.md).
