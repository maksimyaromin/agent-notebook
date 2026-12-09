---
title: Text search matches words from their start; meaning is the agent's
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.search-matches-words-from-their-start
tags: cli
paths:
  - path: crates/anb-core/src/notebook.rs#L355-L361
    checksum: 0980a4b0b8d214f7
---
`anb list <text>` splits the text into parts, and a record matches when every part begins a word of its name or its title, ignoring case. `lock` finds `locks` and `locking`, and not `block`.

There is no semantic search. An embedding model would add a download or a network call, an index that drifts from the Markdown, and results that change with the model, while the agent that asks can judge meaning itself and search again with other words. Measured on this repository's notebook with the earlier substring match, `lock` matched 45 records, almost all of them through `block` and `blocked-by`.
