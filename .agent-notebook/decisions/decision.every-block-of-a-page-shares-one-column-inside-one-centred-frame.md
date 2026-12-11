---
title: Every block of a page shares one column inside one centred frame
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/src/styles/theme.css#L145-L158
    checksum: 0223f16260e4a625
---
Paragraphs, lists, tables, code blocks and requests all take the full width of one text column, so a page has one left edge and one right edge. The menu, the column and the outline sit in a frame no wider than 90rem that centres in a wider window. Blocks of different widths on one page read as a heap; `tools/docs/browsers.mjs` fails a block that leaves either edge of the column.
