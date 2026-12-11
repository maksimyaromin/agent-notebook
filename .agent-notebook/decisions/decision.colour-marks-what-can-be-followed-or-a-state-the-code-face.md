---
title: Colour marks what can be followed or a state, the code face literal text, and italic a voice
author: Maksim Yaromin
created: 2026-12-11
supersedes: decision.the-palette-and-its-two-themes-meet-a-contrast-of-4-5-for-every
paths:
  - path: apps/docs/src/styles/theme.css#L1-L57
    checksum: 1fe0bb0f771fd1e6
  - path: apps/docs/src/styles/content.css#L42-L62
    checksum: 06939fec8683ef71
  - apps/docs/src/code-theme.js
---
Colour, the code face and italic each mean one thing on every page. Words are set in the palette's greys: `text` for what is read, values and code included, `subtext` for what supports it, `muted` for labels. Blue marks only what can be followed or where the reader is: a link, the open page in the menu and the outline, focus. Green, peach and red appear only where the content has that state: the tone of a tip, a caution or a danger (a plain note has none), and the added and removed lines of a diff. Inside a code block two roles carry a hue, values in green and names, keys and keywords in lavender, with comments and punctuation quieter, from `src/code-theme.js`. The brand's lockup takes blue, peach and rosewater, and no text of a page does. The code face is for literal text, what a reader types or a program prints; labels, headings, menus, table headings, buttons and the outline's label are the text face. Italic is only emphasis a writer marks and a quotation, in the text face's italic; code is never italic, and the code face's script letterforms appear only in the lockup. Reference pages are a quarter to a half code and labels, so a device that is a rare accent in an essay became a quarter of the page when it was set on every label and every name, and the page read as many colours and faces with no rule a reader could see; the documentation sites held up as models set code upright in the text colour and keep one hue for links. Every pair of a text colour and its ground reaches a contrast of 4.5 in both themes; in the light theme `peach` and `overlay-0` sit darker than the set would place them, `muted` equals `overlay-0`, and the lockup's cursor is rosewater drawn darker. `tools/docs/browsers.mjs` measures the pairs, the lockup's four colours included.
