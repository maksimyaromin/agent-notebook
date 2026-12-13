---
title: What a session receives
description: 'What an agent session gets from the notebook and when: the task and the rules that name no file when it starts, the rules and decisions of a file the first time the agent works with it, and the records a message matches where the settings turn that on. How often a record arrives, how much text fits, and how each agent differs.'
---

A session starts with the task in progress and the rules for the whole repository. The first time the agent works with a file, it gets the rules and decisions bound to that file. In Claude Code, Codex and Pi, the hooks that `anb setup` installs print these texts. Any other agent gets them from a hook entry that runs `anb context`, or runs `anb context` itself because the instruction block in its `AGENTS.md` asks it to ([Setup](setup.md#other-agents)). One more text can arrive with each message you send, and it's off unless `config.toml` turns it on.

Each text names records by name and title and gives the file to read, so the agent can open a record's body when it needs it. To see what a session would get, run `anb context` in a terminal: it prints the same texts, whatever the `delivery` settings say.

## When text arrives

| Moment | Setting that switches it | What arrives |
|---|---|---|
| a session starts, is cleared, compacted or resumed | `delivery.session-start`, on | the current task with its last log entry; the titles of the rules that name no path; the number of errors `anb check` finds |
| the agent first works with a file ([first touch](#at-first-touch-of-a-file)) | `delivery.first-touch`, on | the rules and decisions bound to that file |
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
Read it before you change or explain what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md

agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
$ anb context --prompt "is a 410 retried"
agent-notebook: 1 record matches this message
  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
`anb show <name>` prints a record.
```

### At session start

The session-start text opens with the current task: its title, its file and its last log entries, as many as `session-start.log-entries` allows. [Tasks](tasks.md#which-task-is-current) explains how the current task is found.

Then come the titles of the rules that name no path: the team's first, then this clone's personal rules from `local/rules/`, then the rules of the global notebook ([Personal and global notebooks](personal-and-global-notebooks.md#global-notebook)). If the global notebook is still in format 1, its rules aren't listed, and a line in the text says so and names `anb migrate --global --dry-run`. A rule with paths isn't listed here either. The webhook service's signing rule is bound to `src/deliver.ts` and `src/sign.ts`, so it arrives with those files instead.

If the notebook has errors, the text ends with the line ``Check: 1 error. Run `anb check`.``, unless `session-start.run-check` is off.

If git fails in the repository, on a damaged index for example, the text ends with lines that quote git's error, tell the agent that `anb check` and every command that changes the notebook will refuse until `git status` succeeds, and ask it to tell you. The hook also prints one line for you that says the same. These lines are never cut to fit the limit described below. [Messages](messages.md#git-failed) shows the refusal the commands print.

### At first touch of a file

First touch is the first time in a session that the agent works with a file. Working with a file means reading or changing it with the file tools, pointing a search tool at it, or naming it in a shell command:

| Agent | What counts as working with a file |
|---|---|
| Claude Code | `Read`, `Edit` or `Write` of the file; `Grep` whose `path` is the file; a `Bash` or `PowerShell` command that names it |
| Codex | an `apply_patch` that adds, changes, deletes or moves the file; a `Bash` command that names it |
| Pi | `read`, `edit` or `write` of the file; `grep` whose `path` is the file; a `bash` or `powershell` command that names it |

A shell command names a file when one of its words, or the text after the first `=` in a word, is the path of a file that exists inside the project. The hook splits the words the way the shell quotes them and runs nothing. It reads a relative path from the directory the command runs in, and it doesn't follow a `cd` inside the command. So `cat src/retry.ts` and `grep -n 410 'src/retry.ts'` count, and `cd src && cat retry.ts` doesn't. A directory brings nothing, for itself or for the files in it. If a command names no file, the hook ends before it opens the notebook.

Claude Code's `Glob` and `NotebookEdit` bring nothing, and neither does a file the agent reaches some other way, such as through a script that opens it. For those, `anb context <path>` prints the same text, and the instruction block asks the agent to run it before it changes a file. When the path is a directory, `anb context` prints the records bound to any file under it. That's the command to run before planning a change to a whole module, because a hook brings a decision only when the agent works with the decision's file.

The first-touch text lists every rule and decision bound to the file, with the record's file to read. If a binding no longer matches its code, one line is added under its record. For changed lines that line is "Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again." If the file has notes bound to it, the text adds a line with the command that lists them.

A rule that names no path comes with the session, and a decision comes with its file. A decision bound to a file the agent never works with stays in the notebook until the agent looks for it with `anb list` and `anb show`, which the block and the [reference skill](reference-skill.md) tell it to do.

### With a message

This text is off by default, and the default setup writes no hook entry for it. To turn it on, set `delivery.prompt = true` in the team's settings, which are `config.toml` together with the files its `extends` names, and run setup again so that it writes the entry. The text names at most `prompt.max-records` records. A record is included when its name or title shares words with the message.

### What never arrives

No text includes the body of a record, a task other than the current one, or anything from the archive. When the agent needs more, it reads the record's file or runs `anb show`.

## Once per session

A hook remembers which records each session has received and leaves them out the next time. It keeps that memory in a file per session under `.agent-notebook/local/state/sessions/`:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/deliver.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 rule is bound to src/deliver.ts\n  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent\nRead it before you change or explain what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/sign.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"compact","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: the current task is task.let-a-customer-replay-failed-deliveries-from-the-dashboard\n  Title: Let a customer replay failed deliveries from the dashboard\n  Last log entry (2026-12-01, Alice Baker): Replays reuse the delivery id; receivers that deduplicate on it would drop them.\n  File: .agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/sign.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 rule is bound to src/sign.ts\n  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent\nRead it before you change or explain what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md"}}
```

Reading `deliver.ts` brought the signing rule, so editing `sign.ts`, which the same rule is bound to, brought nothing. A compaction empties the context that held the rule, so the hook forgets what the session received: the session-start text arrives again, and the next touch brings the rule again.

A session that starts from scratch, a `/clear` and a compaction all forget. A resumed session keeps what it received, though the session-start text still arrives with it. A session's file is removed `session.forget-after-days` after its last change.

## How much text fits

Claude Code and Codex limit the text a hook can add, so the hook keeps its texts within a limit for each agent. For Claude Code the limit is 10,000 characters. Codex counts in bytes and moves a text of more than 10,000 bytes to a file, so the hook keeps a Codex text to 2,500 characters, which always fit in 10,000 bytes. Pi documents no limit.

When the session-start text is over its limit, it drops the task's log first, oldest entry first. Then it drops rules from the end of the list and counts them in a line that ends with `anb list rules`. A first-touch text lists the records that fit and counts the rest in a line that ends with `anb list --path <file>`. [Measurements](../sources/measurements.md#facts-about-each-agent) records what Claude Code and Codex do with a longer text.

You can set a ceiling of your own on the rule titles at session start with `session-start.rules-max-characters`. Above it, `anb check` reports [rules-over-limit](messages.md#rules-over-limit) as an error, so you find out that the list no longer fits before any session cuts it.

## Rules as a list, as files or off

`delivery.rules` decides how a session gets rules. It applies to the team's rules and to personal ones alike.

- `list`, the default: rules arrive as title lines in the hook's texts, the same in every agent.
- `native`: Claude Code loads the rule files itself, through the links that `anb setup --rules native` writes ([Setup](setup.md#rules-loaded-by-claude-code)). According to Claude Code's documentation, it loads a rule with no `paths` at launch and a rule with `paths` when the agent reads, writes or edits a matching file, so the session gets the rule's whole body. In Claude Code the hook's texts then leave out the linked rules, and a first-touch text there names only decisions. Every other agent in the repository keeps the list. In a clone that lacks a link to a directory with rules in it, the session-start text in Claude Code says so with a line such as ``Run `anb setup`: 1 link for rules is missing.``, and the rules behind the missing link arrive as titles. A missing link to a directory that holds no rule isn't mentioned, since Claude Code would load nothing through it.
- `off`: no hook text lists a rule.

## Switching a moment off

Each moment has its own switch: `delivery.session-start`, `delivery.first-touch` and `delivery.prompt`. Setup reads the team's settings, `config.toml` together with the files its `extends` names, and writes a hook entry only for a moment they switch on. `anb setup --level session` writes `delivery.first-touch = false` into `config.toml`.

A hook reads every settings file, `local/config.toml` included, so you can switch a moment off on your own machine: the entry stays and prints nothing. In Claude Code and Codex, switching `delivery.prompt` on only in `local/config.toml` does nothing until the team's settings have it on and setup has written the entry. [Settings](settings.md#every-setting) gives each default.

## How each agent differs

Some sessions get nothing from a hook ([Measurements](../sources/measurements.md#facts-about-each-agent) records what each agent did):

- A Claude Code session started in a subdirectory of the repository runs none of the project's hooks and loads nothing from `.claude/rules/`. It still reads `CLAUDE.md`, whose block tells the agent to run `anb context` when no line beginning `agent-notebook:` arrived.
- Codex runs a project hook only after a person has reviewed it in its interactive interface, and `codex exec` skips a hook nobody reviewed without saying so. In an interactive session, Codex runs the session-start hook when the first prompt is sent, so the text arrives with that prompt.
- Pi's documentation says it loads a project's extensions only after the person trusts the project. Until then the session gets nothing from the extension, and the block in `AGENTS.md`, which Pi loads without trust, asks the agent for `anb context`.

[When nothing arrived](../daily-work/when-nothing-arrived.md) goes through these cases in the order to check them.

Each agent below is described by the same facts: what runs `anb hook`, which tool calls count as the first touch of a file, where the text lands, which starts forget what was received, and the hook's limit on one text.

### Claude Code

- What runs `anb hook`: hook entries
- First touch of a file: `Read`, `Edit`, `Write`, `Grep` with a file as its `path`, `Bash` or `PowerShell` naming the file
- Where the text lands: `additionalContext` of the hook's reply
- A start that forgets what was received: startup, `/clear`, compaction
- The hook's limit on one text: 10,000 characters

### Codex

- What runs `anb hook`: hook entries
- First touch of a file: `apply_patch` on the file, `Bash` naming it
- Where the text lands: `additionalContext` of the hook's reply
- A start that forgets what was received: startup, clear, compaction
- The hook's limit on one text: 2,500 characters

### Pi

- What runs `anb hook`: the extension setup writes
- First touch of a file: `read`, `edit`, `write`, `grep` with a file as its `path`, `bash` or `powershell` naming the file
- Where the text lands: a message before the person's first prompt, and text added to the tool's result
- A start that forgets what was received: startup, new session, compaction
- The hook's limit on one text: none

### An agent that reads `AGENTS.md`

- What runs `anb hook`: nothing; the block asks the agent to run `anb context` and `anb context <path>`
- First touch of a file: when the agent runs `anb context <path>`
- Where the text lands: the output of the command
- A start that forgets what was received: none
- The hook's limit on one text: none

## What `anb hook` replies

`anb hook --agent <agent>` reads one event from standard input and prints the reply that agent reads: a `hookSpecificOutput` object for Claude Code and Codex, and `{"text": ...}` for Pi's extension. When there's nothing to deliver, it prints nothing. It exits with 0 once its arguments parse and with 1 otherwise, and neither code blocks a tool or a message. An entry with `--agent` whose arguments don't parse gets a line on standard error saying that this `anb`'s setup writes `anb hook --agent <agent>`, so you can remove the entry from the agent's settings file.

If the text isn't ready within `delivery.deadline-ms`, the hook gives up and prints nothing, and the session goes on without it. If it can't read the notebook, the text is the line ``agent-notebook: the notebook could not be read. Run `anb check`.`` If the installed `anb` is older than the notebook's `min-version`, the session-start text opens with that fact, and the reply has a line for you as well ([Versions](versions.md#what-an-older-anb-does)). A notebook in format 1, and the hook entries that 0.10 and earlier releases installed, get replies of their own, which [Versions](versions.md#notebooks-written-by-010) describes.

At session start the hook also passes the session on to the commands the agent runs later. In Claude Code it exports `ANB_SESSION` and `ANB_AGENT` through the file Claude Code gives the hook for that purpose. Pi's extension sets them in Pi's environment. Codex sets `CODEX_THREAD_ID` in every shell command on its own. This is how an `anb start` run by an agent makes the task current for that session. [Settings](settings.md#environment-variables) lists the variables.
