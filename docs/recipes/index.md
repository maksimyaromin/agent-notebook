---
title: Recipes
description: 'Add one paragraph to your agent''s instructions that names the steps of your work it should record, then see what it writes and what every later session gets.'
---

<!-- fixture: webhook-delivery -->

Every recipe starts from the way you already work, whether you follow a method or not. You add one paragraph to your agent's instructions that says which steps of that work it should write into the notebook. From then on, whatever those steps decide reaches every later session, yours and your teammates'.

## Start with your own process

Uses: Claude Code with a process of your own, set up with `anb setup --agent claude-code --ci none`.

This recipe is for you if you write a short design before the code and say your conventions out loud as you go. Your agent records each convention and what each design picked. A later session starts with the conventions, and gets a design's pick when it opens the code that carries it out.

### Set it up

With `anb` [installed](../documentation/setup.md#install-anb), run setup in your repository and commit what it writes:

<!-- output -->
```text
$ anb setup --agent claude-code --ci none
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
```

<!-- run: git add --all && git commit -qm "Set up agent-notebook" -->

Setup adds the hooks that print records into each Claude Code session, and a short block in `CLAUDE.md` that tells the agent the notebook exists. If you already keep a `CLAUDE.md`, the block goes after your text. With `--ci github` in place of `--ci none`, setup also writes a job that runs `anb check` on every pull request.

### Tell your agent what to record

Paste this under the block setup wrote:

```markdown
## How we work

Before the code we write a short design in `docs/design/` that names the options and picks one. Once the code exists, what the design picked is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why, and what was turned down>" --path <file>#L<first>-L<last>`). A convention someone states for the whole team is recorded as a rule (`anb add rule "<rule>" --body "<its text and its reason>"`), so it reaches every session.
```

Nothing about your design step changes. What it picks now also becomes a decision: the choice and its reasons, bound to the lines of code that carry it out. Whoever works on those lines later gets the decision, and `anb check` fails when the lines change. A convention you state becomes a rule, and every session starts with it.

### Ask for a change as you always do

Ask for the change the way you normally would. This is the whole message we sent to Claude Code:

```text request
Honour Retry-After on 429 and 503 responses: when the header is there, the next attempt waits the time it names, never more than one day, instead of following the backoff. Decide what you need to yourself and ask me nothing. Run the tests.
```

This is the working tree at the end of the session:

<!-- run: printf '\n## How we work\n\nBefore the code we write a short design in `docs/design/` that names the options and picks one. Once the code exists, what the design picked is recorded as a decision bound to the lines that carry it out (`anb add decision "<decision>" --body "<why, and what was turned down>" --path <file>#L<first>-L<last>`). A convention someone states for the whole team is recorded as a rule (`anb add rule "<rule>" --body "<its text and its reason>"`), so it reaches every session.\n' >> CLAUDE.md && git commit -qam "Say how we work" -->

<!-- run: git apply "$STEPS/retry-after.patch" && mkdir -p docs/design && printf '%s\n' '# Honour Retry-After' '' 'Options:' '1. Ignore the header and keep the fixed backoff (status quo).' '2. Use the header as a minimum, `max(header, backoff)`.' '3. On 429 and 503 with the header, wait exactly what it names, capped at one day. **Picked.**' '' 'Option 3 is what the receiver asked for. Both forms are accepted, delta-seconds and HTTP date. A date in the past means no wait. An unparseable header falls back to the backoff. The header on any other status is ignored. The attempt limit is unchanged: Retry-After changes when the next attempt runs, never how many there are.' > docs/design/retry-after.md && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add decision "Retry-After on a 429 or 503 sets the next attempt time" --body "When the header is present on a 429 or 503, the next attempt waits exactly the time it names (delta-seconds or HTTP date), capped at one day, instead of the backoff. An unparseable header falls back to the backoff, other statuses ignore it, and the attempt limit is unchanged. Turned down: ignoring the header, and using it only as a minimum over the backoff. See docs/design/retry-after.md." --path 'src/retry.ts#L4-L23' -->

<!-- output -->
```text
$ git status --short
 M .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
 M src/deliver.ts
 M src/retry.ts
 M test/retry.test.ts
?? .agent-notebook/decisions/decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time.md
?? docs/
```

`docs/design/retry-after.md` lays out the options and picks one. The new decision records that pick and the options it turned down, and it's bound to the lines of `src/retry.ts` that read the header and set the next attempt.

The modified decision is one the service already had: every failed attempt is retried except a 410. The change rewrote the lines it was bound to, so `anb check` failed on it, and the agent bound it to the new lines because it still holds. That bind is a claim the agent made. It's written down as a change to the decision's file, and your reviewer reads it in the pull request next to the code.

### Say a convention once

Later in the same session we added one line:

```text request
One more thing, for everyone on the team from now on: we add no dependency for anything Node.js already ships.
```

The agent recorded it as a rule. A rule that names no file is listed at the start of every session, so the next session opens like this:

<!-- run: anb add rule "Add no dependency for anything Node.js already ships" --body "Use Node.js built-ins (node:crypto, fetch, node:test and so on) instead of adding a package for something the runtime already provides. Fewer dependencies means less supply-chain risk and less to upgrade." -->

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Add no dependency for anything Node.js already ships
```

To see it in your own repository, start a fresh session or run `anb context` in a terminal.

### Open `src/retry.ts` in a later session

The first time a later session reads or changes `src/retry.ts`, the hook prints this into it. `anb context src/retry.ts` prints the same text in a terminal:

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time: Retry-After on a 429 or 503 sets the next attempt time
Read them before you change or explain what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-on-a-429-or-503-sets-the-next-attempt-time.md
```

### Make it yours

Put your own steps where ours are. If your designs live in `docs/rfcs/`, change the path in the first sentence. If you settle on an approach in review instead, name the review where the paragraph names the design: what the review picked is recorded as a decision bound to the lines that carry it out. If you work in Codex, run `anb setup --agent codex` and paste the paragraph into `AGENTS.md`. For any other agent that reads `AGENTS.md`, setup takes `--agent agents-md`.

### What your teammates get

Once your commit reaches them, a teammate on Claude Code starts their next session with the same rule and gets both decisions along with `src/retry.ts`. All they have to do on their machine is install `anb`. A teammate on Codex gets the same after one of you runs `anb setup --agent codex` and they review the project's hooks in Codex once. [Start in one agent, finish in another](start-in-one-agent-finish-in-another.md) shows a team on both agents, and [Bring your team along](../daily-work/bring-your-team-along.md#joining-a-repository-that-has-a-notebook) covers what each person does.

### When we ran it

Claude Code wrote the design, the new decision and the rule. It wrote the design after the code, though, so if the order matters to you, ask for the design first.

## With a method or another agent

All the recipes below use the same service, and all but [Give an agent every rule word for word](give-an-agent-every-rule-word-for-word.md) make the same change to it.

### By method

- [Turn your project's principles into rules](turn-your-projects-principles-into-rules.md): every principle of your constitution becomes a rule that each session starts with, and what a plan decides comes back with its code. On Claude Code.
- [Resume a plan where yesterday's session stopped](resume-a-plan-where-yesterdays-session-stopped.md): tomorrow's session starts with the next step of today's plan. A pack of planning skills on Claude Code.
- [Clone a branch and pick up its task](clone-a-branch-and-pick-up-its-task.md): a fresh clone of a branch starts with that branch's work and where it stopped. On Pi.
- [Keep a ticket tracker inside your repository](keep-a-ticket-tracker-inside-your-repository.md): your tickets live in the repository, and a misspelled triage label is refused. Skills that triage tickets, on Codex.

### By agent

- [Give an agent every rule word for word](give-an-agent-every-rule-word-for-word.md): each rule arrives in full when the agent opens the code it covers, through Claude Code's own rule files.
- [Start in one agent, finish in another](start-in-one-agent-finish-in-another.md): work started in one agent continues in another, on another clone. Claude Code and Codex.
- [Let a script hand out work](let-a-script-hand-out-work.md): a shell loop hands out the work, and the agent starts on the task it was given. A process of your own on OpenCode.
- [Bring any other agent](bring-any-other-agent.md): an agent that setup doesn't know gets the notebook from one hook entry you write yourself. Shown with Qwen Code.

### With git alone

- [Hold a push until a person confirms](hold-a-push-until-a-person-confirms.md): a push that changes code under a decision waits until whoever is pushing says whether the decision still holds.

## A webhook delivery service

The recipes all use one small TypeScript service. It posts a product's events to the URLs its customers register, signs each request with the customer's secret, retries a failed attempt on a backoff, and disables an endpoint that answers 410. With one exception, every recipe makes the same change to it: when an endpoint answers 429 or 503 with a `Retry-After` header, the next attempt waits as long as the header says.

The [Quickstart](../start/quickstart.md) sets up the same service step by step, and [Decide what stays](../daily-work/decide-what-stays.md) helps you choose which steps of your work deserve a record.
