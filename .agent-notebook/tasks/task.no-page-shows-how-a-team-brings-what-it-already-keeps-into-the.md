---
title: No page shows how a team brings what it already keeps into the notebook
author: Maksim Yaromin
created: 2026-12-09
---
A team that sets up agent-notebook often already keeps conventions in `CLAUDE.md` or `AGENTS.md`, decisions in a docs folder and plans under a directory such as `specs/`. The documentation covers two cases. `docs/recipes/turn-your-projects-principles-into-rules.md` brings a Spec Kit constitution written before setup into rules with one message, and `docs/recipes/hold-a-push-until-a-person-confirms.md` records one decision from a docs folder by hand with `anb add decision --path`. No page says what happens to the conventions already in `CLAUDE.md` or `AGENTS.md` (which become rules, which stay there, whether a line stays in both), to a folder of many decisions, or to plans already written. Readers from outside the project who read the recipes asked for it: the recipe skips how a decision kept in a docs folder gets into the notebook.

The gap is in the documentation. `docs/start/beside-claude-md-agents-md-and-auto-memory.md` compares those files with the notebook, and `docs/daily-work/decide-what-stays.md` covers the records written from setup on; neither covers what exists before it.

To decide: a recipe of its own or a section of an existing page. Either rests on a recorded run on the webhook fixture with a `CLAUDE.md` that holds conventions, a docs folder with decisions about particular code and a plan under `specs/`, and one message that asks the agent to bring them in. The run has to show the rules and decisions the agent wrote, the lines each decision is bound to, what stayed in `CLAUDE.md` and the docs folder, a passing `anb check`, and what the next session starts with. The work is scheduled after the release that ships format 2. Done when the page exists, its output blocks are rendered from a fixture, and the run is on the Measurements page.
