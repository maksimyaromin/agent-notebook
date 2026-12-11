---
title: Code is drawn in the code face's script with its ligatures, and code in a heading is upright
author: Maksim Yaromin
created: 2026-12-11
supersedes: decision.code-shows-every-typed-character-as-itself-with-no-ligature
paths:
  - path: apps/docs/src/code-face/face.css#L22-L31
    checksum: 01840439f61b3616
  - path: apps/docs/src/code-face/face.css#L57-L65
    checksum: 0a2dfe249d0fead3
  - path: apps/docs/src/styles/prose.css#L165-L187
    checksum: 128fad278f59090b
  - path: apps/docs/src/styles/content.css#L81-L94
    checksum: 01a5be867c434aa8
---
Inline code is the code face's italic at 0.875 em of the text around it, in `peach` on no ground and at the weight of the text around it, with the features `ss02`, `calt` and `liga`: the italic's script letterforms and the face's ligatures. In a link, a quotation or the heading of a table it takes the colour around it. Every token of a code block carries the same features, so a token the syntax themes set in italic (a comment, a parameter, some keywords) is drawn in the script, and the face joins the sequences it has a ligature for. On the pages of this site those are `-->`, `->`, `<-`, `<--`, `<!--`, `>-`, `-<`, `>-<`, `==`, `===`, `!=`, `!==`, `>=` and `<=`; a joined sequence is as wide as its characters, so a row of code keeps its grid and the number of characters it holds. A key and the brand's lockup in the header carry the same features. Code in a heading is the heading's text set in the code face: upright, at the heading's size and in its colour, with no feature turned on. `face.css` holds the sizes and the features once, as `--code-size-inline`, `--code-size-block` and `--code-script`. `tools/docs/browsers.mjs` fails a page where an element of code outside a heading, a row of a code block, a key or the lockup computes other features or turns ligatures off.
