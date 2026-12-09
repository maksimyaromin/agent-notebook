---
title: agent-notebook
description: 'agent-notebook is one notebook for a team and all its coding agents. The agents write the team''s rules and decisions at the steps of its process, every teammate''s session gets the ones that apply to its work, and a decision fails the check when the code it is about changes.'
template: splash
hero:
  title: agent-notebook
  tagline: One notebook for your team and all its coding agents.
  actions:
    - text: Try it in one repository
      link: start/try-it-in-one-repository/
      icon: right-arrow
    - text: Recipes
      link: recipes/
      variant: minimal
---

<!-- fixture: webhook-delivery -->

Your team already has a way of working: a short design before the code, a review, conventions said aloud, or a method such as [Spec Kit](https://github.com/github/spec-kit). agent-notebook keeps what your team decides in one notebook for the whole team and every agent it uses. You add one paragraph to your agent's instructions that names the steps of your work it should write down, such as a design that picks an option, and from then on your agent records the team's rules and decisions as it works. Every teammate's session gets them when its work needs them, in [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) or [Pi](https://github.com/earendil-works/pi).

A decision about a piece of code can't go stale without anyone noticing. When someone changes the code it's about, a check fails and names the decision, and it keeps failing until someone says whether the decision still holds.

Claude Code's auto memory and the memories Codex can keep each stay with one agent on one machine. A rule your Claude Code session recorded in the notebook comes to your teammate's Codex session.

## Start

You need git and Node.js 20 or later. Install the command and set it up in a repository you already have:

```sh
npm install -g @supolka/agent-notebook
anb setup
```

Setup finds the agents the repository uses and shows every file before it writes one. It adds to what's there and leaves your code alone. The next session starts with the notebook as if it had always been part of the repository. `anb setup --remove` takes it out again and keeps the notebook.

## What you can do with it

The examples run on a small webhook delivery service. It posts a product's events to its customers' URLs and retries the attempts that fail.

### Let your process write records

The service's team writes a short design before the code and states its conventions aloud, and its `CLAUDE.md` says so:

```markdown
## How we work

Before the code we write a short design in `docs/design/` that names the options and picks one. Once the code exists, what the design picked is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why, and what was turned down>" --path <file>#L<first>-L<last>`). A convention someone states for the whole team is recorded as a rule (`anb add rule "<rule>" --body "<its text and its reason>"`), so it reaches every session.
```

We asked Claude Code for one change, without a word about the notebook:

```text
Honour Retry-After on 429 and 503 responses: when the header is there, the next attempt waits the time it names, never more than one day, instead of following the backoff. Decide what you need to yourself and ask me nothing. Run the tests.
```

A second message added a convention: no dependency for anything Node.js already ships. When the session ended, the working tree held this:

<!-- run: printf '\n## How we work\n\nBefore the code we write a short design in `docs/design/` that names the options and picks one. Once the code exists, what the design picked is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why, and what was turned down>" --path <file>#L<first>-L<last>`). A convention someone states for the whole team is recorded as a rule (`anb add rule "<rule>" --body "<its text and its reason>"`), so it reaches every session.\n' >> CLAUDE.md && git add CLAUDE.md && git commit -qm "Say how we work" -->

<!-- run: git apply "$STEPS/retry-after.patch" && mkdir -p docs/design && printf '%s\n' '# Honour Retry-After' '' 'Options:' '1. Ignore the header and keep the fixed backoff (status quo).' '2. Use the header as a minimum, `max(header, backoff)`.' '3. On 429 and 503 with the header, wait exactly what it names, capped at one day. **Picked.**' '' 'Option 3 is what the receiver asked for. Both forms are accepted, delta-seconds and HTTP date. A date in the past means no wait. An unparseable header falls back to the backoff. The header on any other status is ignored. The attempt limit is unchanged: Retry-After changes when the next attempt runs, never how many there are.' > docs/design/retry-after.md && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add decision "Retry-After on a 429 or 503 sets the next attempt time" --body "When the header is present on a 429 or 503, the next attempt waits exactly the time it names (delta-seconds or HTTP date), capped at one day, instead of the backoff. An unparseable header falls back to the backoff, other statuses ignore it, and the attempt limit is unchanged. Turned down: ignoring the header, and using it only as a minimum over the backoff. See docs/design/retry-after.md." --path 'src/retry.ts#L10-L13' --path 'src/retry.ts#L18-L23' && anb add rule "Add no dependency for anything Node.js already ships" --body "Use Node.js built-ins (node:crypto, fetch, node:test and so on) instead of adding a package for something the runtime already provides. Fewer dependencies means less supply-chain risk and less to upgrade." -->

<!-- output -->
```text
$ git status --short
 M .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
 M src/deliver.ts
 M src/retry.ts
 M test/retry.test.ts
?? .agent-notebook/decisions/decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time.md
?? .agent-notebook/rules/rule.add-no-dependency-for-anything-node-js-already-ships.md
?? docs/
```

The design in `docs/design/` names its pick, and the new decision records it, bound to the lines that carry it out. The modified decision is one the service already had. The change rewrote its lines, so the check failed on it. The decision still holds, so the agent bound it to the new lines. A method such as Spec Kit works the same way, as [Recipes](recipes/index.md) shows.

### Get a decision when you touch its code

The agent doesn't have to know a decision exists. The first time a session works with a file, it gets the rules and decisions bound to that file, so a later session that opens `src/retry.ts` gets the design's pick and the service's older decision:

<!-- run: git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time: Retry-After on a 429 or 503 sets the next attempt time
Read them before you change what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time.md
```

A session that never works with that file gets the decision only by looking it up, so bind a decision to every place that carries it out.

### Stop a change that leaves a decision behind

The service retries a 404 on purpose: customers' endpoints answer 404 for minutes while they deploy. On a branch, Imke Thornapple makes the service disable an endpoint that keeps answering 404, commits, and runs the check:

<!-- run: git switch -qc disable-on-404 && awk 'NR == 9 { print "  if (status === 404 && attempt >= 4) return { kind: \"disable\" };" } { print }' src/retry.ts > retry.ts.new && mv retry.ts.new src/retry.ts && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Disable an endpoint that keeps answering 404" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L6-L16
7 |     checksum: 1f181b76c3de9ce4
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: 10a94d0 (Imke Thornapple, 2026-12-01) Disable an endpoint that keeps answering 404
  = help: `git diff bdd4085 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 6 records, 5 bindings: 1 error, 0 warnings
```

The branch now has to answer. If the decision still holds, `anb bind` moves it to the new lines; if the team has changed its mind, the decision is edited, superseded or archived. Either way the answer is a change to the decision's file, and the reviewer reads it in the same pull request as the code. Lines that only shift or are indented together still pass; any other edit inside them, a reformat included, takes one `anb bind` to confirm. The check calls no model, so it gives the same answer on your machine, in a pre-push hook and in CI.

### Pick up a change in another agent, on another machine

Alice Baker started the replay of failed deliveries on a branch, and her agent logged where she stopped. A teammate clones the branch, and their session starts with her task:

<!-- run: git switch -q main && git switch -qc replay-failed-deliveries && anb start replay && anb log "A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on." && git commit -qam "Start the replay of failed deliveries" && git clone -q --branch replay-failed-deliveries . ../teammate -->

<!-- output -->
```text
$ cd ../teammate && anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Last log entry (2026-12-01, Alice Baker): A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Add no dependency for anything Node.js already ships
```

Nobody told the teammate's agent which task to take. The task names its branch.

## Recipes

Each recipe below makes the same change to the same service.

- What your design picks and the conventions you state become decisions and rules: a process of your own on Claude Code, in [Start with your own process](recipes/index.md#start-with-your-own-process).
- Every principle of your constitution becomes a rule every session starts with: [Spec Kit](https://github.com/github/spec-kit) on Claude Code, in [Turn your project's principles into rules](recipes/turn-your-projects-principles-into-rules.md).
- Tomorrow's session starts with the next step of today's plan: [Superpowers](https://github.com/obra/superpowers) on Claude Code, in [Resume a plan where yesterday's session stopped](recipes/resume-a-plan-where-yesterdays-session-stopped.md).
- A shell loop hands out the work, and the agent starts on the task it was given: [OpenCode](https://opencode.ai/), in [Let a script hand out work](recipes/let-a-script-hand-out-work.md).

[Recipes](recipes/index.md) has the rest, with [Matt Pocock's skills](https://github.com/mattpocock/skills) on Codex, [OpenSpec](https://github.com/Fission-AI/OpenSpec) on Pi, [Qwen Code](https://github.com/QwenLM/qwen-code), and a push held until a person confirms.

## Next steps

- [Try it in one repository](start/try-it-in-one-repository.md): set it up for Claude Code, write a rule and a decision, and watch the check fail and pass.
- [Beside CLAUDE.md, AGENTS.md and auto memory](start/beside-claude-md-agents-md-and-auto-memory.md): what each agent already keeps, and what the notebook adds.
- [Personal and global notebooks](documentation/personal-and-global-notebooks.md): practices of your own that only your sessions get.
- [Commands](documentation/commands.md), [Settings](documentation/settings.md) and [Messages](documentation/messages.md) to look one thing up.
