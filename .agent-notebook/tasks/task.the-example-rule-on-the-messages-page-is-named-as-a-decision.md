---
title: The example rule on the Messages page is named as a decision
author: Maksim Yaromin
created: 2026-12-09
---
Three examples on `docs/documentation/messages.md` place a rule at `.agent-notebook/rules/decision.parcel-weights-include-the-packaging.md`: `bad-binding` for a pattern that ends in a slash, `rule-with-lines`, and `deleted` for a pattern that matches no file. A record's name begins with its type, so a reader takes the file for a decision filed under `rules/`, while the messages around it speak of a rule. The skill's `references/messages.md` holds the same examples.

The constants `RULE` and `RULE_FILE` in `crates/anb/src/skill/messages.rs` hold the name, and `./scripts/docs-reference.sh` renders the page from the skill's file.

The fix: name the example rule `rule.parcel-weights-include-the-packaging`, then render the skill and the page again. The work is scheduled after the release that ships format 2. Done when no example on either messages page gives a rule a name that begins with another type, and `./scripts/check.sh` passes.
