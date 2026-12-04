---
title: npm distribution
author: Maksim Yaromin
agent: claude-code
created: 2026-08-29
tags: dist
blocked-by: task.cli-task-cycle, task.milestone-cli-complete, task.skills
closed: 2026-09-05
links:
  - note.report-npm-distribution
---

Package @supolka/agent-notebook shipping platform Rust binaries (esbuild/turbo distribution pattern; swc/biome as Rust precedents); npx -y works from zero.
- 2026-09-05 Maksim Yaromin: Built: the shim package @supolka/agent-notebook (bin/anb.js resolving one of five platform packages, forwarding argv, stdio and the exit code), five platform packages with os/cpu, scripts/release (check-versions, place-binary, fetch-binaries, publish), release.yml (five-runner build, publish job with dry-run gate and OIDC permission), docs/contributing/releasing.md. Verified: shim answers anb 0.1.0 and forwards a refusal's exit 1; publish.sh dry run green, the token read from its file; docs check green. Review running.
- 2026-09-05 Maksim Yaromin: Review: no must-fix; platform packages gained homepage. The maintainer's steps: push v0.1.0, fetch the run's binaries, publish.sh --publish with the OTP, then the Trusted Publisher and RELEASE_DRY_RUN=false.
