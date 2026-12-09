---
title: Tie a decision to its code
description: 'Bind a decision to the lines that would have to change for it to stop being true, bind a second place when there is one, and give rules patterns instead of lines.'
---

Bind a decision to the lines that would have to change for the decision to stop being true. Those lines decide two things. When they change, the check asks someone to read the decision again. When an agent first touches their file, anb's hooks bring the decision into its session.

<!-- fixture: webhook-delivery -->

## Lines that carry a statement

The webhook service has one decision about retries, "Every failed attempt is retried except a 410". Its body says every status other than a 2xx and 410 is retried, 4xx included, and so is an attempt that got no answer. Here is the code:

<!-- output -->
```text
$ cat -n src/retry.ts
     1	export type Next = { kind: "done" } | { kind: "retry"; at: Date } | { kind: "disable" } | { kind: "failed" };
     2	
     3	const BACKOFF_MINUTES = [1, 5, 30, 120, 720];
     4	
     5	export function next(status: number | null, attempt: number, now: Date): Next {
     6	  if (status !== null && status >= 200 && status < 300) return { kind: "done" };
     7	  if (status === 410) return { kind: "disable" };
     8	  if (attempt >= BACKOFF_MINUTES.length) return { kind: "failed" };
     9	  const minutes = BACKOFF_MINUTES[attempt];
    10	  return { kind: "retry", at: new Date(now.getTime() + minutes * 60_000) };
    11	}
```

Imke bound the decision to lines 5 to 11, the whole of `next()`. The statement is about every status, so any new line in that function could break it. Bound to line 7 alone, the decision would pass the check after someone added `if (status === 404) return { kind: "failed" };` right under it, because line 7 would still be there, unchanged.

She also left lines 1 to 3 out. The decision says nothing about how long each retry waits, so a change to `BACKOFF_MINUTES` shouldn't ask anyone to reread it.

A binding to a file without lines is a different promise. The check only confirms that the file still exists, so it never notices a change inside it. Such a binding still brings the decision to a session that touches the file. Use it when the decision is about where something lives, and lines when it is about what the code does.

## A second place is a second binding

Part of the statement lives in another file. "So is an attempt that got no answer" holds because `send()` in `src/deliver.ts` turns a failed request into a `null` status and passes it to `next()`. If someone changed that `catch` to give up, the decision would be false and `src/retry.ts` would be untouched. A second binding covers it:

<!-- output -->
```text
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/deliver.ts#L13-L20'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/deliver.ts#L13-L20
             checksum: 06818c341cfa18cf
$ anb show decision.every-failed-attempt-is-retried-except-a-410
decision.every-failed-attempt-is-retried-except-a-410
  type: decision
  file: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
  bound to: src/retry.ts#L5-L11
  bound to: src/deliver.ts#L13-L20

---
title: Every failed attempt is retried except a 410
author: Imke Thornapple
created: 2026-12-01
paths:
  - path: src/retry.ts#L5-L11
    checksum: "0084667801219880"
  - path: src/deliver.ts#L13-L20
    checksum: 06818c341cfa18cf
---
Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
```

The new binding was added beside the first. From now on the decision also arrives when an agent first touches `src/deliver.ts`:

<!-- output -->
```text
$ anb context src/deliver.ts
agent-notebook: 2 records are bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read them before you change what they describe: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md, .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

A pass says the bound lines are unchanged, and code they call can still change what they mean. You choose the lines that carry the statement, and [Bindings](../documentation/bindings.md) states exactly what a binding claims, along with the ranges `add` and `bind` refuse.

## Rules take patterns

The signing rule, "A request is signed over the exact bytes sent", is bound to `src/deliver.ts` and `src/sign.ts`. A rule's paths say where it applies: a session that touches a matching file receives the rule, and a harness that loads rule files reads those paths as patterns. A rule takes no lines:

<!-- output -->
```text
$ anb bind rule.a-request-is-signed-over-the-exact-bytes-sent 'src/deliver.ts#L11'
error[rule-with-lines]: a rule is bound to patterns, and this binding has lines
 |
 = help: bind the rule to the file, or add a decision
```

A statement that stands on particular lines of code is a decision. Write it as one and bind it to those lines.

[Bindings](../documentation/bindings.md) covers the forms of a binding, what the checksum ignores, how moved lines are found and every refusal at write time. [Commands](../documentation/commands.md) gives the options of `add` and `bind`.
