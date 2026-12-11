---
title: The palette and its two themes meet a contrast of 4.5 for every pair of text colours
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/src/styles/theme.css#L1-L53
    checksum: 125ce4629433e7a1
  - path: apps/docs/src/styles/content.css#L455-L475
    checksum: 1671b9a625010a4a
---
The site has one palette in OKLCH, written as tokens for a dark theme and a light one, and every other colour of the site is taken from these tokens by role: text in `text`, a lead in `subtext-0`, links in `blue`, inline code in `peach`, labels in `overlay-0`, hairlines in `surface-1` and `surface-2`, the brand's inner word and cursor in `rosewater`, and a code block on the surface of the Catppuccin theme for its scheme. In the light theme `peach` sits at a lightness of 56 % and `overlay-0` at 52 %, darker than the set would otherwise place them, so text in them reaches a contrast of 4.5. The added and removed lines of a diff and the title of an aside are drawn from their tone towards the text colour for the same reason, and the copy tooltip is the page colour on the text colour. `tools/docs/browsers.mjs` measures, in both themes, body text, headings, muted text, links, inline code, labels, code and output in a block, a block's name, the open page and a section's name in the menu, the copy tooltip and a diff's lines, and fails under 4.5 or when a pair cannot be measured; no page has an aside, so its title is not measured.
