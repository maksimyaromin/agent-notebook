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

A team that works with coding agents decides things all day, in plans, in reviews and in the sessions themselves. agent-notebook is one notebook for what it decides, shared by everyone on the team and every agent they use. What one session decided comes to the next one when its work needs it, whoever runs it, in [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) or [Pi](https://github.com/earendil-works/pi). Your agent writes the notebook as it works, at the steps you named for it once, such as a plan that picks a design.

A decision about a piece of code can't go stale without anyone noticing. When someone changes the code it's about, a check fails and names the decision, and it keeps failing until someone says whether the decision still holds.

Claude Code keeps an auto memory of what you tell it, and Codex can keep memories of its own. Each of those belongs to one agent and stays on one machine. A rule your Claude Code session recorded in the notebook comes to your teammate's Codex session.

## Start

You need git and Node.js 20 or later. Install the command and set it up in a repository you already have:

```sh
npm install -g @supolka/agent-notebook
anb setup
```

Setup finds the agents the repository uses and shows every file before it writes one. It adds to what's there and leaves your code alone. The next session starts with the notebook as if it had always been part of the repository. `anb setup --remove` takes it out again and keeps the notebook.

## What you can do with it

The examples run on a small webhook delivery service. It posts a product's events to its customers' URLs and retries the attempts that fail.

### Stop a change that leaves a decision behind

The service retries a 404 on purpose: customers' endpoints answer 404 for minutes while they deploy. The team recorded that as a decision bound to the lines that make the choice. Imke Thornapple wasn't there when they decided it. On a branch, she makes the service disable an endpoint that keeps answering 404, commits, and runs the check:

<!-- run: git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add rule "Every behaviour has a test run by node --test" --body "A change to what the service does comes with a test beside the code, and node --test runs every test." && anb add rule "No dependencies beyond Node.js" --body "The service uses only Node.js and its standard library, so nothing it runs comes from a package registry." && anb add decision "Retry-After is honoured only on 429 and 503, and never for more than one day" --path 'src/retry.ts#L10-L13' --body "Only 429 and 503 carry a Retry-After that means wait. The wait is capped at one day, so an endpoint that asks for a week still gets its next attempt tomorrow." && git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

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
  = note: src/retry.ts changed in 1 commit since the decision was written: 0fe81a5 (Imke Thornapple, 2026-12-01) Disable an endpoint that keeps answering 404
  = help: `git diff 4bbdcf5 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 7 records, 4 bindings: 1 error, 0 warnings
```

The branch now has to answer. If the decision still holds, `anb bind` moves it to the new lines; if the team has changed its mind, the decision is edited, superseded or archived. Either way the answer is a change to the decision's file, and the reviewer reads it in the same pull request as the code. Lines that only shift or are indented together still pass; any other edit inside them, a reformat included, takes one `anb bind` to confirm. The check calls no model, so it gives the same answer on your machine, in a pre-push hook and in CI.

### Get a decision when you touch its code

The agent doesn't have to know the decision exists. The first time in a session it works with a file, the session gets the rules and decisions bound to that file. For `src/retry.ts` that's two decisions:

<!-- run: git switch -q main -->

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more: Retry-After is honoured only on 429 and 503, and never for more than one day
Read them before you change what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more.md
```

A decision comes with its file, so a session that never works with that file gets it only by looking it up. That's why it pays to bind a decision to every place that carries it out.

### Let your process write the notebook

Nobody typed the second decision above. The service's team plans with [Spec Kit](https://github.com/github/spec-kit), and its `CLAUDE.md` tells Claude Code which of Spec Kit's results to record:

```markdown
Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`).
```

When we ran Spec Kit's commands with that paragraph, Claude Code wrote the constitution's principles as rules while it ran `/speckit-constitution`, and recorded the Retry-After decision once it had written the code. [Measurements](sources/measurements.md#runs-on-a-webhook-service) has the recorded runs. A rule that covers the whole repository is listed at the start of every session, so every teammate's session now starts like this:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every behaviour has a test run by node --test
  No dependencies beyond Node.js
```

[Your own process](recipes/index.md#start-with-your-own-process) works the same way: name the step, such as a review that turns an approach down, and the record it becomes.

### Pick up a change in another agent, on another machine

Alice Baker started the replay of failed deliveries on a branch, and her agent logged where she stopped. A teammate clones the branch, and their session opens on her task:

<!-- run: git switch -q main && git switch -qc replay-failed-deliveries && anb start replay && anb log "A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on." && git commit -qam "Start the replay of failed deliveries" && git clone -q --branch replay-failed-deliveries . ../teammate -->

<!-- output -->
```text
$ cd ../teammate && anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Last log entry (2026-12-01, Alice Baker): A replay sends the stored body as it is, so the signature still holds. Next: decide whether it keeps the webhook-id that receivers deduplicate on.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every behaviour has a test run by node --test
  No dependencies beyond Node.js
```

Nobody told the teammate's agent which task to take. The task names its branch.

## Recipes by method and agent

Each recipe runs the same service with a method and an agent you may already use.

- Every principle of your project becomes a rule: [Spec Kit](https://github.com/github/spec-kit) on Claude Code, in [Turn your project's principles into rules](recipes/turn-your-projects-principles-into-rules.md).
- Tomorrow's session opens on the next step of today's plan: [Superpowers](https://github.com/obra/superpowers) on Claude Code, in [Resume a plan where yesterday's session stopped](recipes/resume-a-plan-where-yesterdays-session-stopped.md).
- Your tickets are tasks in the repository, and a misspelled triage label is refused: [Matt Pocock's skills](https://github.com/mattpocock/skills) on Codex, in [Keep a ticket tracker inside your repository](recipes/keep-a-ticket-tracker-inside-your-repository.md).
- A shell loop hands out the work, and the agent opens on the next task: a team's own method on [OpenCode](https://opencode.ai/), in [Let a script hand out work](recipes/let-a-script-hand-out-work.md).

[Recipes](recipes/index.md) has the rest, with [OpenSpec](https://github.com/Fission-AI/OpenSpec) on Pi, [Qwen Code](https://github.com/QwenLM/qwen-code), and a push held until a person confirms.

## Next steps

- [Try it in one repository](start/try-it-in-one-repository.md): set it up for Claude Code, write a rule and a decision, and watch the check fail and pass.
- [Beside CLAUDE.md, AGENTS.md and auto memory](start/beside-claude-md-agents-md-and-auto-memory.md): what each agent already keeps, and what the notebook adds.
- [Personal and global notebooks](documentation/personal-and-global-notebooks.md): practices of your own that only your sessions get.
- [Commands](documentation/commands.md), [Settings](documentation/settings.md) and [Messages](documentation/messages.md) to look one thing up.
