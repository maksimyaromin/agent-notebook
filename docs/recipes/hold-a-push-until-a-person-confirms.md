---
title: Hold a push until a person confirms
description: 'A git pre-push hook runs the check, so a push that changes the code under a decision stops until whoever pushes has read the decision and answered for it. No agent is involved.'
---

Uses: no agent, no method, `anb setup --agent none --git-hook`.

`git push` can stop until whoever pushes has answered for the decisions their change touches. `anb setup --agent none --git-hook` writes a pre-push hook into your clone, and from then on git runs `anb check` before every push. When a commit has changed the lines under a decision, the check fails and git refuses the push. The error names the decision to read and the command that answers for it. No agent is involved, so this works for a team that writes every line by hand.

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

With `--agent none`, setup writes nothing into any agent's files, so no session gets anything from agent-notebook. If git itself fails in the clone, the check can't run, and the hook refuses the push for that reason too. [Setup](../documentation/setup.md) lists what the other choices write.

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

Imke's commit changed the lines the retry decision is bound to, so the check failed, git refused the push and nothing reached the remote.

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

The check passes, and git sends both commits.

## What a refusal tells you

A refused push means that code under a decision changed and nobody has said yet whether the decision still holds. Imke read the diff and answered with one command. Her answer is a two-line change to the decision's file, and the history shows who committed it and when. The check compares lines, not meaning, so it stops a change that keeps a decision the same way it stops one that breaks it, and the person who reads the diff tells the two apart. When a change does make a decision untrue, you edit, supersede or archive the decision instead of binding it again, and [When a check fails](../daily-work/when-a-check-fails.md) walks through that choice.

## What your team shares

The decisions and every answer to them are in the repository. Imke's bind is a commit, so anyone who reads the history sees who bound the decision again, after which change, and when. The hook stays in her clone, because git doesn't commit `.git/hooks/`. Each teammate who wants the check before a push runs the same setup command in their own clone, with `anb` installed, because the hook calls it by name. To check every pull request whoever pushes it, add the CI job that `anb setup --ci github` writes.

[Check](../documentation/check.md) describes what the check reads, its output formats and the same check in CI, and [Turn your project's principles into rules](turn-your-projects-principles-into-rules.md) shows the CI job failing a pull request.
