---
title: Header carries its project brand as an inline mark and live text in the code face's script
author: Maksim Yaromin
created: 2026-12-11
supersedes: decision.header-carries-its-project-brand-as-an-inline-mark-and-live-text
paths:
  - apps/docs/src/components/SiteTitle.astro
  - path: apps/docs/src/styles/content.css#L859-L933
    checksum: 1a8e56e50821afc9
  - path: apps/docs/src/code-face/face.css#L118-L140
    checksum: 18e06bcd9aae2f37
---
The link to the front page is the project's brand as its files in `apps/docs/public/brand/` draw it: the mark of three chevrons over a rule, drawn inline as SVG with the chevrons in the overlay colour and the rule in rosewater, and the lockup `supolka(agent-notebook)` with a cursor, set as live text in the code face's semibold italic with its script letterforms (the feature `ss02`), the owner in blue, the parentheses muted, the project's word in peach and the cursor in rosewater. It is the one place of the site the script letterforms and those hues appear, so the brand reads as a signature and no text of a page competes with it. Live text in the site's own face shows every visitor the same letters, where the brand's SVG as an image would fall back to whatever faces the visitor has installed. A container query on the title's box shows the full lockup where it fits beside search and the menu, the short lockup `supolka(anb)` where only that fits, and the mark alone below that, so the brand is whole at every width from 320 pixels and never clipped. The query counts each character of the lockup as 0.64 em, the advance of the code face and of its fallbacks, which are scaled to it, and half a pixel more, since an engine can round an advance to whole pixels; counted in `ch`, the query would be answered in whichever face was loaded at that moment. The fallback is not emboldened or slanted by the browser. `tools/docs/browsers.mjs` fails a link or button of the header whose content is wider than its box or that an ancestor cuts, with the site's faces in use on every page and with every font file refused on two pages at each width. The link's accessible name is the site's title.
