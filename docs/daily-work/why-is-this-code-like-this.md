---
title: Why is this code like this?
description: 'Find the records bound to a file, live and archived, the task a decision came from and how it ended, and every earlier state of a record.'
---

You open `src/retry.ts` and find `next()` retrying a 404 as if it were a 500. Before you call it a bug, ask the notebook. `anb list --path src/retry.ts --archive` lists every record that names the file, including the ones that have ended. From each of them, `anb show` leads to the reason, the task that produced it and how that task ended.

<!-- fixture: webhook-delivery -->

In this repository Imke Thornapple taught the service to honour Retry-After in a task of its own. She replaced the retry decision with a wider one bound to the new lines, and closed the task with its outcome:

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

Without `--archive` you get what holds today, the same decision an agent working on this file is pointed to. With it, the decision it replaced comes back too, marked `(archived)`. Both answer the question for the whole file: a record bound to a few lines of it is listed, and so is a rule bound to the file as a whole.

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

So the 404 retry was chosen: an endpoint in the middle of a deploy answers 404, and treating that as final dropped events. The lines above the file are what `show` adds, things the file cannot say about itself: the lines the decision is bound to, and the records it names, each marked `(archived)` once it has ended. The `task` field leads to the work that produced the decision, and `supersedes` to the decision it replaced.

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

A closed task keeps its body and its whole log in `archive/tasks/`. The last entry is the outcome `anb close --outcome` wrote, which here gives the reason for the one-day cap that the decision states without one. `records:` lists the records that name the task, so you can go from a task to everything it left behind as well as back.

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

An archived record is kept as it was when it ended. Its binding is frozen: `src/retry.ts#L5-L11` names the lines of the code it was written about, and the check no longer compares them with today's file. Those lines are still in git, in the commit before the change that archived the decision:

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

## Every state of a record

A record is a file in git, so its history is git's. `--follow` keeps it across the move into `archive/`:

<!-- output -->
```text
$ git log --follow --format="%h %an %ad %s" --date=short -- .agent-notebook/archive/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
ed8ddc4 Imke Thornapple 2026-12-01 Honour Retry-After on 429 and 503 responses
1f033db Alice Baker 2026-12-01 Start the webhook delivery service
```

`git log -p --follow` adds each change to the body and the binding, so you see when the reason was reworded and when someone ran `anb bind` to confirm it after the code moved.

## When no record is bound

`anb list <text> --archive` searches the names and titles of every record, ended ones included; each word you type must begin a word of the name or the title. When that finds nothing either, nobody wrote the reason down, and `git log` and `git blame` are what is left. Once you have the answer, a decision bound to the lines saves the next reader the search: [Tie a decision to its code](tie-a-decision-to-its-code.md) shows how to choose them.

## Asking an agent

In a repository set up for its agent, a session receives the live decision once: in Claude Code at its first `Read`, `Edit` or `Write` of `src/retry.ts`, in Codex at its first `apply_patch` of the file, in Pi after its first `read`, `edit` or `write` tool on it. [What a session receives](../documentation/what-a-session-receives.md) gives each agent's moment. An agent can also ask for it with `anb context src/retry.ts`. Archived records never reach a session. To ask an agent why the code is the way it is, ask it to run `anb list --path src/retry.ts --archive` and read what it lists.

## Documentation for this page

- [Records](../documentation/records.md): fields, links, and what happens to a record that is superseded or archived.
- [Tasks](../documentation/tasks.md): the log, the outcome, and what `close` does with the records that name a task.
- [Bindings](../documentation/bindings.md): what a binding claims and what it does not.
- [Commands](../documentation/commands.md): every option of `list` and `show`.
