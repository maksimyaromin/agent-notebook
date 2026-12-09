---
title: Claude Code
description: 'What anb setup writes for Claude Code, what each hook prints into a session, rules as a list or loaded by Claude Code through links, and what was recorded and measured.'
---

This page is for a team whose agent is Claude Code. Setup takes a repository as Claude Code's when it has `.claude/` or `CLAUDE.md`, and `--agent claude-code` names it where neither exists. The repository on this page is a small web shop with a `CLAUDE.md` and a GitHub Actions workflow. The facts about Claude Code that no vendor page states were recorded with Claude Code 2.1.336 on 2026-12-04.

<!-- fixture: shop -->

## Set up

<!-- output -->
```text
$ anb setup --agent claude-code
       Found .github/workflows/
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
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
    ],
    "PreToolUse": [
      {
        "matcher": "Read|Edit|Write",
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

The two entries run the same command. Claude Code passes the event on standard input, and `anb hook` answers with the text for that moment. No entry sets a timeout, so Claude Code's own defaults apply. Setup writes a hook only for a moment that is switched on: at `--level session` the file gets the `SessionStart` entry alone, and `delivery.prompt = true` adds a `UserPromptSubmit` entry.

## The files it leaves

| File | What it is |
|---|---|
| `.agent-notebook/config.toml`, `.agent-notebook/.gitignore` | the notebook's settings, and the line that keeps `local/` out of git |
| `.claude/settings.json` | the two hook entries, beside whatever the file already holds |
| `.claude/skills/anb/` | the reference skill: the format of a record and every command |
| `CLAUDE.md` | the block between `<!-- agent-notebook:begin -->` and `<!-- agent-notebook:end -->` |
| `.github/workflows/agent-notebook.yml` | the check, with the whole history fetched, because the repository has GitHub Actions |

Where the repository has `AGENTS.md` and no `CLAUDE.md`, setup writes the block into `AGENTS.md` and creates no `CLAUDE.md`. Where `CLAUDE.md` imports `AGENTS.md`, the block goes into `AGENTS.md` and `CLAUDE.md` stays as it is.

## What a session sees

The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md). Each command below gives `anb hook` an event of the shape Claude Code sends, cut to the fields anb reads, and prints the reply Claude Code reads. The text in `additionalContext` reaches the session; at the first touch of a file it arrives next to the tool's result.

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/cart.js"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 decision is bound to src/cart.js\n  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total\nRead it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/cart.js"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

The read of `src/cart.js` brought the decision, so the edit that follows brought nothing: a record reaches a session once. A hook never blocks a tool or a message, and it always exits 0. A compaction keeps the session and runs the session-start hook again with the source `compact`. The session then receives its text again, and a record it received before arrives again at the next touch:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"compact","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/cart.js"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 decision is bound to src/cart.js\n  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total\nRead it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md"}}
```

Recorded with Claude Code 2.1.336 on 2026-12-04:

- `/clear` starts a new session with a new `session_id`, and the session-start hook runs with the source `clear`. A compaction keeps the `session_id`.
- A session started in a subdirectory of the repository runs none of the project's hooks and loads nothing from `.claude/rules/`. It finds the skills and `CLAUDE.md`. The block in `CLAUDE.md` covers this case: it tells the agent to run `anb context` when no line beginning `agent-notebook:` was printed at the start.
- A hook text over 10,000 characters is saved to a file and replaced in the session by a pointer to it. anb keeps each of its texts in Claude Code within 10,000 characters.
- When the notebook requires a newer anb than the one installed, the session-start reply also carries a line for the person, and Claude Code draws it at startup.

## Rules as files

By default the session-start text lists the title of each rule, the same in every harness. `--rules native` hands the rules to Claude Code instead, which loads rule files from `.claude/rules/` itself. Setup writes three links: one to the team's rules, one to this clone's personal rules, which it keeps out of git, and one to the global notebook's rules in Claude Code's configuration directory. That directory is `~/.claude` unless `anb setup --global --claude-config-dir <DIR>` has recorded another, and setup links into it only once Claude Code has started there and written its `.claude.json`; before that, setup skips the third link and says why. Claude Code has started on this machine:

<!-- run: touch ~/.claude.json -->
<!-- output -->
```text
$ anb setup --rules native
       Found .claude/, .github/workflows/agent-notebook.yml
       Wrote .agent-notebook/config.toml
             delivery.rules = "native"
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
      Linked .claude/rules/agent-notebook -> ../../.agent-notebook/rules
             1 rule without paths, 179 characters in its file: Claude Code loads it in every session
      Linked .claude/rules/agent-notebook-local -> ../../.agent-notebook/local/rules
             no personal rules yet
       Wrote .git/info/exclude
             1 line: /.claude/rules/agent-notebook-local
      Linked ~/.claude/rules/agent-notebook -> ~/.agent-notebook/rules
             no rules yet
   Unchanged .github/workflows/agent-notebook.yml
$ cat .agent-notebook/config.toml
format = 2
min-version = "0.10.0"

[delivery]
rules = "native"
```

Claude Code now loads each rule as an instruction file, and anb's session-start text in Claude Code leaves out the rules whose directory is linked. Every other agent in the same repository keeps the list of titles, and `anb context` prints it:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s2"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ cat .agent-notebook/rules/rule.prices-are-integers-in-cents.md
---
title: Prices are integers in cents
author: Alice Baker
created: 2026-12-01
---
A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart.
```

Claude Code's memory page, read on 2026-12-03, says that Claude Code finds rule files under `.claude/rules/` recursively, removes their frontmatter, loads a rule without `paths` at launch, and loads a rule with `paths` when it reads, writes or edits a matching file. The session receives the body, so the body opens with the rule itself, and no process starts for a rule bound to a path. On a machine where a link is missing, such as a teammate's clone before `anb setup` has run there, the rules behind it arrive as title lines with one line that names `anb setup`.

Recorded with Claude Code 2.1.336 on 2026-12-04: above a linked rule file the session shows `Contents of <the file's real path> (project instructions, checked into the codebase):`, for the personal rules that git ignores as well. A link whose target is ignored by git loads, and a link whose target is missing is passed over without an error. The link in the home directory was not tested.

## What was measured

The session-start text with the rules as a list and with the rules loaded by Claude Code, in characters, on this repository:

<!-- output -->
```text
$ anb context | wc -c | tr -d ' '
158
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s3"}' | anb hook --agent claude-code | jq -r .hookSpecificOutput.additionalContext | wc -c | tr -d ' '
32
$ awk 'body; /^---$/ && ++fences == 2 { body = 1 }' .agent-notebook/rules/*.md | wc -c | tr -d ' '
95
```

The first number is the text with the title of the rule, the second the same text in Claude Code with the rule linked, and the third the body Claude Code loads in its place.

In the measurement of what the setup changes, on 2026-12-04 with Claude Code 2.1.336, the default setup and `--rules native` each had the record honoured in 32 of 32 sessions on eight tasks, against 0 of 32 with no notebook. The hooks added 950 characters to a session at the mean with the rules as a list and 719 with the rules as files; the second number leaves out the rule files Claude Code loads itself. Both are at the ceiling, so the data cannot tell the two apart in outcome, and the agents also asked `anb context` for a file themselves ([Measurements](../reference/measurements.md#what-the-setup-changes-in-an-agents-work)).

On a synthetic notebook of 4,330 records, `anb hook --agent claude-code` took 251 milliseconds at the median at a session start and 205 at the first touch of a file and at a prompt, and it gives up after 1,000 milliseconds by default ([Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take)).

## One setting at a time

| To get | Change |
|---|---|
| the rules as titles again | `anb setup --rules list`, which removes the two links of the project |
| the link in the home directory removed | `anb setup --global --rules list` |
| only the session-start hook | `anb setup --level session` |
| lines beside a message | `delivery.prompt = true` in `config.toml`, or in one machine's `local/config.toml`, then `anb setup` again to write its hook entry |
| no hook on a read or a change of a file | `delivery.first-touch = false`, in the same files |

## Undo

<!-- output -->
```text
$ anb setup --rules list
       Found .claude/, .github/workflows/agent-notebook.yml
       Wrote .agent-notebook/config.toml
             delivery.rules = "list"
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
     Removed .claude/rules/agent-notebook
     Removed .claude/rules/agent-notebook-local
     Removed 1 line from .git/info/exclude
             /.claude/rules/agent-notebook-local
   Unchanged .github/workflows/agent-notebook.yml
$ anb setup --remove --agent claude-code
     Removed .claude/settings.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed the agent-notebook block from CLAUDE.md
     Removed .claude/skills/anb/
        Kept .agent-notebook/
        Kept ~/.claude/rules/agent-notebook, which every project on this machine loads; `anb setup --global --remove` removes it
```

`--remove --agent claude-code` takes out the hook entries, the skill and the block, and leaves the notebook and the CI job. `anb setup --remove` takes out the CI job as well.
