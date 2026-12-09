---
title: The session start alone
description: 'anb setup --level session: the rules and the task when a session starts, and nothing per tool call or per message.'
---

This page is for a team that wants every session to begin with its rules and the task in hand, and wants nothing to run per tool call or per message. The repository on this page is a small web shop whose team works with Claude Code and GitHub Actions. The level works the same in Codex and Pi.

<!-- fixture: shop -->

## Set up

<!-- output -->
```text
$ anb setup --level session
       Found CLAUDE.md, .github/workflows/
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
             delivery.first-touch = false
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             1 hook entry: SessionStart
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
$ cat .agent-notebook/config.toml
format = 2
min-version = "0.10.0"

[delivery]
first-touch = false
$ cat .claude/settings.json
{
  "hooks": {
    "SessionStart": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "anb hook --agent claude-code"
          }
        ]
      }
    ]
  }
}
```

A level is a starting point that setup turns into settings: `config.toml` has no key called level, and after setup only the setting `delivery.first-touch = false` exists.

## The files it leaves

The files of the default setup, described on [Setups](index.md), with two differences: `config.toml` switches off the first touch, and `.claude/settings.json` has one hook entry where the default has two.

## What a session sees

The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md). A session receives the session-start text when it starts, and again after a clear or a compaction:

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents"}}
```

Nothing else arrives. A hook entry that stayed in place from an earlier setup prints nothing for a moment that is switched off:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/cart.js"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

The records are still one command away. The block in `CLAUDE.md` names `anb list <text>`, and `anb context` prints what a file brings, whatever the settings say:

<!-- output -->
```text
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total
Read it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
```

## What was measured

The session-start text of this repository, in characters, which is all a session receives from anb at this level:

<!-- output -->
```text
$ anb context | wc -c | tr -d ' '
158
```

On a synthetic notebook of 4,330 records, `anb hook` took 251 milliseconds at the median at a session start, and it gives up after 1,000 milliseconds by default ([Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take)). At this level it runs once at each start, clear and compaction of a session.

In the measurement of what the setup changes, on 2026-12-04, `--level session` had the record honoured in 32 of 32 Claude Code 2.1.336 sessions on eight tasks, as the default setup did, and in 29 of 32 Codex 0.172.0 sessions, with 1 broken and 2 undecided, against 28, 1 and 3 for the default. A session received 747 characters from the hooks at the mean, against 950 in Claude Code and 911 in Codex with the default setup. The tasks that depend on a file or a message were honoured at this level because the agents ran `anb context` and `anb list` themselves, as the instruction block tells them, so the data cannot tell this level from the default in outcome ([Measurements](../reference/measurements.md#what-the-setup-changes-in-an-agents-work)).

## One setting at a time

| To get | Change |
|---|---|
| the first touch of a file as well | `delivery.first-touch = true` in `config.toml`, then `anb setup` again to write its hook entry |
| the message text as well | `delivery.prompt = true`, in the same way |
| the session-start and first-touch texts of the default setup | `anb setup --level full` |
| more of the task's log when a session starts | `session-start.log-entries = 3` in `config.toml`, or in one machine's `local/config.toml` |

A setting that returns to its default is removed from `config.toml`:

<!-- output -->
```text
$ anb setup --level full
       Found .claude/, .github/workflows/agent-notebook.yml
       Wrote .agent-notebook/config.toml
             delivery.first-touch removed; its default applies
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
   Unchanged .github/workflows/agent-notebook.yml
```

## Undo

<!-- output -->
```text
$ anb setup --remove
     Removed .claude/settings.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed the agent-notebook block from CLAUDE.md
     Removed .claude/skills/anb/
     Removed .github/workflows/agent-notebook.yml
        Kept .agent-notebook/
```

`--remove` takes out every part setup installed into the agents' files and the CI, and leaves the records and `config.toml`.
