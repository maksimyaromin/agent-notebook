---
title: Turn your project's principles into rules
description: 'If your team plans with Spec Kit, every principle of the constitution becomes a rule each teammate''s session starts with, and what a plan decides comes back to whoever opens its code.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview) with [Spec Kit](https://github.com/github/spec-kit), set up with `anb setup --agent claude-code --ci github`.

If your team plans with [Spec Kit](https://github.com/github/spec-kit), two sentences in `CLAUDE.md` turn your project's principles into rules that every teammate's session starts with. What a plan decides is recorded with the code that carries it out, and it comes back to whoever opens that code next, in Claude Code or in Codex. If you don't use Spec Kit, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Set it up

With `anb` installed, run setup and commit what it writes:

<!-- output -->
```text
$ anb setup --agent claude-code --ci github
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
```

<!-- run: git add --all && git commit -qm "Set up agent-notebook" -->

In a `CLAUDE.md` you already keep, setup adds its block after your text and leaves the rest alone. The job runs `anb check` on every pull request.

## Tell your agent what to record

Spec Kit keeps your project's principles in its constitution, `.specify/memory/constitution.md`, and calls each principle an article. Paste this into `CLAUDE.md`, under the block setup wrote:

```markdown
## Spec Kit and agent-notebook

Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`).
```

## Bring in the constitution you have

Your constitution was probably written before the notebook existed. Ask once:

```text
Our constitution was written before we set up the notebook. Bring the notebook up to date with it.
```

<!-- run: anb add rule 'Every Behaviour Has a Test' --body 'Every behaviour MUST be covered by at least one automated test, and the whole suite MUST run with `node --test`. A change that adds or alters behaviour MUST add or update its tests in the same change. No behaviour is considered done while its test is missing or failing. (Constitution Principle I, NON-NEGOTIABLE.) Delivery, signing and retries fail silently in production; tests are the only evidence that they work.' && anb add rule 'No Dependencies Beyond Node.js' --body 'The project MUST use only the Node.js runtime and its built-in modules (for example `node:crypto`, `node:http`, `node:test`, `node:assert`). Third-party packages MUST NOT be added to runtime or test code. Tooling that is not a package dependency is out of scope. (Constitution Principle II.) This keeps the surface small and trusted for code that handles signing secrets.' && git add --all && git commit -qm "Bring the notebook up to date with the constitution" -->

When we sent that, Claude Code wrote the first two principles as rules. It left the third alone, because the notebook already held it as a rule about signing, and it wrote nothing for the constitution's other sections, saying it had read "article" as the principles. A rule that names no file is listed at the start of every session, so this is what the next one starts with:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every Behaviour Has a Test
  No Dependencies Beyond Node.js
```

Start a fresh session to see it, or run `anb context` at a terminal. A principle you add later with `/speckit-constitution` becomes a rule the same way.

## Implement a plan, and its decision comes back

Go through `/speckit-plan` to `/speckit-implement` as you always do. Once the code exists, Claude Code records what the plan picked as a decision bound to the lines that carry it out. The first time a later session works with that file, its hook prints the decisions bound to it into the session:

<!-- run: git switch -qc retry-after && git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add decision "Retry-After is honoured only on 429 and 503, and never for more than one day" --path 'src/retry.ts#L10-L13' --body "Only 429 and 503 carry a Retry-After that means wait. The wait is capped at one day, so an endpoint that asks for a week still gets its next attempt tomorrow." && git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more: Retry-After is honoured only on 429 and 503, and never for more than one day
Read them before you change what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more.md
```

The second decision is the plan's. A teammate who later asks their agent to honour `Retry-After` on another status gets it the first time the agent opens `src/retry.ts`, before the agent changes a line. When a change does rewrite those lines, `anb check` fails until someone confirms the decision with `anb bind` or edits it, and the reviewer reads that change to the decision's file beside the code, as [Reviewing a change](../daily-work/reviewing-a-change.md) and [When a check fails](../daily-work/when-a-check-fails.md) show.

## Make it yours

If your principles live in `CONTRIBUTING.md` or under `docs/`, put that path in place of `.specify/memory/constitution.md`. To keep a task for each feature, so that a session starts with the feature in progress, add:

```markdown
A feature is a task that links its directory under `specs/` (`anb add task "<feature>" --link specs/<directory>/`), made current with `anb start` when the feature is created. When the feature is implemented, the task is closed with `anb close --outcome`.
```

## What your teammates get

A teammate on Claude Code gets the rules and decisions with your commit and needs only `anb` on their machine. For a teammate on [Codex](https://github.com/openai/codex), one of you runs this once and commits it:

<!-- output -->
```text
$ anb setup --agent codex
       Found .github/workflows/agent-notebook.yml
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
   Unchanged .github/workflows/agent-notebook.yml
```

The teammate reviews the project's hooks in Codex once. From then on their session starts with the same rules and gets the same decisions with `src/retry.ts`. Codex reads [`AGENTS.md`](https://agents.md/), so if they run Spec Kit's commands too, paste the two sentences there as well.

## When we ran it

With the task sentences above in its paragraph, Claude Code wrote the principles as rules while it ran `/speckit-constitution` and recorded the plan's decision once the code existed. Claude Code had put the header's parser in a file of its own and bound no decision to it, so a teammate's Codex, which read that file and changed only its test, got no decision. Bind a decision to every place that carries it out. The runs are on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md) helps you choose the lines, and [Recipes](index.md) lists the others.
