---
title: Decide what stays
description: 'A task''s log ends with the task. Decisions, rules and notes stay until someone supersedes or archives them, and an archived record leaves every session.'
---

Most of what a piece of work produces ends with it. A task's log is the running account of the work, and when the task closes, the log goes to the archive with it and no session receives it again. What stays is what someone chose to write as a decision, a rule or a note. A decision bound to code comes back for review when that code changes, and a record that stops being true leaves the sessions when you supersede or archive it.

<!-- fixture: webhook-delivery -->

## What ends with a task

Alice has started the replay task ([Pick up where you left off](pick-up-where-you-left-off.md) shows how). Progress goes into the log. The one choice a later change could undo goes into a decision:

<!-- run: git switch --quiet --create feat/replay && anb start replay -->

<!-- output -->
```text
$ anb log "The replay endpoint calls send() with a copy of the delivery; the dashboard passes the delivery id."
      Logged task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             2026-12-01 Alice Baker: The replay endpoint calls send() with a copy of the delivery; the dashboard passes the delivery id.
$ anb add decision "A replay is a new delivery that names the one it replays" --body "A replay gets its own webhook-id and carries the original id in webhook-replay-of. A receiver that deduplicates on webhook-id would drop a replay that kept the original id."
       Added decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays
             .agent-notebook/decisions/decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays.md
             author: Alice Baker (git user.name)
             task: task.let-a-customer-replay-failed-deliveries-from-the-dashboard
```

`add` filled in the task the decision came from. Then Alice closes the task:

<!-- output -->
```text
$ anb close --outcome "Done: the dashboard replays a failed delivery; the endpoint and the delivery list shipped on this branch."
      Closed task.let-a-customer-replay-failed-deliveries-from-the-dashboard
             .agent-notebook/archive/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
        Kept decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays
             it names this task and stays in the working set
$ anb list replay --archive
decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays  A replay is a new delivery that names the one it replays
task.let-a-customer-replay-failed-deliveries-from-the-dashboard  Let a customer replay failed deliveries from the dashboard (archived)
2 records
$ anb show decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays
decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays
  type: decision
  file: .agent-notebook/decisions/decision.a-replay-is-a-new-delivery-that-names-the-one-it-replays.md
  links to: task.let-a-customer-replay-failed-deliveries-from-the-dashboard (archived)

---
title: A replay is a new delivery that names the one it replays
author: Alice Baker
created: 2026-12-01
task: task.let-a-customer-replay-failed-deliveries-from-the-dashboard
---
A replay gets its own webhook-id and carries the original id in webhook-replay-of. A receiver that deduplicates on webhook-id would drop a replay that kept the original id.
```

The task and its log are in the archive, marked so in the list. The decision stayed in the working set and still names its task, so anyone who reads it can open the work it came from. [Tasks](../documentation/tasks.md) covers how `close` can archive such records with the task instead.

## What deserves a record

Ask what the next person to touch this code would otherwise get wrong, or ask about. Their answer goes into a record, and everything else goes into the log.

| Type | Write one when | In the replay task |
|---|---|---|
| decision | a choice was made for a reason that the code doesn't show, and someone could undo it | a replay gets a new `webhook-id`, because a receiver that deduplicates would drop one that reused the original |
| rule | an instruction applies to whoever works here, in every session or in certain files | a request is signed over the exact bytes sent |
| note | a fact or a term is worth finding by search | what a delivery and an attempt are |
| log entry | it is progress, an attempt, or where you stopped | the endpoint calls `send()` with a copy of the delivery |

A preference that is yours alone, and not the team's, goes under `local/` or into your global notebook ([Personal and global notebooks](../documentation/personal-and-global-notebooks.md)).

## When a record stops being true

Later the team decides that an endpoint still answering 404 on the fifth attempt has been removed, and Imke changes `next()` to disable it. The retry decision says only a 410 disables an endpoint, so the check fails on it ([When a check fails](when-a-check-fails.md) reads the full error):

<!-- run: git add --all && git commit -qm "Replay failed deliveries" -->
<!-- run: git apply "$STEPS/disable-on-404.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Disable an endpoint that still answers 404 on the fifth attempt" -->

<!-- output -->
```text
$ anb check --output-format concise
.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15: error[modified] the bound lines have changed
     Summary 4 records, 3 bindings: 1 error, 0 warnings
```

The choice itself changed, so Imke writes a new decision that supersedes the old one. The old decision stays readable in the archive, with the reasoning about deploys that the new one builds on:

<!-- output -->
```text
$ ANB_AUTHOR="Imke Thornapple" anb add decision "A 410, or a 404 on the fifth attempt, disables the endpoint" --path 'src/retry.ts#L5-L12' --supersedes decision.every-failed-attempt-is-retried-except-a-410 --body "Every other failure is retried on the backoff, 4xx included, and so is an attempt that got no answer. A 404 while a customer deploys lasts minutes. The fifth attempt comes more than two hours after the first, and an endpoint that still answers 404 then has been removed."
       Added decision.a-410-or-a-404-on-the-fifth-attempt-disables-the-endpoint
             .agent-notebook/decisions/decision.a-410-or-a-404-on-the-fifth-attempt-disables-the-endpoint.md
             author: Imke Thornapple (ANB_AUTHOR)
       Bound src/retry.ts#L5-L12
             checksum: 11e0cde504e21753
    Archived decision.every-failed-attempt-is-retried-except-a-410
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.a-410-or-a-404-on-the-fifth-attempt-disables-the-endpoint: A 410, or a 404 on the fifth attempt, disables the endpoint
Read it before you change what it describes: .agent-notebook/decisions/decision.a-410-or-a-404-on-the-fifth-attempt-disables-the-endpoint.md
$ anb show decision.every-failed-attempt-is-retried-except-a-410
decision.every-failed-attempt-is-retried-except-a-410
  type: decision
  file: .agent-notebook/archive/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
  bound to: src/retry.ts#L5-L11
  superseded by: decision.a-410-or-a-404-on-the-fifth-attempt-disables-the-endpoint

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

`--supersedes` moved the old decision to the archive. An agent that first touches `src/retry.ts` now gets the new decision only, and `show` on the old one names its successor.

A record also ends without a successor: `anb archive <name>` when the code or the fact it describes is gone, and `anb restore <name>` brings it back. [When a check fails](when-a-check-fails.md#bind-edit-supersede-or-archive) sets out when each answer fits.

## What an archived record still does

An archived record keeps its name and its file under `.agent-notebook/archive/`. From then on:

- no text that anb prints into a session delivers it;
- its bindings are frozen, and the check no longer compares their lines with the code;
- its file is still checked for its shape and its name, so a bad value in an archived file still fails the check;
- references to it still resolve, which is why the replay decision can name its closed task.

`anb list --archive` and `anb show` read the archive, and git keeps every version of every record.

[Records](../documentation/records.md) describes the four types, their fields and how a record ends. [Tasks](../documentation/tasks.md) covers `close` and its options, and [Check](../documentation/check.md) what the check reads in the archive.
