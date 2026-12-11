---
title: Code shows every typed character as itself, with no ligature
author: Maksim Yaromin
created: 2026-12-11
paths:
  - path: apps/docs/src/styles/content.css#L29-L40
    checksum: 036ab31886e5986a
---
Every element of code (inline code, every kind of block, code in a table) and the brand's lockup in the header set `font-variant-ligatures: none`, so no two characters are drawn as one glyph. A reader of a reference types what the code shows; with the code face's ligatures on, `!==`, `>=`, `<!--` and the hyphens of `anb-<tag>-<platform>.tar.gz` were drawn as arrows and long strokes that nobody can type. The script letterforms of the lockup are a stylistic set of the code face, its own letters and not a ligature. `tools/docs/browsers.mjs` fails a page where any `code`, `pre`, `kbd` or `samp` element, or the lockup, computes another value.
