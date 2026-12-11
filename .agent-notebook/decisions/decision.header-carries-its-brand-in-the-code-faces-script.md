---
title: Header carries its project brand as live text in the code face's script
author: Maksim Yaromin
created: 2026-12-11
supersedes: decision.header-carries-its-project-brand-as-an-inline-mark-and-live-text
paths:
  - apps/docs/src/components/SiteTitle.astro
  - path: apps/docs/src/styles/content.css#L584-L626
    checksum: 13a9f6a4f0378947
  - path: apps/docs/src/styles/frame.css#L40-L54
    checksum: 18d044cb3ff8f401
  - path: apps/docs/src/styles/frame.css#L549-L557
    checksum: 0c04aa6008628348
---
The link to the front page is the project's brand as live text: the lockup `supolka(anb)` with a cursor, the same at every width, set in the code face's semibold italic at 1.5rem on a line of 2rem, drawn in by 0.025 em, with its script letterforms and ligatures, the owner in blue, the parentheses in `overlay-2`, the project's word in peach and the cursor in rosewater. The header carries no mark, and no width trades the lockup for another. The lockup starts the header's bar, which is as wide as the text column and 5rem high at every width, `--sl-nav-height` in `theme.css`, which the frame's offsets, the outline's bar and the menu read. Live text in the site's own face shows every visitor the same letters, where the brand's SVG as an image would fall back to whatever faces the visitor has installed. In a window narrower than 22.5rem the menu's button shows its icon alone, so the lockup, the search and the button fit a bar 320 pixels wide. The fallback is not emboldened or slanted by the browser. `tools/docs/browsers.mjs` fails a link or button of the header whose content is wider than its box or that an ancestor cuts, with the site's faces in use on every page and with every font file refused on two pages at each width. The link's accessible name is the site's title.
