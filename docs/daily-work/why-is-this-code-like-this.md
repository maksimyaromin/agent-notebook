---
title: Why is this code like this?
description: 'How to find out why code is the way it is: the records bound to a file, live and archived, the task a decision came from and how it ended, and the history of a record.'
---

You're looking at code that seems wrong, and you want to know whether someone meant it. Start with `anb list --path <file> --archive`, which lists every record bound to the file, including the ones that have ended. From each record, `anb show` takes you to the reason, to the task that produced it and to how that task ended. Here the question is why `next()` in `src/retry.ts` retries a 404 as if it were a 500.

<!-- fixture: webhook-delivery -->

In the webhook delivery service from the [Quickstart](../start/quickstart.md), Imke Thornapple made the service honour `Retry-After` as a task of its own. She superseded the retry decision with a wider one bound to the new lines, and closed the task with its outcome.

<!-- run: ANB_AUTHOR="Imke Thornapple" anb add task "Honour Retry-After on 429 and 503" --body "An endpoint that answers 429 or 503 with a Retry-After header asks for a later attempt. The backoff ignores the header and tries again after one minute." && ANB_AUTHOR="Imke Thornapple" anb start honour retry after -->
<!-- run: git apply "$STEPS/retry-after.patch" && ANB_AUTHOR="Imke Thornapple" anb add decision "Every failed attempt is retried except a 410, and a 429 or 503 waits for Retry-After" --supersedes decision.every-failed-attempt-is-retried-except-a-410 --path 'src/retry.ts#L6-L23' --body "Every status other than a 2xx and 410 is retried, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. A 429 or a 503 with a Retry-After header is retried at the time the header names, at most one day ahead; without the header, or with one that does not parse, it waits on the backoff. Only 410 Gone disables the endpoint at once." -->
<!-- run: ANB_AUTHOR="Imke Thornapple" anb close --outcome "Done: a 429 or 503 waits for its Retry-After, at most one day. The cap keeps a broken header from parking a delivery for weeks." && git add -A && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qm "Honour Retry-After on 429 and 503 responses" -->

## Records bound to a file

<!-- output -->
```text
$ anb list --path src/retry.ts
decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503  Every failed attempt is retried except a 410, and a 429 or 503 waits for Retry-After
1 record
$ anb list --path src/retry.ts --archive
decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503  Every failed attempt is retried except a 410, and a 429 or 503 waits for Retry-After
decision.every-failed-attempt-is-retried-except-a-410  Every failed attempt is retried except a 410 (archived)
2 records
```

Without `--archive` you get what holds now: the decision an agent working on this file gets. Either way the list includes records bound to a few lines of the file as well as records bound to the whole file.

## Decision and its reason

<!-- output -->
```text
$ anb show decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503
decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503
  type: decision
  file: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503.md
  bound to: src/retry.ts#L6-L23
  links to: task.honour-retry-after-on-429-and-503 (archived)
  links to: decision.every-failed-attempt-is-retried-except-a-410 (archived)

---
title: Every failed attempt is retried except a 410, and a 429 or 503 waits for Retry-After
author: Imke Thornapple
created: 2026-12-01
task: task.honour-retry-after-on-429-and-503
supersedes: decision.every-failed-attempt-is-retried-except-a-410
paths:
  - path: src/retry.ts#L6-L23
    checksum: 0dc69fc521d1b1cb
---
Every status other than a 2xx and 410 is retried, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. A 429 or a 503 with a Retry-After header is retried at the time the header names, at most one day ahead; without the header, or with one that does not parse, it waits on the backoff. Only 410 Gone disables the endpoint at once.
```

So the 404 retry is deliberate: an endpoint in the middle of a deploy answers 404, and a delivery that treated it as final lost the event. Everything above the first `---` is added by `show`: the lines the decision is bound to and the records it names, each marked `(archived)` once it has ended. The `task` field leads to the work that produced the decision, and `supersedes` to the decision it replaced.

## Task it came from

<!-- output -->
```text
$ anb show task.honour-retry-after-on-429-and-503
task.honour-retry-after-on-429-and-503
  type: task
  file: .agent-notebook/archive/tasks/task.honour-retry-after-on-429-and-503.md
  records: decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503

---
title: Honour Retry-After on 429 and 503
author: Imke Thornapple
assignee: Imke Thornapple
created: 2026-12-01
---
An endpoint that answers 429 or 503 with a Retry-After header asks for a later attempt. The backoff ignores the header and tries again after one minute.
- 2026-12-01 Imke Thornapple: Done: a 429 or 503 waits for its Retry-After, at most one day. The cap keeps a broken header from parking a delivery for weeks.
```

A closed task keeps its body and its whole log in `archive/tasks/`. The last entry is the outcome that `anb close --outcome` wrote, and here it explains something the decision doesn't: why the wait is capped at one day. The `records:` line lists the records that name the task, so you can go from a task to everything it left behind as well as the other way.

## Decision it replaced

<!-- output -->
```text
$ anb show decision.every-failed-attempt-is-retried-except-a-410
decision.every-failed-attempt-is-retried-except-a-410
  type: decision
  file: .agent-notebook/archive/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
  bound to: src/retry.ts#L5-L11
  superseded by: decision.every-failed-attempt-is-retried-except-a-410-and-a-429-or-503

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

An archived record is kept as it was when it ended. Its binding is frozen: `src/retry.ts#L5-L11` names the lines of the code the decision was written about, and the check no longer compares them with the file as it is now. Those lines are still in git, in the commit before the change that archived the decision:

<!-- output -->
```text
$ git show HEAD~1:src/retry.ts | sed -n 5,11p
export function next(status: number | null, attempt: number, now: Date): Next {
  if (status !== null && status >= 200 && status < 300) return { kind: "done" };
  if (status === 410) return { kind: "disable" };
  if (attempt >= BACKOFF_MINUTES.length) return { kind: "failed" };
  const minutes = BACKOFF_MINUTES[attempt];
  return { kind: "retry", at: new Date(now.getTime() + minutes * 60_000) };
}
```

## History of a record

git has the history of a record's file, and `git log --follow` traces it across the move into `archive/`:

<!-- output -->
```text
$ git log --follow --format="%h %an %ad %s" --date=short -- .agent-notebook/archive/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
2ac9487 Imke Thornapple 2026-12-01 Honour Retry-After on 429 and 503 responses
45b79c1 Alice Baker 2026-12-01 Start the webhook delivery service
```

Add `-p` and you get every change to the body and the binding: when the reason was reworded, and when someone ran `anb bind` to confirm it after the code moved.

## When no record is bound

If nothing is bound to the file, search by text. `anb list <text> --archive` searches the names and titles of every record, ended ones included, and each word you type has to begin a word of the name or the title. It doesn't read bodies, so an empty result only tells you that no title uses your words. The reason may still be in a body, under other words, or in no record at all. `git log` and `git blame` on the lines are the next place to look. Once you have the answer, bind a decision to those lines so that the next reader finds it with `anb list --path`. [Bind a decision to its code](bind-a-decision-to-its-code.md#which-lines-to-bind) shows how to choose them.

## Ask an agent

In a repository that's set up for it, the hook gives an agent the live decision the first time in a session it works with `src/retry.ts`. [What a session receives](../documentation/what-a-session-receives.md#at-first-touch-of-a-file) says what counts as working with a file in each agent. The hook never gives an agent an archived record, though. To have an agent explain why code is the way it is, ask it to run `anb list --path src/retry.ts --archive` and read what it lists.

[Records](../documentation/records.md) covers a record's fields and links, and what happens to one that is superseded or archived. [Tasks](../documentation/tasks.md) covers the log, the outcome, and what `close` does with the records that name a task. [Bindings](../documentation/bindings.md#what-a-binding-does-not-claim) says what a binding claims, and [Commands](../documentation/commands.md) lists every option of `list` and `show`.
