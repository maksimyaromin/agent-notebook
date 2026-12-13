---
title: agent-notebook
description: 'agent-notebook is a notebook in your repository that your coding agents keep. They write down the rules and decisions you make as you work, every session gets the ones that apply to it, and a check fails when code changes under a decision.'
hero:
  title: agent-notebook
  tagline: One notebook for your team and all its coding agents.
  actions:
    - text: Quickstart
      link: start/quickstart/
    - text: Recipes
      link: recipes/
      variant: minimal
---

<!-- fixture: webhook-delivery -->

You already have a way of working with your agent: maybe a short design before the code, a review after it, a few conventions you keep repeating. agent-notebook keeps what you decide along the way in one notebook in your repository, for everyone who works there and every agent they use.

Your agent does the writing. You tell it once which steps of your work are worth recording, in a paragraph in `CLAUDE.md` or `AGENTS.md`: something like "when a design picks an option, record it as a decision". From then on it writes down the rules and decisions as you make them, and every later session gets the ones its work needs, yours or a teammate's, in any coding agent.

A decision about a piece of code can be bound to the lines that carry it out. When someone changes those lines, `anb check` fails and names the decision, and it keeps failing until someone says whether the decision still holds.

Claude Code's auto memory and the memories Codex can keep each stay with one agent on one machine. The notebook is in the repository, so a rule your Claude Code session recorded reaches a Codex session too, yours on another machine or a teammate's.

## Get started

You need git and Node.js 20 or later. Install the command, then run setup in a repository you already have:

```sh
npm install -g @supolka/agent-notebook
anb setup
```

Setup looks at which agents the repository already uses and shows you every file before it writes one. For the agents it knows, it installs a hook that prints the records into each session. For an agent that only reads `AGENTS.md`, it adds a few lines there that tell the agent to run `anb context` itself. It adds to the files you have and leaves your code alone, and the next session you start already has the notebook. `anb setup --remove` takes the setup out again and leaves your records where they are.

## What you can do

The examples below come from a small webhook delivery service. It posts a product's events to its customers' URLs and retries the attempts that fail.

### Record decisions as you work

The team behind the service writes a short design before any code and agrees on conventions as it goes. Its `CLAUDE.md` tells the agent what to do with both:

```markdown
## How we work

Before the code we write a short design in `docs/design/` that names the options and picks one. Once the code exists, what the design picked is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why, and what was turned down>" --path <file>#L<first>-L<last>`). A convention someone states for the whole team is recorded as a rule (`anb add rule "<rule>" --body "<its text and its reason>"`), so it reaches every session.
```

We asked Claude Code for one change:

```text request
Honour Retry-After on 429 and 503 responses: when the header is there, the next attempt waits the time it names, never more than one day, instead of following the backoff. Decide what you need to yourself and ask me nothing. Run the tests.
```

In a second message we added a convention: no dependency for anything Node.js already ships. This is the working tree at the end of the session:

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

The design in `docs/design/` names what it picked, and the new decision records that pick, bound to the lines that carry it out. The convention became a rule. The modified decision is one the service already had: the change rewrote its lines, the decision still holds, and the agent bound it to the new lines. If you work by a published method or a skill pack, the same paragraph names its steps instead, and the [recipes](#recipes) show how.

### Get a decision when you work on its code

The agent doesn't have to know a decision exists. The first time a session works with a file, it gets the rules and decisions bound to that file, so any later session that opens `src/retry.ts` gets both decisions about the retry:

<!-- run: git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time: Retry-After on a 429 or 503 sets the next attempt time
Read them before you change or explain what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time.md
```

A session that never touches the file won't see the decision unless it looks it up, so bind a decision to every place that carries it out.

### Review a decision when its code changes

The service retries a 404 on purpose, because customers' endpoints answer 404 for minutes while they deploy. On a branch, Imke Thornapple makes the service disable an endpoint that keeps answering 404, commits, and runs the check:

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
  = note: src/retry.ts changed in 1 commit since the decision was written: 0893623 (Imke Thornapple, 2026-12-01) Disable an endpoint that keeps answering 404
  = help: `git diff 6e2b9fd HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 6 records, 5 bindings: 1 error, 0 warnings
```

If the decision still holds, `anb bind` moves it to the new lines. If it doesn't, you edit it, supersede it or archive it. Either way the answer is a change to the decision's file, so the reviewer reads it in the same pull request as the code.

Lines that only shift or are indented together still pass. Any other edit inside them, even a reformat, takes one `anb bind` to confirm. The check calls no model, so it gives the same answer on your machine, in a pre-push hook and in CI.

### Pick up work in another agent or on another machine

Work in progress is a record too: a task, with a log of where it stands. Alice Baker started on the replay of failed deliveries on a branch, and her agent logged where she stopped. When a teammate clones the branch, their first session opens with her task:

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

A task remembers the branch it was started on, so a session on that branch opens with it, in whichever agent the teammate uses.

## Recipes

The recipes take the same service and the same change through other setups: a process of your own, a method or a skill pack someone else published, several agents on one change, a script that hands out the work. [Start with your own process](recipes/index.md#start-with-your-own-process) walks through the example above step by step, and [Start in one agent, finish in another](recipes/start-in-one-agent-finish-in-another.md) hands a change from one agent to the next. [Recipes](recipes/index.md) has the full list.

## Next steps

- [Quickstart](start/quickstart.md): set it up for Claude Code, record a rule and a decision, and watch the check fail and pass.
- [Beside CLAUDE.md, AGENTS.md and auto memory](start/beside-claude-md-agents-md-and-auto-memory.md): what each agent already keeps, and what the notebook adds.
- [Personal and global notebooks](documentation/personal-and-global-notebooks.md): practices of your own that only your sessions get.
- [Commands](documentation/commands.md), [Settings](documentation/settings.md) and [Messages](documentation/messages.md), for when you need to look something up.
