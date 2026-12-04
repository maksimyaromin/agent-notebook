---
title: Where does a report proof live so a fresh clone can reach it?
author: Maksim Yaromin
agent: claude-code
created: 2026-08-29
task: task.milestone-self-host-switch
tags: question
links:
  - decision.close-proofs-are-equals-default-note
---

Closed records committed in the notebook carry report proofs pointing into git-ignored .tmp (the self-host migration imported ten of them); a fresh clone reads a proof path it cannot open, and close accepts any string unverified. Candidate answers: prefer --sha/--pr once commits exist (git-reachable, self-contained), give the notebook its own committed artifacts area for reports, or rule that report proofs are machine-local by convention and say so in the docs.
