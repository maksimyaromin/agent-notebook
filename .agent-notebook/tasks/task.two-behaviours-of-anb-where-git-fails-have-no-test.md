---
title: Two behaviours of anb where git fails have no test
author: Maksim Yaromin
created: 2026-12-09
---
Where git fails in a repository, the session-start text ends with lines that quote git's error, and `docs/documentation/what-a-session-receives.md` says these lines are never cut to fit the limit. The only test of that is the catalog snapshot in `crates/anb/tests/catalog.rs`, which renders the text with a cap of 600 characters; the tests under `a_repository_where_git_fails` in `crates/anb/tests/commands/hook.rs` use a few short rules that never reach the cap. `anb show` reads no history where git fails, and `show_answers_after_a_warning` in `crates/anb/tests/commands/git_fails.rs` checks only the exit code and the warning.

The cap is applied in `catalog::hook_session_start`, which the hook's session start in `crates/anb/src/cli.rs` calls with the git lines. `project_view` in `crates/anb/src/cli.rs` passes `NoHistory` to `view` when git fails.

The fix: a hook test where git fails and the rules exceed the cap, which finds git's lines whole at the end of the text, and a `show` test where git fails on a record whose bound lines have changed, which finds no commit named in the reply. The work is scheduled after the release that ships format 2. Done when both tests exist and each fails on a build without the behaviour it covers.
