---
title: Upgrade notes say what a teammate still on anb 0.10 sees
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: release
links:
  - docs/documentation/versions.md
  - docs/sources/measurements.md
---
Once `.claude/settings.json` holds the entries `anb hook --agent claude-code`, a person whose `anb` is still 0.10 runs a hook that 0.10 refuses with `unexpected argument found: --agent` and exit code 1. Claude Code treats exit code 1 from a hook as a non-blocking error: the session goes on, shows a failed-hook notice at its start and after every Read, Edit and Write, and receives neither the session-start text nor the decisions bound to a file. The rules Claude Code loads through `.claude/rules/agent-notebook` still arrive. `min-version` cannot help, because 0.10 never reads it.

Done when the changelog entry of the release that ships format 2 and `docs/documentation/versions.md` say what such a session sees and that installing the release ends it, and `docs/sources/measurements.md` records the notice a person sees where it reads "not recorded" today.
- 2026-12-09 Maksim Yaromin/claude-code: Recorded on 2026-12-09 with Claude Code 2.1.340 in print mode, in a clone of this repository with the released anb 0.10.0 on the path. The SessionStart hook exited 1 with `unexpected argument found: --agent`, Claude Code reported the hook's outcome as an error, and the session went on without the session-start text. CLAUDE.md, the two rules without paths and the three rules whose paths match the file still loaded. The agent read the file with Bash (grep), so the PreToolUse hook, whose matcher is Read|Edit|Write, did not run; given the same Read event by hand, 0.10 exits 1 with the same error. The notice an interactive session shows was not recorded, because print mode does not draw it.
