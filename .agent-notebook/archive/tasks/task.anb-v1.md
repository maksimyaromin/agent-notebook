---
title: anb v1
author: Maksim Yaromin
agent: claude-code
created: 2026-08-29
tags: epic
blocked-by: task.spike-storage-format, task.spike-record-model, task.spike-agent-interaction, task.rust-scaffold, task.core-grammar-parser-renderer, task.core-record-model-invariants, task.core-dependency-graph, task.core-status-budget, task.cli-task-cycle, task.cli-decide-note-ask-answer, task.cli-check-archive-edit-search-overview, task.setup-sessionstart-hooks, task.skill-from-help-ci-drift-check, task.npm-distribution, task.gate-final-cli-name, task.git-reconciliation, task.why-rust-dossier-release-gate, task.github-dev-flow-actions-ci-fmt-clippy-te, task.epic-pattern-scoped-queries-status-hub-g, task.release-gate-v1, task.milestone-self-host-switch, task.milestone-cli-complete, task.global-notebook, task.task-graph-visualization-for-fun, task.serialize-concurrent-mutations-on-a
closed: 2026-09-06
links:
  - note.report-anb-v1
---

The founding idea: ship anb v1 — a project's working memory as typed records with lifecycles, self-hosted, agent-operated through the CLI, released through the v1 Definition of Done gate. Every task of the plan is a child of this hub: the hub is blocked-by each of them and closes when the last one does. Children born from now on also carry from:<this hub>; the migrated ones predate the origin edge and only the future edit surface can add it retroactively.
