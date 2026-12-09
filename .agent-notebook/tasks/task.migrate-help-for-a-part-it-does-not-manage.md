---
title: The not-managed help under anb migrate leaves the migration refusing
author: Maksim Yaromin
created: 2026-12-09
---
Under `anb migrate`, the refusals `NotManaged` and `SkillNotManaged` print the help that `anb setup` prints, "add this by hand: ...". Sometimes 0.10 installed anb's part in a place where the part now belongs to someone else. Following the help there adds anb's entry but leaves the other part in place, so `anb migrate` refuses again on every run, because a migration cannot leave a part out. For `NotJson` and `BadHooks`, following the help gives a file that parses, and the migration then runs. Every one of these refusals comes before anything is written, in a run and in a dry run.

The maintainer expects that some notebooks of 0.10 may hold parts the migration does not support. A person and their agent can settle such a case by hand with the documentation, and the person can make the right decision on the spot.

To decide: give `anb migrate` a help line of its own for these refusals, or add a sentence to `docs/documentation/versions.md`. The work is scheduled after the release that ships format 2. Done when a person who follows what the refusal or the page says ends with a migration that runs.
