---
title: The Messages page has no example of a renamed directory
author: Maksim Yaromin
created: 2026-12-09
---
`moved` in `crates/anb/src/catalog.rs` prints one of four headlines: "the bound file was renamed", "the bound directory was renamed", "the bound lines are in another file" and "the bound lines are in N files". `docs/documentation/messages.md` and the skill's `references/messages.md` show three of them, and the directory form is missing. Reproduced on the webhook fixture: add a rule bound to `src/**`, commit, run `git mv src lib` and commit again. `anb check` prints "error[moved]: the bound directory was renamed" with the label "now lib/**". The form for several files is on the page with four places; with two or three it lists each place and has no "and N more" line, from the same text.

`./scripts/docs-reference.sh` renders the page from `references/messages.md`, and `crates/anb/src/skill/messages.rs` writes that file from its list of example messages. Its three `Message::Moved` examples rename a file through `renamed()` or rename nothing.

The fix: an example whose rename ends in `/**`, then the skill and the page rendered again. The work is scheduled after the release that ships format 2. Done when both messages pages show the directory form and `./scripts/check.sh` passes.
