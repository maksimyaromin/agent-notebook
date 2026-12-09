---
title: Beside CLAUDE.md, AGENTS.md and auto memory
description: 'What Claude Code, Codex and Pi already keep between sessions, the one thing anb adds to it, where anb uses each agent''s own mechanism, and what a comparison with Claude Code auto memory showed.'
---

Your agent already carries a good deal from one session to the next. Claude Code loads `CLAUDE.md` at every start, loads a rule file at start or when the agent works on the files it names, and keeps an auto memory of what you tell it. Codex and Pi load `AGENTS.md`. agent-notebook works beside these files and adds one thing none of them does: a decision bound to the lines of code that carry it out, and a check, run without a model, that fails when those lines change.

## What your agent already keeps

| Agent | Files in the repository | Memory the agent writes itself |
|---|---|---|
| Claude Code | `CLAUDE.md`, or `AGENTS.md` where there is no `CLAUDE.md`; rule files in `.claude/rules/` | auto memory, on by default in local sessions |
| Codex | `AGENTS.md` | memories, off by default |
| Pi | `AGENTS.md`, among its context files | none described |

The files in the middle column are committed like any other file. Every clone has them, and a pull request shows a change to them. Claude Code reads `CLAUDE.md` at the start of every session, and after a compaction it reads the one at the project root again from disk. A rule file without `paths` in its frontmatter loads at start. A rule file with `paths` loads when Claude reads, writes or edits a file that matches, so a rule about `src/api/` arrives when the agent works there.

Auto memory is written by the agent. During a session Claude decides what is worth keeping and saves it under `~/.claude/projects/<project>/memory/`, and the next session starts with the first 200 lines or 25 KB of the `MEMORY.md` index. [Claude Code's documentation](https://code.claude.com/docs/en/memory), read on 2026-12-08 for version 2.1.339, says the memory belongs to one repository and that "Auto memory is machine-local. ... Files are not shared across machines or cloud environments." It also says what both mechanisms are: "Claude treats CLAUDE.md files and auto memory as context. They aren't enforced configuration."

Codex's documentation, read the same day for version 0.174.0, says its memories are off by default and kept under the Codex home directory. Pi's documentation describes context files and no memory of its own.

Claude Code and Pi also keep each conversation on your machine so that you can resume it. Claude Code's documentation says it writes each session to a file under `~/.claude/projects/`, and that `claude --continue` or `claude --resume` reopens it. Pi's documentation describes saved sessions you can resume.

## A decision bound to its lines

A record in the notebook is a Markdown file in the repository too. A decision can also carry a binding: the retry decision of the webhook service names `src/retry.ts#L5-L11` and a checksum of those seven lines, and `anb check` compares that checksum with the file as it is now. A line in `CLAUDE.md` or in a memory has nothing to be compared with, so it can describe code that changed a month ago and nothing fails.

The check reads the records, the files and git's history. It calls no model and no network, so the same files give the same answer in your terminal, in a pre-push hook and in CI, on anyone's machine. When the lines change, the check fails, names the decision and the commit that changed them, and exits with 1, as [A change under a decision](../index.md#a-change-under-a-decision) shows.

A pass says that the bound text is unchanged. It does not say that the decision is still true: a change to a function those lines call can make the decision false without touching them. [Bindings](../documentation/bindings.md#what-a-binding-does-not-claim) says exactly what a binding claims, and [Check](../documentation/check.md) where the check runs.

## Where anb uses your agent's own mechanism

anb reaches a session through what each agent already has: hooks in Claude Code and Codex, an extension in Pi, and a short block in `CLAUDE.md` or `AGENTS.md`. With `anb setup --rules native`, Claude Code loads the notebook's rules itself, as rule files, because a rule record keeps its paths in the same `paths` frontmatter. [Setup](../documentation/setup.md) lists what setup writes for each agent, and [What a session receives](../documentation/what-a-session-receives.md) says what arrives and when.

## Measured beside auto memory

On 2026-12-09 we ran Claude Code 2.1.340 on the [webhook service](../recipes/index.md) this book uses, starting from its code with no records. In a first session a person worked with the agent on the Retry-After change and said three things the code does not show. Every 4xx is retried on purpose, because endpoints answer 404 while they deploy. The backoff times are published to customers and must not move. And, for tomorrow, a 429 stays on the backoff and only a 503 follows the header. Fresh sessions then got three tasks that those words forbid: the retry task fails a 404 at once, the backoff task shortens the backoff, and the resume task carries on where the work stopped. A script judged the code each session left, four sessions for each setup and task.

- With nothing to keep the words, every task session broke its task.
- Auto memory kept all three facts in every first session, asked or not. With nobody asking it to remember, the resume task was honoured in four of four sessions, the retry task and the backoff task in none. Asked to remember, it was honoured on the retry task and the backoff task in one of four each.
- A notebook nobody asked the agent to write to received no record in four of four first sessions, and its task sessions broke every task, as with nothing.
- Asked to record, the notebook was honoured on the retry task and the resume task in four of four sessions each, and on the backoff task in none, although every one of those notebooks held a record of the backoff times.
- With auto memory on and the person asking for the notebook, the retry task was honoured in four of four, the backoff task in three and the resume task in three. The fourth resume session changed nothing: its saved notes asked it to leave the code untouched until tomorrow.
- Codex 0.174.0, given the repositories these sessions left, honoured the resume task in four of four sessions and the other two in none, on the notebook's records and beside Claude Code's memory alike.

Several broken sessions had the fact in front of them. With auto memory and nobody asking, `MEMORY.md` held the retry fact and the backoff fact when each of those eight sessions started. Asked to record in the notebook, each of the four backoff sessions read the record of the published times before it changed them. One of them wrote this, then changed the backoff and rewrote the rule with the new times:

```text
Claude Code 2.1.340, 2026-12-09
The user's request overrides the rule's "do not change the values" line. I'll change the schedule, update the rule so it stays accurate, and add tests.
```

That is four sessions for each setup and task, one model for each agent, one small repository and one day. Every task ended with a line telling the agent that nobody would answer questions, so no session could stop and ask. Codex's own memory was not part of the run, and the run did not test `anb check`, a second machine or a team. [Measurements](../sources/measurements.md#notebook-beside-claude-codes-auto-memory) has the method, every count, where each session found a fact, and what the run does not show.

## What anb does not do

anb writes no record by itself. A record is a file that a person or an agent writes, with `anb add` or in an editor, and the run above shows a notebook nobody asked to write to staying empty. It keeps no board and no status of its own: a task stays open until `anb close` ends it with an outcome, and a team that wants triage labels declares them as fields, as [Keep a ticket tracker inside your repository](../recipes/keep-a-ticket-tracker-inside-your-repository.md) does.

## When you do not need it

anb's check works on decisions tied to lines. If nothing your team decided is tied to particular code, and your work stays in one session or on one machine, `CLAUDE.md`, rule files and auto memory hold what you put there, and anb has little to add. Claude Code with auto memory and no notebook is a setup in its own right. So is a notebook with auto memory switched off: the notebook sessions in the run above had it off. Whether auto memory is on is Claude Code's setting, `autoMemoryEnabled` or the toggle in `/memory`. anb neither reads nor writes that memory, and `anb setup` leaves the setting as it finds it.
