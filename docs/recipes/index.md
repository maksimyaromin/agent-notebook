---
title: A webhook service and its notebook
description: 'The small service every recipe runs on and the four records of its notebook, what every recipe ties together, and the recipes in order of how much each one sets up.'
---

Each recipe takes a method or an agent you may already use, ties it to the notebook of one small service, and shows what your team gets from then on. An instruction tells the agent which of the method's results to record, and every teammate's sessions then get the rules and decisions it writes, each at the moment it applies.

Every recipe uses the same code: a small TypeScript service that sends a product's events to the URLs its customers register. It signs each request with the customer's secret and posts it. When an attempt fails, it tries again after 1, 5, 30, 120 and 720 minutes, and a 410 from a customer's endpoint disables that endpoint at once. Imke Thornapple and her colleagues run the service, and they keep what they know about it in `.agent-notebook/`.

## What a recipe ties together

Each recipe sets up the same pieces:

- an instruction in `CLAUDE.md` or [`AGENTS.md`](https://agents.md/) that says which of the method's results become which records, such as a principle that becomes a rule or a design choice that becomes a decision
- where the method needs fields of its own, a settings file that the notebook adopts with `anb setup --extends` ([Settings](../documentation/settings.md#extended-files))
- `anb setup` for each agent the team uses ([Setup](../documentation/setup.md))

## Four records

<!-- fixture: webhook-delivery -->

`anb list`, run in a copy of the service's repository, prints the notebook's records:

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

Every recipe starts from the code before one change, "Honour Retry-After on 429 and 503", and makes it: when an endpoint answers 429 or 503 with a `Retry-After` header, the next attempt waits the time the header names, never more than one day, instead of following the backoff. The change rewrites the lines the retry decision is bound to but keeps what the decision says, so each recipe binds the decision again to its new lines, as [Try it in one repository](../start/try-it-in-one-repository.md#confirm-a-decision-after-a-change) shows.

## Recipes

They are ordered by how much each one sets up, from no agent at all to an agent that agent-notebook has no setup for.

- [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md): git alone, with no agent. A push that changes code under a decision is refused until whoever pushes has answered for the decision.
- [Give an agent every rule word for word](give-an-agent-every-rule-word-for-word.md): [Claude Code](https://code.claude.com/docs/en/overview) and its own rule files. Claude Code loads the whole signing rule when the agent opens the code it covers.
- [Resume a plan where yesterday's session stopped](resume-a-plan-where-yesterdays-session-stopped.md): [Superpowers](https://github.com/obra/superpowers) on Claude Code. A plan becomes a task, and the next session opens on its next step.
- [Turn your project's principles into rules](turn-your-projects-principles-into-rules.md): [Spec Kit](https://github.com/github/spec-kit) on Claude Code. Each principle of the project becomes a rule that every later session lists, and a pull request that changes code under a decision shows the answer in its diff.
- [Keep a ticket tracker inside your repository](keep-a-ticket-tracker-inside-your-repository.md): [Matt Pocock's skills](https://github.com/mattpocock/skills) on [Codex](https://github.com/openai/codex). A ticket is a task with its triage labels as fields, and a misspelled label is refused when the ticket is written.
- [Clone a branch and pick up its task](clone-a-branch-and-pick-up-its-task.md): [OpenSpec](https://github.com/Fission-AI/OpenSpec) on [Pi](https://github.com/earendil-works/pi). A fresh clone of a branch opens on that branch's task and its last log entry.
- [Start in one agent, finish in another](start-in-one-agent-finish-in-another.md): Claude Code and Codex. A task started in Claude Code continues in Codex on a second clone, with its last log entry.
- [Let a script hand out work](let-a-script-hand-out-work.md): a team's own method on [OpenCode](https://opencode.ai/). A shell loop picks the next task, and the agent opens on it without being told its name.
- [Bring any other agent](bring-any-other-agent.md): [Qwen Code](https://github.com/QwenLM/qwen-code). One hook entry written by hand opens every session on the team's task.
