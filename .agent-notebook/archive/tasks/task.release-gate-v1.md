---
title: Release gate v1
author: Maksim Yaromin
agent: claude-code
created: 2026-08-29
tags: gate
blocked-by: task.milestone-self-host-switch, task.skill-from-help-ci-drift-check, task.npm-distribution, task.cli-decide-note-ask-answer, task.cli-check-archive-edit-search-overview, task.gate-final-cli-name, task.why-rust-dossier-release-gate, task.git-reconciliation, task.github-dev-flow-actions-ci-fmt-clippy-te, task.global-notebook, task.skills, task.readme-the-page-a-stranger-reads-first, task.docs-site-full-usable-published-on, task.agents-md-rewritten-for-a-public, task.skills-common-mistakes-that-are-real-and
closed: 2026-09-06
links:
  - note.report-release-gate-v1
---

Full Definition of Done: anb self-hosts its own development; SessionStart hooks deliver Status within Budget in Claude Code and Codex; negative corpus green; npx zero-install works; README/docs published; skill CI-checked; why-Rust answers recorded.
- 2026-09-05 Maksim Yaromin: Marathon of 2026-09-05 done: every child closed, main green on CI, docs and Pages. The hub's acceptance close is the release itself and stays with the maintainer: the Cloudflare secrets and the domain, the tag v0.1.0, the first npm publish with scripts/release/publish.sh, the Trusted Publisher, the repository's visibility, the ruleset.
- 2026-09-05 Maksim Yaromin: Documentation site live: Cloudflare Pages project agent-notebook deploys from pages.yml on every push to main that touches the book; custom domain agent-notebook.supolka.dev attached with a proxied CNAME and serving.
- 2026-09-05 Maksim Yaromin: Published: GitHub release anb v2026.09.05 with one archive per platform and SHA256SUMS; @supolka/agent-notebook 0.1.0 and its five platform packages on npm, public; npx -y @supolka/agent-notebook answers anb 0.1.0 from an empty directory. Left: the Trusted Publisher on npm for the six packages, RELEASE_DRY_RUN=false, the repository's visibility, the main ruleset.
- 2026-09-05 Maksim Yaromin: Release chain proven end to end: the tag v2026.09.06 built every platform, created the GitHub release with archives and SHA256SUMS, and published the six packages at 0.1.1 through npm trusted publishing with no token. RELEASE_DRY_RUN is false; a Trusted Publisher is set on each package.
- 2026-09-06 Maksim Yaromin: The project's mark is in place where a stranger meets it: the lockup at the top of the README, the mark beside the site title, favicon.svg with raster and home-screen fallbacks. The kit's files carried an embedded provenance manifest; every copy in the repository has it stripped, byte for byte the same drawing.
