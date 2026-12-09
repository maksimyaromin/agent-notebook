---
title: The first-touch text promises anb check --fix for lines that moved into several files
author: Maksim Yaromin
created: 2026-12-09
---
Reproduced on the webhook fixture: the seven lines of `next` that the retry decision is bound to are moved out of `src/retry.ts`, one copy into `src/retry-a.ts` and one into `src/retry-b.ts`, and committed. `anb hook --agent claude-code` on a `Read` of `src/retry.ts` names the decision with the line "The code it is bound to has moved. `anb check --fix` rewrites the binding." `anb check --fix` then rewrites nothing and exits 1 with "error[moved]: the bound lines are in 2 files", whose help is `anb bind ... --replace src/retry.ts#L5-L11`. An agent that follows the hook's line runs a command that cannot do what the line says.

`touch_lines` in `crates/anb/src/catalog.rs` prints one line for every `BindingStatus::Moved`, and `crates/anb-core/src/context.rs` gives that status for every `Message::Moved`, whether it names one new place or several. `moved` in the same catalog gives the check's help by case: `anb check --fix` for one place, `anb bind --replace` for several.

The fix: the first-touch line follows the same cases as the check's help, so lines found in several places send the agent to `anb bind`. The work is scheduled after the release that ships format 2. Done when a hook test on lines found in two files shows the line that names `anb bind`, and the test for one new place still shows `anb check --fix`.
