---
title: The bad-value refusal of anb add points at a file it never wrote and counts one value instead of naming it
author: Maksim Yaromin
created: 2026-12-09
---
In a repository whose settings declare `[fields.priority]` on tasks with the values p0, p1, p2 and p3, `anb add task "Ship it" --field priority=p9` exits 2 and writes nothing, and its refusal reads `error[bad-value]: priority cannot be "p9"`, `--> .agent-notebook/tasks/task.ship-it.md:5:11` and `= note: expected one of p0, p1, p2 and 1 more`. The file it points at does not exist. The `bad-value` refusal for a tag, as `docs/documentation/messages.md` shows it, has no location line. The list of values shows three and counts the fourth, so the reader has to open the settings to learn one word that would have fitted in the line. Setting `messages.max-items = 10` in `local/config.toml` changes nothing, and `docs/documentation/settings.md` says that setting covers places and commits.

`add` in `crates/anb-core/src/write.rs` composes the record and, on a problem, places the message with `first` at `record_path`, the file the command would have written. The list comes from `joined` in `crates/anb/src/catalog.rs`, which keeps `SHOWN` items, three, and counts the rest.

To decide: whether a refusal of `add` names a place in a file that was never written, or names the field and the value without a location as the tag refusal does; and whether a list of values is shortened when the count would replace a single item, or shortened at all for declared values. The work is scheduled after the release that ships format 2. Done when the refusal of `add` names no file that does not exist, the list follows the chosen rule, and a test covers a field with four values.
