---
title: How could an agent record what is worth keeping without being asked?
author: Maksim Yaromin
created: 2026-12-09
---
The open question: how could an agent write what is worth keeping into the notebook without being asked, without the notebook turning into an auto memory?

An agent that nobody asks to write to the notebook writes nothing there. In the comparison with Claude Code's auto memory, a notebook nobody asked the agent to write to received no record in 4 of 4 first sessions. Unasked writes do happen. In one recipe session, Codex wrote a decision that nobody asked for. The maintainer considers silence the wanted behaviour, because the notebook must not fill with junk. Writing what is worth keeping without being asked would be better, if it can be done without the notebook becoming an auto memory.

The guidance an agent gets today is about how to write, not what to write. The skill lists the commands that write a record and says what each type of record holds. This repository's `AGENTS.md` says that progress goes into the task's log with `anb log`, that a task ends with `anb close --outcome`, and that a friction with the tool is a finding.

Claude Code's auto memory is the case to avoid becoming. In auto memory, Claude decides during a session what is worth keeping and saves it on one machine for one repository. The maintainer often works with auto memory off, and the documentation treats a notebook with auto memory off as a setup in its own right.

No answer is decided, and no change is defined yet.
