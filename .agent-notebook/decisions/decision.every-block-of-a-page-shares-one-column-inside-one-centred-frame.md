---
title: Every block of a page shares one column inside one centred frame
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/src/styles/frame.css#L1-L22
    checksum: 08b3ea6cad574bfb
  - path: apps/docs/src/styles/frame.css#L602-L658
    checksum: 15fb771a24b016cd
  - apps/docs/src/components/PageFrame.astro
---
Paragraphs, lists, tables, code blocks and requests all take the full width of one text column, so a page has one left edge and one right edge. The column is 40.879rem, about 68 characters of the text face, and the header's bar shares its edges. From 1262 pixels the column is centred and the menu and the outline stand in the margins beside it, 15rem wide and 2.5rem from it, with 1.5rem to spare at the window's edges. From 982 pixels the menu keeps its margin and the outline opens from a bar under the header; the column and the header's bar stand 8.75rem right of the window's centre, half the menu and its gap, so the menu, its gap and the column are centred together. Below that the menu opens from the header's button. Nothing caps the frame: a wider window gives its room to the margins. Blocks of different widths on one page read as a heap; `tools/docs/browsers.mjs` fails a block that leaves either edge of the column.
