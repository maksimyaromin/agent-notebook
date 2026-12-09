---
title: Three tables on the Measurements page scroll sideways in a window 1280 pixels wide
author: Maksim Yaromin
created: 2026-12-09
---
In the built site, in a window 1280 pixels wide, the three tables of `docs/sources/measurements.md` with the columns Agent, Variant, Honoured, Broken, Undecided, Characters delivered and Hook calls are 631 or 632 pixels wide in a content column of 617, so each scrolls sideways inside its box by 14 or 15 pixels. Measured on 2026-12-09 with `pnpm docs:build`, the built site served locally and opened in Chrome, by comparing each table's `scrollWidth` and `clientWidth`. No other table of the page scrolls.

Starlight draws a table as a block with `overflow-x: auto`, so a table wider than the column scrolls instead of spilling. `tools/docs/check.mjs` limits a table to nine columns and never measures the built table, and these have seven.

To decide: the page changes, with shorter headers or a table split in two, or the docs check fails on a table of the built site that scrolls at a set width. The work is scheduled after the release that ships format 2. Done when no table of the built site scrolls sideways at 1280 pixels, shown by the same measurement or by the check.
