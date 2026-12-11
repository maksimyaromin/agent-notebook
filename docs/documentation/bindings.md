---
title: Bindings
description: 'What a binding promises, what the checksum of bound lines ignores, how moved lines are found again, the statuses a binding can have, what git adds, and the exact definition for a second implementation.'
---

A binding ties a record to the code it's about. It decides where the record is delivered: the first time in a session the agent works with a bound file, it gets the record's title. It also lets `anb check` notice a change: when bound lines change, the check fails until someone binds the record again, edits it, supersedes it or archives it.

A binding is one item in a record's `paths`, and each one makes a promise that `anb check` can test. A path or a pattern promises that it matches at least one file. Lines with a checksum promise that lines with that checksum still exist in that file. When the promise is broken, the binding fails as `moved`, `modified` or `deleted`, and each of those is an error.

## Paths and lines

A binding names either lines of a file or whole files, and the webhook service's notebook has one of each. Its decision is bound to the lines of the function that decides what happens after an attempt, and its rule to whole files:

```yaml
paths:
  - path: src/retry.ts#L5-L11
    checksum: "0084667801219880"
```

```yaml
paths:
  - src/deliver.ts
  - src/sign.ts
```

| Form | Written as | Promises | Checked by |
|---|---|---|---|
| a path or a pattern | a string | it matches at least one file | a match against the files git lists |
| lines of one file | a mapping of `path` and `checksum` | lines with this checksum exist in that file | the checksum, then a search ([Finding lines again](#finding-lines-again)) |

`#L5-L11` is the same fragment GitHub puts in a link to those lines, and `#L5` names a single line. You write the path and the lines, and `anb` writes the checksum, sixteen lowercase hexadecimal digits. The record holds no copy of the code and no revision.

A binding to a whole file says nothing about the file's contents. `src/sign.ts` passes as long as the file exists, whatever changes inside it. Only lines with a checksum notice a change of content.

Either form also says where the record is delivered. The first time in a session the agent works with a file that the pattern matches, or with the file the lines are in, the first-touch text lists a rule or a decision by its title, and counts a note along with the command that lists it. [What a session receives](what-a-session-receives.md#at-first-touch-of-a-file) says what counts as working with a file in each agent. A rule takes patterns only, because its paths say where it applies and Claude Code reads them as patterns too. Lines on a rule are refused with `rule-with-lines`: a statement that depends on particular lines is a decision.

## Patterns

A pattern is relative to the root of the repository and uses `/` as its separator. The syntax is the one Claude Code reads in the `paths` of a rule file: a `.gitignore` line without negation, with brace expansion.

| Pattern | Matches |
|---|---|
| `src/retry.ts` | that file |
| `src/**` | every file under `src/` |
| `src/*.ts` | `.ts` files directly in `src/` |
| `*.md` | `.md` files anywhere in the repository |
| `/*.md` | `.md` files in the root |
| `src/**/*.{ts,tsx}` | both extensions, at any depth under `src/` |

Give `anb add --path` or `anb bind` a directory, and they append `/**`. In the file, a pattern that begins with `*`, `[` or `{` is written in double quotes, because YAML reads those characters at the start of a value as its own syntax.

## Refused when written

`anb add --path` and `anb bind` refuse a binding that couldn't be checked later, and when they refuse, they write nothing:

| Refusal | When |
|---|---|
| `ambiguous-lines` | the lines occur more than once in their file; a wider range tells them apart |
| `bad-range` | the range runs past the end of the file, or holds only blank lines |
| `no-path` | the file does not exist |
| `no-match` | the pattern matches no file |
| `not-text` | the binding has lines and the file has a zero byte in its first 8,000 bytes; the file itself can still be bound without lines |
| `outside` | the path leads outside the repository, or into `.agent-notebook/` |
| `rule-with-lines` | the record is a rule and the binding has lines |

Before they compute the checksum, both commands trim the range so that it starts and ends on a line with text.

A binding you write by hand doesn't go through these refusals, and the check catches it instead: lines without a checksum are `no-checksum`, and a pattern that ends in a slash is `bad-binding`. [Check](check.md#repairs-that-need-no-judgement) says which of them `anb check --fix` repairs. A URL in `paths` is `bad-binding` too, and belongs in `links` ([Records](records.md#references-and-links)).

## What a checksum ignores

The checksum covers every character of the bound lines except line endings, whitespace at the end of a line, and indentation that the whole range shares. So a binding still passes after these changes:

- lines are added or removed above the range, and its line numbers shift;
- the range moves to another place in the file or to another file (the second is reported as `moved`);
- the whole range is indented or dedented together, as when a function moves into a class or a block;
- line endings change between LF and CRLF, or an editor strips trailing whitespace.

Any other change gives a different checksum: a changed token, a changed comment, different spacing inside a line, a line joined or split, a blank line inserted, one line indented differently from its neighbours. That last case matters in Python, YAML and Makefiles, where a single line's indentation changes the meaning. The checksum knows nothing about programming languages, so it treats all of these as changes, including the ones a compiler wouldn't care about. A change that only re-aligns columns is still `modified`, and a person or an agent confirms the record with one `anb bind`. [Measurements](../sources/measurements.md#how-strict-a-bindings-checksum-is) shows how often that happened in the history of two code bases.

## Finding lines again

When the checksum doesn't match at the recorded lines, the check searches before it reports anything. It starts in the same file, looking for a window of the same number of lines with the same checksum. If it finds one, the lines have only shifted, and the binding passes. The record keeps its old line numbers until they are rewritten ([Check](check.md#repairs-that-need-no-judgement) covers `anb check --fix`). If several windows match, the one nearest the recorded lines counts. If the file has no match, the check searches the other files, and a match there makes the binding `moved`, with the new place named in the report.

The search covers the files git lists, tracked and untracked but not ignored. It skips `.agent-notebook/` and any file with a zero byte in its first 8,000 bytes. It runs only for bindings that failed in place, so a passing check never pays for it. [Measurements](../sources/measurements.md#search-for-moved-lines) has its cost on a large repository.

## Statuses

| Status | Meaning | Level |
|---|---|---|
| `unchanged` | the bound text is in the bound file, or the pattern matches a file | passes and prints nothing |
| `moved` | the bound text, or the bound file, is at another path | error |
| `modified` | the bound file exists and the bound text is not anywhere | error |
| `deleted` | neither the bound file nor the bound text exists, or the pattern matches no file | error |

For lines, the check reads the recorded range and then searches as described above. If the text is nowhere and the file still exists, the status is `modified`. If the file is gone, the check asks git whether it was renamed: a renamed file gives `modified` with its new path, and anything else gives `deleted`. For a pattern that matches nothing, it asks git whether the file or the directory was renamed: a rename gives `moved`, and anything else `deleted`.

`moved` is an error because the path in a binding is also where the record is delivered, and a path that no longer exists delivers nothing. Fixing it takes no judgement, and [Check](check.md#repairs-that-need-no-judgement) says when `anb check --fix` rewrites it. `modified` and `deleted` need a person or an agent to read the record and decide. [When a check fails](../daily-work/when-a-check-fails.md#bind-edit-supersede-or-archive) is about that choice, and [Messages](messages.md#diagnostics) has the text of each diagnostic.

Imke Thornapple's change makes the service honour `Retry-After` on a 429 or a 503. It changes the signature of `next` and adds a branch inside the bound lines, so the decision's checksum can't be found anywhere in the repository:

<!-- fixture: webhook-delivery -->
<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: c1032da (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 45b79c1 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
```

A binding to a whole file fails when the file is renamed. Here `src/sign.ts` becomes `src/signature.ts`:

<!-- fixture: webhook-delivery -->
<!-- run: git mv src/sign.ts src/signature.ts && git commit -qm "Rename sign.ts to signature.ts" -->

<!-- output -->
```text
$ anb check
error[moved]: the bound file was renamed
 --> .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md:7:5
  |
7 |   - src/sign.ts
  |     ^^^^^^^^^^^ now src/signature.ts
  |
  = note: renamed in 3215a21 (Alice Baker, 2026-12-01), 100% similar
  = help: `anb check --fix` rewrites the path; read the rule first if the rename changed what it covers

     Summary 4 records, 3 bindings: 1 error, 0 warnings
             1 error can be fixed with `anb check --fix`
```

## What git adds

Whether a binding passes never depends on history. The files in the working tree decide that, and history only explains a failure. For changed lines, the check names the commits that touched the file since the record was last written (the first few, with a count of the rest; `messages.max-items` sets how many) and prints the `git diff` command that shows the change. For a missing path, it names the commit that renamed or deleted it, and follows a rename on to the next one.

Without history, which means no git or a shallow clone, a failing binding gets the same status and the report names no commit. A pattern whose file has gone is then `deleted`, because a rename can't be told apart from a deletion. [Check](check.md#in-ci) says how much history the CI job from `anb setup` fetches and what the check prints there.

## What a binding does not claim

A binding says that the text it cites hasn't changed. It doesn't say that the record is still true. A callee, a type or a configuration value outside the bound lines can make a decision false without touching them, and no check of content can see that. The author chooses which lines to bind, and a second binding covers a second place. [Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md#which-lines-to-bind) is about that choice.

## Exact definition

A second implementation that follows these steps produces the same digits as `anb`.

The input is the bytes of a file and a range of lines `first..last`, numbered from 1 and separated by LF.

1. From each line of the range, remove trailing spaces, tabs and carriage returns. A line that is then empty is blank. The first and the last line of the range are not blank.
2. Split each non-blank line into its indentation `w`, the leading run of spaces and tabs, and its text `t`.
3. Give each non-blank line a step that compares `w` with `u`, the indentation of the previous non-blank line of the range:
   - the first line of the range: `=`
   - `w` equals `u`: `=`
   - `w` extends `u`: `>` followed by the added characters
   - `u` extends `w`: `<` followed by the removed characters
   - otherwise: `!` followed by `w`
4. The value of a non-blank line is the first eight bytes of SHA-256 over the step, one zero byte and `t`, read as a big-endian integer and reduced modulo `p = 2^61 − 1`. The value of a blank line is the same over the empty input: 265928168328403995.
5. The checksum of the range is `v1·B^(n−1) + v2·B^(n−2) + … + vn` modulo `p`, where `B = 145813207840665506`, the first eight bytes of SHA-256 over the ASCII text `agent-notebook/2`, read the same way. The format version is therefore part of every checksum.
6. Write the result as sixteen lowercase hexadecimal digits.

Because of step 3, indentation that the range shares doesn't affect the checksum, and a single line's indentation does. Where spaces and tabs are mixed in an order that makes neither indentation extend the other, step 3 writes the absolute indentation, and a shared shift then changes the checksum. Step 5 is a Karp-Rabin fingerprint. Moving a window down one line costs one multiplication, one subtraction and one addition, so a single pass over a file tests every window of one length against every wanted checksum of that length. Two different ranges of equal length collide with a probability of about `1/p`.

The checksum is built to catch accidental change. The check doesn't detect a checksum rewritten by hand: it compares the code with whatever checksum the record holds, so a checksum that someone computed for changed lines passes. The rewrite shows as a changed line in the record's diff, where a reviewer sees it.

To test an implementation, use the conformance vectors in [`crates/anb-core/tests/vectors/`](https://github.com/maksimyaromin/agent-notebook/tree/main/crates/anb-core/tests/vectors). Each table is tab-separated, a line that begins with `#` is a comment, and every file a row names is in the same directory, kept byte for byte by its `.gitattributes`.

| Table | A row holds | An implementation passes when |
|---|---|---|
| `checksums.tsv` | a file, the first and last line of a range, and a checksum | it computes that checksum for those lines |
| `locations.tsv` | a file, a window length, a wanted checksum, and the first line of every window that has it | its search finds those windows and no other |
| `patterns.tsv` | a pattern, a path from the root, and `yes` or `no` | the pattern matches the path exactly when the row says `yes` |

A short range from a Rust file in `checksums.tsv` pins down the cases of [What a checksum ignores](#what-a-checksum-ignores):

| Change to the range | Checksum |
|---|---|
| none | `0e574e0c0e6a14d3` |
| all indented by four spaces, or by a tab | `0e574e0c0e6a14d3` |
| CRLF line endings | `0e574e0c0e6a14d3` |
| two lines inserted above, so the range is lines 3 to 9 | `0e574e0c0e6a14d3` |
| `from_secs(2)` becomes `from_secs(5)` | `0ac859eabf68986d` |
| one line alone indented by four spaces | `04ca0fd0e7383111` |
| a second space before each `=` | `1d88b55b8ed39a82` |
| a second blank line inside the range | `15e4004c36904239` |
