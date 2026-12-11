---
title: A table whose cells are sentences is written as entries
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/src/markdown/reading.js#L169-L225
    checksum: 09604dc0a0536225
  - path: apps/docs/src/markdown/reading.js#L15-L125
    checksum: 07f6dfe176d47f06
  - path: apps/docs/src/styles/content.css#L240-L423
    checksum: 0af83ab0aa231acc
  - path: apps/docs/src/styles/content.css#L231-L253
    checksum: 09223cd583f77a72
---
A fact with a label has one form wherever it appears: the label small and medium in the text face, in `overlay-0`, the value in the text, so the two differ by more than a tone. A reference entry an author writes as a list of `Label: value` items becomes a description list, and a table whose cells run to sentences (three columns or more, a cell after the first longer than 80 characters) becomes one entry per row, its first cell the entry's name and every other cell a labelled fact. In a column wider than 36rem the labels of one list or one table share a column and the values share the left edge beside it, a wrapped value included; in a narrower one each label stands above its value. Cells of sentences in a table of four or five columns ran to ten lines on a large monitor, and two layouts for one sort of fact on one screen read as a heap. In a narrow column every table of words is set as entries, and each cell, the first included, keeps its column's heading as its label, so a stacked table still says which value is which; an empty cell is left out. Tables of one page with the same heading row share one set of column widths, computed by the build from their longest cells, so reading down a page of them the columns keep their edges; no column of them is narrower than the longest piece of it that does not break (a name of inline code, an option and its value in the first column, or a word), counted against the narrowest column that still draws a table, so no name runs out of its cell.
