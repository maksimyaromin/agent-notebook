---
title: A table whose cells are sentences is written as entries
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/src/markdown/reading.js#L118-L174
    checksum: 1f7b94795728e4b7
  - path: apps/docs/src/markdown/reading.js#L13-L80
    checksum: 05daea0a9a71a65b
  - path: apps/docs/src/styles/content.css#L208-L377
    checksum: 1417c392115c203f
  - path: apps/docs/src/styles/content.css#L194-L196
    checksum: 034b4c6a5c7376ec
---
A fact with a label has one form wherever it appears: the label in the code face's small italic in the overlay colour, the value in the text, so the two differ by more than a tone. A reference entry an author writes as a list of `Label: value` items becomes a description list, and a table whose cells run to sentences (three columns or more, a cell after the first longer than 80 characters) becomes one entry per row, its first cell the entry's name and every other cell a labelled fact. In a column wider than 36rem the labels of one list or one table share a column and the values share the left edge beside it, a wrapped value included; in a narrower one each label stands above its value. Cells of sentences in a table of four or five columns ran to ten lines on a large monitor, and two layouts for one sort of fact on one screen read as a heap. In a narrow column every table of words is set as entries, and each cell, the first included, keeps its column's heading as its label, so a stacked table still says which value is which; an empty cell is left out. Tables of one page with the same heading row share one set of column widths, computed by the build from their longest cells, so reading down a page of them the columns keep their edges.
