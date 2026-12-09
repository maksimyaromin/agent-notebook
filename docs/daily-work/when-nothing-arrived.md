---
title: When nothing arrived
description: 'An agent changed a file and never mentioned the record bound to it: where the text stopped, checked in order from the repository to the session.'
---

The agent edited `src/retry.ts` and said nothing about the decision bound to it. Either anb had nothing to give, or something between the notebook and the model stopped the text. Look in this order: whether anb is installed for that agent, what anb would have said, whether the harness ran the hook, whether the session already had the record, whether a setting switched the moment off, and whether the hook ran out of time.

<!-- fixture: webhook-delivery -->

The repository here has Claude Code set up the default way, with two hook entries:

<!-- run: anb setup --agent claude-code --ci none && git add -A && git commit -qm "Set up agent-notebook" -->

## Is anb installed for this agent?

`anb setup --check` compares every part setup installs with what is in the repository and writes nothing. A clean run says `Unchanged` for each part and exits 0:

<!-- output -->
```text
$ anb setup --check; echo "exit $?"
       Found .claude/
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
warning: --check: nothing was written
exit 0
```

Here a merge has dropped the entry that runs on a read or an edit, so the first touch of a file never calls anb:

<!-- run: jq 'del(.hooks.PreToolUse)' .claude/settings.json > settings.json && mv settings.json .claude/settings.json -->
<!-- output -->
```text
$ anb setup --check; echo "exit $?"
       Found .claude/
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
     Writing .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
warning: --check: nothing was written
error[setup-differs]: .claude/settings.json differs from what anb setup writes
 |
 = help: run `anb setup`
exit 1
```

`anb setup` writes the entry back. A part that is missing altogether shows as `Writing` and the command still exits 0, so read the lines as well as the exit status. An agent that is missing from the list was never set up: setup installs for the agents it finds in the repository and the ones `--agent` names, and [Setup](../documentation/setup.md) says what it looks for.

Every entry runs `anb hook` by name, so it needs an `anb` on the `PATH` of the process the harness starts. On a machine where `anb --version` fails in that environment, the entry fails before anb runs.

<!-- run: git restore .claude/settings.json -->

## What would anb have said?

A hook gets one event on standard input and prints the reply its harness reads. You can hand it the same event yourself. These are the fields Claude Code sends at a session start and before a read, cut to the ones anb reads:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 decision is bound to src/retry.ts\n  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410\nRead it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md"}}
```

If your replay prints the decision and the session never saw it, the text stopped in the harness or in the session: go on to the next step. If it prints nothing, anb had nothing to give at that moment. `anb hook` prints nothing and exits 0 when no notebook is found from the event's directory, when the moment is switched off, when the session already received every record that applies, and when its deadline passes. A notebook still in format 1 brings one text at session start, which tells the agent that no record reaches the session and tells the person that `anb migrate` rewrites the notebook in format 2; a read, an edit or a message brings nothing. The hook command of an earlier release, `anb hook` without `--agent` or `anb status --hook`, gets that same text at session start while the notebook is in format 1. Anywhere else, in a notebook already in format 2 or where no notebook is found, it gets nothing, exits 1 and shows the person a line that names `anb setup` and the file to edit. A line with `--agent` that `anb hook` cannot parse, such as one with an option this version does not know, prints the error and exits 1. It never blocks the agent's tool or message. `anb context src/retry.ts` prints what the file brings whatever the settings say, so it tells "nothing is bound" apart from "something held the text back".

## Did Claude Code, Codex or Pi run a hook?

Each harness decides on its own whether a project's hook runs, and a hook it skips leaves your replay working and the session empty. Ask the questions that fit the agent:

- In Codex: has a person reviewed this project's hooks in Codex?
- In Pi: is the project trusted?
- In Claude Code: did the session start at the root of the repository, or in a subdirectory?
- In any of them: did the agent touch the file in a way its harness reports? A file read through a shell command is not one in any harness, and in Codex only a patch is.

[What a session receives](../documentation/what-a-session-receives.md) gives each harness's conditions and what was recorded about them.

## Did this session get that record already?

A record reaches a session once. Here the read brought the decision, so the edit that follows brings nothing:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

It reaches the session again only after the session starts anew; [What a session receives](../documentation/what-a-session-receives.md) lists the events that count in each harness. A resumed session is not one of them:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"resume","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

So "nothing arrived" can mean "it arrived earlier in this session". Search the transcript for `agent-notebook:` before you look further.

## Is a moment switched off?

Three settings decide what a hook may print: `delivery.session-start`, `delivery.first-touch` and `delivery.prompt`. The text beside a message is off unless a team or a person turns it on. Any of them can be set in the team's `config.toml`, and also in one person's `.agent-notebook/local/config.toml`, which git never sees. A teammate who switched off the first touch on their machine gets nothing at a read:

<!-- output -->
```text
$ mkdir -p .agent-notebook/local && printf '[delivery]\nfirst-touch = false\n' > .agent-notebook/local/config.toml
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s4"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

A rule follows `delivery.rules` as well: with `"off"` no rule is in any text a hook prints, and with `"native"` Claude Code loads the rule files itself and anb leaves them out of its texts in Claude Code. [Settings](../documentation/settings.md) lists every key with its default.

## Did a hook run out of time?

`anb hook` gives up at `delivery.deadline-ms`, prints nothing and exits 0, so the session goes on without the text. When the replay above prints the text but only after a long wait, raise that setting for your machine in `.agent-notebook/local/config.toml`. [Settings](../documentation/settings.md) gives its default, and [Measurements](../sources/measurements.md#how-long-a-check-a-context-and-a-hook-take) how long the hook took on a large notebook.

## Documentation for this page

- [What a session receives](../documentation/what-a-session-receives.md): the three texts, their moments, and how each harness differs.
- [Setup](../documentation/setup.md): what setup installs for each agent, and `--check`.
- [Settings](../documentation/settings.md): the `delivery` keys and the deadline.
- [Messages](../documentation/messages.md#setup-differs): `setup-differs` and its repair.
