---
title: A name in backticks is a quotation; a bare name is a reference
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.backticked-id-is-a-quotation
tags: core
paths:
  - path: crates/anb-core/src/notebook/mention.rs#L16-L23
    checksum: 092b06a40de0a26d
---
`check` reads every body and takes every word shaped like a record name as a reference, so a mention needs no registration and the Markdown stays the only source. Prose that talks about a name without referring to it puts the name in backticks: inside a code span or a fenced block a name is a quotation and refers to nothing.

Refusing an unknown name when a record is written was rejected. It would forbid a reference to a record not yet written, and it could not see a hand edit. A bare name that resolves to nothing is the warning `missing-mention`, which `check.deny` turns into an error for a team that wants one.
