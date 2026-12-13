---
title: Six frictions a repository met in its first sessions on 0.30.0
author: Maksim Yaromin
agent: claude-code
assignee: Maksim Yaromin
created: 2026-12-13
---
A team moved a large repository onto 0.30.0 and ran agent sessions against that setup. Six things got in the way, and each is either fixed here or answered with what the repository's setup does instead.

1. `anb context <directory>` printed the rules whose patterns match the directory's own path and left out the decisions bound to lines of files under it. A session that planned a change of that directory ran this command, received no decision, and proposed a change against one.
2. The repository's hook entries run `anb hook` behind `command -v anb`, so that a colleague without anb gets no failed hook. `anb setup --check` reports those entries as missing, and `anb setup` would write bare entries beside them.
3. With `delivery.rules = "native"`, every session start said that the link to the global notebook's rules was missing from the session's configuration directory, while the global notebook held no rule. Several sessions repeated the line to the person as an open question of their task. task.a-clone-without-setup-reports-a-missing-rules-link describes the same line in a fresh clone.
4. `anb add decision "<title>" --path ...` without `--body` wrote a decision with an empty body and said nothing about it. The skill's table of writing commands shows `anb add` without `--body`, and the session followed it.
5. A session asked to reword existing records wrote each again with `--supersedes`, which gives the record a new name and the date of the rewrite. The repository denies its agents every edit of a file under `.agent-notebook/`.
6. The first-touch text ends "Read it before you change what it describes". A session that explained the code it had touched did not open the decision, and answered without its reason.

Done when each of the six has a test or a measurement behind its fix, or a written reason why the tool stays as it is, and a release carries the fixes.
- 2026-12-13 Maksim Yaromin/claude-code: Fixed five in the tool and answered the sixth in the documentation. 1: a directory given to `anb context` or `anb list --path` stands for the files under it, through `Scope` in the Core. 2: setup takes a hook entry as its own when its command names `anb hook` anywhere in a shell line, keeps the first such entry of each event and matcher, and adds entries only for the moments none serves. 3: the session-start line counts a missing rules link only when a rule stands behind it. 4: the reply to a rule or a decision added without a body says so, the JSON reply has `empty_body`, and the skill shows `anb add` with `--body`. 5: no command was added; the skill and the Records page now say that a record's text is changed in its file and what `--supersedes` is for, and a repository that denies its agents those edits can ask for each one instead. 6: the first-touch text ends "Read it before you change or explain what it describes". Measured on twenty sessions that were asked how a piece of code works, with a decision bound to that code: 1 of 10 opened the decision under the old sentence, 6 of 10 under the new one.
- 2026-12-13 Maksim Yaromin/claude-code: One smoke check by another model re-read the diff and found no failing claim. Fixed from it: the comment on `hook_call` now says that an unquoted mention such as `echo anb hook` counts as a call, the JSON field has its test, and two sentences of the changelog entry were made exact. Left as they are: a Windows path to `anb.exe` is not read as anb's entry, as before this change, and the words after the call run to the end of the line.
- 2026-12-13 Maksim Yaromin/claude-code: Done in 0.30.1. Five of the six are fixed in the tool, each with a test that failed on 0.30.0, and the first-touch sentence with a measurement as well. The sixth stays as it is: a record's text is changed in its file, which the skill and the Records page now say.
