---
title: The local date is worth its dependency
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.the-local-date-is-worth-its-dependency
tags: dependencies
paths:
  - path: Cargo.toml#L13
    checksum: 07a62b6881bc41fe
---
anb writes the date of a record and of a log entry in the local time zone, through jiff. Measured in August 2026, one `Zoned::now().date()` cost about 0.83 ms of a 3.26 ms command on an empty notebook, and jiff 198 KB of a 1.43 MB binary.

The cheaper ways each cost correctness or reach. Without jiff's time zone database, `TZ=Pacific/Midway anb add` writes tomorrow's date. Reading `/etc/localtime` by hand works on Unix only, and the npm packages ship a Windows binary. Revisit on new evidence: a platform where binary size decides, or a jiff release that no longer reads every zone file at first use.
