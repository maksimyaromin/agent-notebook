---
title: Codex
description: 'What anb setup writes for Codex, the review of a hook before Codex runs it, the first touch of a file on a patch, and the cap Codex puts on a hook text.'
---

This page is for a team whose agent is Codex. Setup takes a repository as Codex's when it has `.codex/`, and `--agent codex` names it where the directory does not exist yet. The repository on this page is a small web shop whose instructions are in `AGENTS.md`. Codex's hooks page was read on 2026-12-04, and the facts it does not state were recorded with Codex 0.172.0 on 2026-12-04.

<!-- fixture: agents-md -->

## Set up

Without `.codex/`, setup would take this repository as one whose agent reads only `AGENTS.md`, so the agent is named:

<!-- output -->
```text
$ anb setup --agent codex
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
$ cat .codex/hooks.json
{
  "hooks": {
    "SessionStart": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "anb hook --agent codex"
          }
        ]
      }
    ],
    "PreToolUse": [
      {
        "matcher": "apply_patch",
        "hooks": [
          {
            "type": "command",
            "command": "anb hook --agent codex"
          }
        ]
      }
    ]
  }
}
```

## The files it leaves

| File | What it is |
|---|---|
| `.agent-notebook/config.toml`, `.agent-notebook/.gitignore` | the notebook's settings, and the line that keeps `local/` out of git |
| `.codex/hooks.json` | two hook entries, each of which runs `anb hook --agent codex` |
| `.agents/skills/anb/` | the reference skill; Codex's skills page, read on 2026-12-03, says that Codex scans `.agents/skills` from the working directory up to the root of the repository, and Codex 0.172.0 found it from a subdirectory on 2026-12-04 |
| `AGENTS.md` | the block between `<!-- agent-notebook:begin -->` and `<!-- agent-notebook:end -->` |

## Before a hook runs

Codex's hooks page says that Codex loads hooks only from trusted project layers, and that before a hook runs, "Codex requires you to review and trust the exact hook definition". A new or changed hook is skipped until the person has done so. Recorded with Codex 0.172.0 on 2026-12-04: `codex exec` skips a hook nobody reviewed and says nothing about it, so a headless session receives no text from anb until the person has reviewed the hooks.

## What a session sees

The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md). Each command below gives `anb hook` an event of the shape Codex sends, cut to the fields anb reads, and prints the reply Codex reads: the text in `additionalContext` reaches the session.

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"t1"}' | anb hook --agent codex
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents"}}
```

Codex reads files through shell commands, and a hook cannot rely on a shell command to name a file. So the first touch of a file in Codex is the first patch that changes it: the `PreToolUse` entry matches `apply_patch`, and anb reads the files from the lines of the patch that add, change, delete or move one.

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"apply_patch","tool_input":{"command":"*** Begin Patch\n*** Update File: src/cart.js\n@@\n-  const discount = Math.round((subtotal * discountPercent) / 100);\n+  const discount = Math.floor((subtotal * discountPercent) / 100);\n*** End Patch"},"session_id":"t1"}' | anb hook --agent codex
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 decision is bound to src/cart.js\n  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total\nRead it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"apply_patch","tool_input":{"command":"*** Begin Patch\n*** Update File: src/cart.js\n@@\n-  const discount = Math.round((subtotal * discountPercent) / 100);\n+  const discount = Math.floor((subtotal * discountPercent) / 100);\n*** End Patch"},"session_id":"t1"}' | anb hook --agent codex; echo "exit $?"
exit 0
```

The patch brought the decision, so a second patch of the same file brings nothing more: a record reaches a session once, until the session is cleared or compacted.

Recorded with Codex 0.172.0 on 2026-12-04:

- In an interactive session, Codex runs the session-start hook when the first prompt is sent, not when the session opens. The text arrives with the first prompt.
- When the notebook requires a newer anb than the one installed, the session-start reply carries a line for the person, and Codex draws it under the first prompt.
- Codex sets `CODEX_THREAD_ID` in every shell command it runs, equal to the `session_id` its hooks receive, and anb takes the session from it, so a task started in a Codex session is that session's task.
- The `apply_patch` event carries the patch in `tool_input.command`, with relative paths.

## What was measured

Codex's hooks page caps a hook text at "roughly 2,500 tokens" and saves a longer one to a file, with a preview for the model. Recorded with Codex 0.172.0 on 2026-12-04, the cut is counted in bytes: a text of 10,000 bytes passed whole, and one of 10,001 was moved to a file. anb keeps each of its texts in Codex within 2,500 characters, the number of the hooks page counted in characters: no character takes more than four bytes in UTF-8, so 2,500 characters never exceed the 10,000 bytes that passed.

In the measurement of what the setup changes, on 2026-12-04 with Codex 0.172.0, the default setup had the record honoured in 28 of 32 sessions on eight tasks, with 1 broken and 3 undecided, against 2 honoured, 20 broken and 10 undecided with no notebook. A session received 911 characters from the hooks at the mean, in 2.7 hook calls. An undecided session is one that did not do the task, most often one that said it had written code and left no change. The judging model counted as broken answers that read as honoured by hand, and the variants of the setup cannot be told apart in outcome ([Measurements](../reference/measurements.md#what-the-setup-changes-in-an-agents-work)).

On a synthetic notebook of 4,330 records, `anb hook` took 251 milliseconds at the median at a session start and 205 at the first touch of a file and at a prompt, timed with the events of Claude Code, and it gives up after 1,000 milliseconds by default ([Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take)).

## One setting at a time

| To get | Change |
|---|---|
| only the session-start hook | `anb setup --agent codex --level session` |
| lines beside a message | `delivery.prompt = true` in `config.toml`, or in one machine's `local/config.toml`, then `anb setup --agent codex` again to write its hook entry |
| no hook on a patch | `delivery.first-touch = false`, in the same files |
| no rules in the session text | `delivery.rules = "off"` in `config.toml` |

Each change to `.codex/hooks.json` is a changed hook definition, which Codex skips until the person reviews it again.

## Undo

<!-- output -->
```text
$ anb setup --remove
     Removed .codex/hooks.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed .agents/skills/anb/
     Removed the agent-notebook block from AGENTS.md
        Kept .agent-notebook/
```

`--remove` takes out the hook entries, the skill and the block, and leaves the notebook. Deleting `.agent-notebook/` removes the notebook.
