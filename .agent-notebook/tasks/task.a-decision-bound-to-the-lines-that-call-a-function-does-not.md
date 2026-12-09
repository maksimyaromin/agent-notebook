---
title: A decision bound to the lines that call a function does not arrive in the function's own file
author: Maksim Yaromin
created: 2026-12-09
---
In a repository where `src/retry.ts` calls `parseRetryAfter` and the function lives in `src/retry-after.ts`, a decision about the function's one-day cap was bound to the four lines of `src/retry.ts` that call it. Reproduced on the webhook fixture under `scripts/docs-fixtures/`: apply `retry-after.patch`, move `parseRetryAfter` and its cap into `src/retry-after.ts`, import it in `src/retry.ts`, and add the cap's decision bound to the lines of `next` that call it. `anb context src/retry-after.ts` prints nothing and exits 0, and `anb hook --agent claude-code` on a `Read` of `src/retry-after.ts` prints nothing. The same hook on `src/retry.ts` names both decisions bound there. In a recorded Codex session on such a repository, the agent read and changed `src/retry-after.ts` and its test, no hook brought the decision, and the agent found it only because it searched with `anb list`.

`context::touch` in `crates/anb-core/src/context.rs` brings the records that `Notebook::bound_to` in `crates/anb-core/src/notebook.rs` returns for the touched path, and a binding names only the file it was written against. The front page and `docs/documentation/what-a-session-receives.md` state the limit: a decision comes with its file, and one bound to a file the agent never works with arrives only when the agent looks it up.

To decide: whether the tool does anything when the lines a decision is bound to call into another file, and if so what. This is a question of design, and no design is proposed yet. The work is scheduled after the release that ships format 2. Done when the choice is recorded as a decision and, if it changes what a session receives, a test covers the case above.
