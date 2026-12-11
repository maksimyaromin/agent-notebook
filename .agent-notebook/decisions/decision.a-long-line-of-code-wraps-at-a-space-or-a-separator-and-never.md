---
title: A long line of code wraps at a space or a separator and never scrolls
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/src/styles/content.css#L450-L539
    checksum: 090adf48baac802b
  - path: apps/docs/src/code-kinds.js#L66-L164
    checksum: 14cbf21829af4996
  - path: apps/docs/src/code-kinds.js#L169-L172
    checksum: 15db3a3d4d7bfd22
  - path: apps/docs/src/code-kinds.js#L218-L221
    checksum: 0437924caebfd59e
---
Every code block wraps a line wider than the column, so a reader reads every character without scrolling the block sideways, a row is filled before the next begins, and a word of up to 31 characters is never split where a row could hold it whole. The build cannot know how wide a row will be, so 31 is fixed: a row of a code block at a window 390 pixels wide holds 33.9 characters of the code face at 0.8125 rem, which leaves 31.4 after the two that start a continuation and half a character to spare. The build sets each word of up to 31 characters as an inline block no wider than a row, its parts after a slash, a comma, a colon that no digit follows, or an equals sign as blocks inside it, and their parts after a hyphen, a dot or an underscore as blocks inside those. A word that fits goes to the next row whole, so an option keeps its dashes with its name, a comma stays with the word before it and a line and column stay with their file. A longer word flows as text from where its line puts it, right after the word before it: its parts of up to 31 characters are blocks, a longer part flows the same way at its hyphens, and a run of letters and digits breaks only where its row ends. A block of several rows is a rectangle that leaves the rest of its first row empty, which is why a longer word is not one. None of it adds a character to the copied text. A rule that kept a word on one row by the width of its block would need a container query, and Firefox left a line broken after such a query had changed on a page opened from another, so each word gets a box instead.

Each continuation of a line starts two characters right of the line's first character: after its indentation and the lines of a drawn file tree, after the `$ ` of a command, or after the line number of a listing `cat -n` printed. Where a row starting there could not hold a block of the line that a row can hold, the continuation starts as far right as still holds it, and never less than two characters into the block: a whole word reads better than a deep indent. Output keeps the layout it was printed with, a file tree still reads as a tree, and the indent alone tells a continuation from a new line. A request wraps as a paragraph, its words kept whole the same way. `tools/docs/browsers.mjs` fails a block that scrolls sideways, a word of up to 31 characters a continuation row could hold that is split across rows, a longer word that starts a new row while its first part fits the row before, a row that ends in the dashes of an option or in a colon before a digit, a row that begins with a comma, a continuation that starts left of where it may (the width of a character read from the longest run of one text node on a row, since the boxes of a row's words overlap by half a pixel), and, at three widths, a line that continues inside a short word.
