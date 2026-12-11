---
title: Colour is one palette in its own roles, and code stays upright unless one switch says otherwise
author: Maksim Yaromin
created: 2026-12-11
supersedes: decision.the-palette-and-its-two-themes-meet-a-contrast-of-4-5-for-every
paths:
  - path: apps/docs/src/styles/theme.css#L1-L55
    checksum: 01a7ad6fc0ec58a0
  - path: apps/docs/src/styles/content.css#L42-L62
    checksum: 118fb373328e67af
  - path: apps/docs/astro.config.mjs#L102-L156
    checksum: 1bd0229bcadd631d
  - apps/docs/src/code-face/letterforms.js
  - apps/docs/src/code-face/script.css
---
Every colour of the documentation is a token of one palette in the role that palette gives it, in both themes, with no value of its own but the shadow the header casts in the dark theme, black at 60 %: words in `text`, a lead and the entries of the menu and the outline in `subtext-0`, links and focus in `blue`, inline code in `peach` on no ground, labels in `overlay-0`, bullets and the header's quiet controls in `overlay-2`, hairlines of tables in `surface-1` and `surface-2`, a quotation in `subtext-1` on a `lavender` rule, the brand in blue, overlay-2, peach and rosewater. Code blocks are Expressive Code's Catppuccin Frappé and Latte with their own surfaces and syntax colours, a border of 1.5 pixels in `overlay-0`, a radius of 0.3rem, the editor tab and terminal title bar as Expressive Code draws them, its diff markers and the copy button's states; a line inside a frame takes the frame's border colour. What the palette has no component for is drawn as its nearest one: the open page in the menu as the current page of a pager, the menu and outline buttons of a phone and the front page's second button as one secondary control (`--secondary-fill` and `--secondary-hairline` in `theme.css`), a badge as a chip, a banner as the blue callout. An element under the pointer changes in its own colour (a lighter tint, a stronger hairline, the text colour) and never in another hue; the search box and the results of a search do the same, and the search dialog draws no blur or colour of its own. Italic stays out of code: inline code and syntax tokens are upright; `src/code-face/letterforms.js` set to `script` brings the code face's italic and its script letterforms back to both, and changes nothing else. Pairs the documentation adds reach a contrast of 4.5; pairs the palette gives under 4.5 in the light theme (inline code, the brand's word, parentheses and cursor, the heading anchor, the search words, the theme select, a pager's label and the copy feedback) are checked by `tools/docs/browsers.mjs` against the ratio they are given at.
