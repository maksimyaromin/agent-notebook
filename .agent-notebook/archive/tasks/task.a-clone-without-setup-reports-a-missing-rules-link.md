---
title: A clone without anb setup reports a missing rules link at every session start
author: Maksim Yaromin
created: 2026-12-09
---
A repository set up with `anb setup --rules native` commits the link `.claude/rules/agent-notebook`. The link `.claude/rules/agent-notebook-local` is made in each clone and ignored by git. Reproduced on format 2: a repository with one shared rule is set up with `--rules native` and committed, then cloned. The fresh clone has the committed link and lacks the local one. Every session start in the clone ends with "Run `anb setup`: 1 link for rules is missing.", and the session start in the original repository does not print this line. The clone has no `local/rules/`, so the missing link would carry no rule, and `anb setup` itself reports "no personal rules yet" for that link. When the configuration directory lacks the link to the global notebook's rules, the same line counts that link too.

`missing_links` in `crates/anb/src/catalog.rs` prints the line. It counts what `links.missing()` returns, which `crates/anb/src/cli.rs` passes in when rules are delivered natively. This repository is such a clone for every teammate until they run `anb setup`.

To decide: print the line only when a missing link would carry at least one rule, or choose another limit. The work is scheduled after the release that ships format 2. Done when the line follows the chosen limit, with a test of a fresh clone that has no personal rules.
- 2026-12-13 Maksim Yaromin/claude-code: Done in 0.30.1. The session-start line counts a missing rules link only when the directory it would point at holds a rule, shared, personal or of the global notebook. A clone with the committed link and no personal rules gets no line, which the hook test of that clone holds.
