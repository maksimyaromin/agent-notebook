---
title: What a session receives
description: 'The three texts anb puts into an agent session, the moment of each, how often a record arrives, how much text fits, and how each agent differs.'
---

A session gets three short texts from anb, each at its own moment. One comes when the session starts. One comes the first time the agent reads or changes a file. One comes when the person sends a message, if the team turns that on. Each text names records and the files that hold them. The agent opens a record's file when it needs the body. The hooks that `anb setup` installs print these texts. `anb context` prints the same texts in a terminal whatever the `delivery` settings say, so you can read exactly what a session would get.

## Three moments

| Moment | Setting that switches it | What arrives |
|---|---|---|
| a session starts, is cleared, compacted or resumed | `delivery.session-start`, on | the current task with its last log entry; the titles of the rules that name no path; the number of errors `anb check` finds |
| the agent first reads or changes a file | `delivery.first-touch`, on | the rules and decisions bound to that file |
| the person sends a message | `delivery.prompt`, off | the records whose names and titles share words with the message |

In the webhook service, Alice Baker has started the replay task and logged where she stopped:

<!-- fixture: webhook-delivery -->
<!-- run: anb setup --agent claude-code --ci none -->
<!-- run: anb start replay -->
<!-- run: anb log "Replays reuse the delivery id; receivers that deduplicate on it would drop them." -->

<!-- output -->
```text
$ anb context
agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard
  Title: Let a customer replay failed deliveries from the dashboard
  Last log entry (2026-12-01, Alice Baker): Replays reuse the delivery id; receivers that deduplicate on it would drop them.
  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
$ anb context src/deliver.ts src/retry.ts
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md

agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
$ anb context --prompt "is a 410 retried"
agent-notebook: 1 record matches this message
  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
`anb show <name>` prints a record.
```

### At session start

The session-start text opens with the current task: its title, its file and its last log entries, as many as `session-start.log-entries` allows. [Tasks](tasks.md) explains how anb knows which task is current. Next come the titles of the rules that name no path: the team's first, then this clone's personal rules from `local/rules/`, then the rules of the global notebook ([Personal and global notebooks](personal-and-global-notebooks.md)). When the global notebook is format 1, its rules are not listed, and the text carries a line that says so and names `anb migrate --global --dry-run`. The signing rule of the webhook service is bound to `src/deliver.ts` and `src/sign.ts`, so it is not listed here and arrives with those files instead. When the notebook has errors, the text ends with the line ``Check: 1 error. Run `anb check`.``, unless `session-start.run-check` is off.

### At first touch of a file

The first-touch text lists every rule and decision bound to the file, with the record's file to read. A binding that no longer matches its code adds one line under its record. For changed lines that line is "Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again." A file that has notes bound to it adds a line with the command that lists them.

### Beside a message

This moment is off by default, and the default setup writes no hook entry for it. Setup writes that entry only when the team's settings, `config.toml` together with the files its `extends` names, set `delivery.prompt = true`, and setup runs again. The text names at most `prompt.max-records` records. A record comes in when its name or title shares words with the message.

### What never arrives

No text carries the body of a record, a task other than the current one, or anything from the archive. The agent reads a record's file, or runs `anb show`, when it needs more.

## Once per session

A hook remembers which records each session has received and leaves them out the next time. The memory is a file per session under `.agent-notebook/local/state/sessions/`:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/deliver.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 rule is bound to src/deliver.ts\n  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent\nRead it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/sign.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"compact","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard\n  Title: Let a customer replay failed deliveries from the dashboard\n  Last log entry (2026-12-01, Alice Baker): Replays reuse the delivery id; receivers that deduplicate on it would drop them.\n  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/sign.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 rule is bound to src/sign.ts\n  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent\nRead it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md"}}
```

The read of `deliver.ts` brought the signing rule, so the edit of `sign.ts`, bound by the same rule, brought nothing. A compaction empties the context that held the rule. anb forgets what the session received, the session-start text arrives again, and the next touch brings the rule again. A session starting from scratch, a `/clear` and a compaction all forget. A resumed session keeps what it received, though the session-start text still arrives with it. anb removes a session's file `session.forget-after-days` after its last change.

## How much text fits

Each harness limits the text of one hook, and anb keeps its texts within a limit of its own for each agent. In Claude Code that limit is 10,000 characters. Codex counts a text in bytes and moves one of more than 10,000 bytes to a file. anb keeps a Codex text to 2,500 characters, which always fit in 10,000 bytes. Pi documents no limit. Over its limit, the session-start text gives up the task's log first, oldest entry first. It then gives up rules from the end of the list and counts them in one line that ends with `anb list rules`. A first-touch text lists the records that fit and counts the rest in a line that ends with `anb list --path <file>`. [Measurements](../sources/measurements.md#facts-about-each-harness) records what Claude Code and Codex do with a longer text.

The team sets its own ceiling on the rule titles at session start with `session-start.rules-max-characters`. Above it, `anb check` reports [rules-over-limit](messages.md#rules-over-limit) as an error, so the team learns that the list no longer fits before any session cuts it.

## Rules as a list, as files or off

`delivery.rules` decides how rules reach a session, and it applies alike to the team's rules and to personal ones.

- `list`, the default: rules arrive as title lines in anb's texts, the same in every agent.
- `native`: Claude Code loads the rule files itself through the links `anb setup --rules native` writes ([Setup](setup.md#rules-loaded-by-claude-code)). Claude Code's documentation says it loads a rule with no `paths` at launch and a rule with `paths` when the agent reads, writes or edits a matching file, so the session gets the rule's whole body. anb's texts in Claude Code then leave out the linked rules, and a first-touch text there names decisions alone. Every other agent in the repository keeps the list. On a clone where a link is missing, the session-start text in Claude Code says so with a line such as ``Run `anb setup`: 1 link for rules is missing.``, and the rules behind the missing link arrive as titles.
- `off`: no hook text carries a rule.

## Switching a moment off

Each moment has its own switch: `delivery.session-start`, `delivery.first-touch` and `delivery.prompt`. Setup reads the team's settings, `config.toml` together with the files its `extends` names, and writes a hook entry only for a moment they switch on. `anb setup --level session` writes `delivery.first-touch = false` into `config.toml`. A hook reads every settings file, `local/config.toml` included, so a person can switch a moment off on one machine. The entry stays and prints nothing. In Claude Code and Codex, switching `delivery.prompt` on in `local/config.toml` alone does nothing until the team's settings have it on and setup has written the entry. [Settings](settings.md) gives each default.

## How each agent differs

| | Claude Code | Codex | Pi | An agent that reads `AGENTS.md` |
|---|---|---|---|---|
| what runs `anb hook` | hook entries | hook entries | anb's extension | nothing; the block asks the agent to run `anb context` and `anb context <path>` |
| first touch of a file | `Read`, `Edit` or `Write` | the first `apply_patch` that adds, changes, deletes or moves the file | `read`, `edit` or `write` | when the agent runs `anb context <path>` |
| where the text lands | `additionalContext` of the hook's reply | `additionalContext` of the hook's reply | a message before the person's first prompt, and text added to the tool's result | the output of the command |
| a start that forgets what was received | startup, `/clear`, compaction | startup, clear, compaction | startup, new session, compaction | none |
| anb's limit on one text | 10,000 characters | 2,500 characters | none | none |

Codex reads files through shell commands, and a shell command names no file a hook can rely on. That is why the first touch of a file in Codex is the first patch that changes it.

Some sessions get nothing from a hook, recorded with Claude Code 2.1.336 and Codex 0.172.0 on 2026-12-04:

- A Claude Code session started in a subdirectory of the repository runs none of the project's hooks and loads nothing from `.claude/rules/`. It still reads `CLAUDE.md`, whose block tells the agent to run `anb context` when no line beginning `agent-notebook:` arrived.
- Codex runs a project hook only after a person has reviewed it in its interactive interface, and `codex exec` skips a hook nobody reviewed without a word. In an interactive session Codex runs the session-start hook when the first prompt is sent, so the text arrives with that prompt.
- Pi's documentation says it loads a project's extensions only after the person trusts the project. Until then the session gets nothing from the extension, and the block in `AGENTS.md`, which Pi loads without trust, is what asks the agent for `anb context`.

[When nothing arrived](../daily-work/when-nothing-arrived.md) puts these cases in the order to look for them.

## What anb hook replies

`anb hook --agent <agent>` reads one event from standard input and prints the reply that agent's harness reads: a `hookSpecificOutput` object for Claude Code and Codex, and `{"text": ...}` for Pi's extension. When there is nothing to deliver, it prints nothing. It exits with 0 once its arguments parse and with 1 otherwise, and neither code blocks a tool or a message. A line with `--agent` whose arguments do not parse gets a line on standard error that says this anb's setup writes `anb hook --agent <agent>`, so the entry can be removed from the agent's settings file. When the text is not ready within `delivery.deadline-ms`, it gives up, prints nothing and the session goes on without it. When it cannot read the notebook, the text is the line ``agent-notebook: the notebook could not be read. Run `anb check`.`` When the installed anb is older than the notebook's `min-version`, the session-start text opens with that fact, and the reply carries a line for the person as well ([Versions](versions.md)). In a notebook of format 1 the hook delivers no record. At session start it prints a text of three lines for the agent and one line for the person. The agent's text says that the notebook is format 1 and that no record reaches the session. It asks the agent to leave the notebook's files unchanged and to tell the person, and it names `anb migrate --dry-run`. The person's line names `anb migrate`. At first touch and beside a message it prints nothing. The hook command of an earlier release, `anb hook` without `--agent` or `anb status --hook`, is recognized before its arguments are parsed, so the entries 0.10 and the releases before it wrote get these same format 1 replies, with exit 0, until `anb migrate` rewrites them. In a notebook of format 2, where there is no notebook, or where the event cannot be read, such an entry prints nothing for the agent and exits with 1. Its line on standard error says that `anb setup` rewrites anb's entries in the repository's `.claude/settings.json` and `.codex/hooks.json`, and that an entry in any other file, such as the agent's settings in the home directory, is removed in that file.

At session start the hook also names the session to the commands the agent runs later in it. In Claude Code it exports `ANB_SESSION` and `ANB_AGENT` through the file Claude Code gives the hook for that. Pi's extension sets them in Pi's environment. Codex sets `CODEX_THREAD_ID` in every shell command by itself. That is how `anb start` run by an agent makes the task the current task of that session. [Settings](settings.md#environment-variables) lists the variables.
