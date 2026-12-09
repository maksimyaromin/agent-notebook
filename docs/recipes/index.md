---
title: A webhook service and its notebook
description: 'The small service every recipe runs on: what it does, the four records of its notebook, and the Retry-After change each recipe makes to it.'
---

Every recipe in this part uses the same code: a small TypeScript service that sends a product's events to the URLs its customers register. It signs each request with the customer's secret and posts it. When an attempt fails, it tries again after 1, 5, 30, 120 and 720 minutes, and a 410 from a customer's endpoint disables that endpoint at once. Imke Thornapple and her colleagues run the service, and they keep what they know about it in `.agent-notebook/`.

## Four records

<!-- fixture: webhook-delivery -->

Every block of output on this page is the binary's own, run on a copy of the service's repository.

<!-- output -->
```text
$ anb list
decision.every-failed-attempt-is-retried-except-a-410  Every failed attempt is retried except a 410
note.delivery-and-attempt  Delivery and attempt
rule.a-request-is-signed-over-the-exact-bytes-sent  A request is signed over the exact bytes sent
task.let-a-customer-replay-failed-deliveries-from-the-dashboard  Let a customer replay failed deliveries from the dashboard
4 records
```

- The decision "Every failed attempt is retried except a 410" is bound to lines 5 to 11 of `src/retry.ts`, the whole of `next()`. It says why a 404 or a 401 goes to the backoff like a 500: customers' endpoints answer with those codes for minutes while they deploy, and a delivery that treated them as final lost the event.
- The rule "A request is signed over the exact bytes sent" is bound to `src/deliver.ts` and `src/sign.ts`. If the payload is serialized a second time after signing, the keys can come out in a different order, and every receiver then rejects the signature.
- The note "Delivery and attempt" defines two words. A delivery is one event for one endpoint, an attempt is one HTTP request of that delivery, and a delivery has at most six attempts.
- The task "Let a customer replay failed deliveries from the dashboard" is open. One question in it is still open: whether a replay keeps the delivery id.

## Retry-After change

Every recipe makes one change, "Honour Retry-After on 429 and 503". When an endpoint answers 429 or 503 with a `Retry-After` header, the next attempt waits the time the header names, never more than one day, instead of following the backoff. Each recipe starts from the code before this change.

The change rewrites `next()`, so it rewrites the lines the decision is bound to. It keeps the decision: a 404 still goes to the backoff, and a 410 still disables the endpoint. Imke commits the change, and the check reports the decision:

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

The check knows that the lines under the decision changed, and in which commit, and it asks a person whether the decision still holds. In every recipe it does, and [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md) shows how a person answers.

## Recipes

They are ordered by how much each one sets up, from no agent at all to an agent that anb has no setup for.

- [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md): a pre-push hook runs the check, and no agent is involved.
- [Give an agent every rule word for word](give-an-agent-every-rule-word-for-word.md): Claude Code loads the whole signing rule itself when the agent reads `src/deliver.ts`.
- [Resume a plan where yesterday's session stopped](resume-a-plan-where-yesterdays-session-stopped.md): a Superpowers plan becomes a task, and the next session opens on its first unchecked step.
- [Ask a reviewer to confirm a decision in CI](ask-a-reviewer-to-confirm-a-decision-in-ci.md): Spec Kit keeps its specs, and the job that setup writes fails a pull request until someone confirms the decision.
- [Keep a ticket tracker inside your repository](keep-a-ticket-tracker-inside-your-repository.md): Matt Pocock's skills on Codex, with triage labels declared as fields that `anb add` refuses to accept when they are misspelled.
- [Clone a branch and pick up its task](clone-a-branch-and-pick-up-its-task.md): with OpenSpec on Pi, a fresh clone of a branch opens on that branch's task and its last log entry.
- [Start in one agent, finish in another](start-in-one-agent-finish-in-another.md): a task started in Claude Code reaches Codex on a second clone with its last log entry.
- [Let a script hand out work](let-a-script-hand-out-work.md): a shell loop picks a task, starts it and runs OpenCode on it.
- [Bring an agent anb has no setup for](bring-an-agent-anb-has-no-setup-for.md): Qwen Code with one session-start hook entry written by hand.
