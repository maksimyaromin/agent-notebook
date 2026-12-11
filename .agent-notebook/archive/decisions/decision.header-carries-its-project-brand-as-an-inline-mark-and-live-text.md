---
title: Header carries its project brand as an inline mark and live text
author: Maksim Yaromin
created: 2026-12-11
paths:
  - path: apps/docs/src/components/SiteTitle.astro#L1-L15
    checksum: 188ce8950ed967cb
  - path: apps/docs/src/styles/content.css#L860-L938
    checksum: 15a3374239a5e329
---
The link to the front page is the project's brand as its files in `apps/docs/public/brand/` draw it: the mark of three chevrons over a rule, drawn inline as SVG with the chevrons in the overlay colour and the rule in rosewater, and the lockup `supolka(agent-notebook)` with a cursor, set as live text in the site's code face, upright and semibold, the name in the text colour and the inner word and the cursor in rosewater. Live text in the site's own face shows every visitor the same letters, where the brand's SVG as an image would fall back to whatever faces the visitor has installed. A container query on the title's box shows the full lockup where it fits beside search and the menu, the short lockup `supolka(anb)` where only that fits, and the mark alone below that, so the brand is whole at every width from 320 pixels and never clipped. The query counts each character of the lockup as 0.6 em, the advance of the code face and of its fallback, and half a pixel more, since an engine can round an advance to whole pixels; counted in `ch`, the query was answered in whichever face was loaded at that moment, and a face that arrived after it left the full lockup 8 pixels wider than its box. The fallback is not emboldened by the browser. `tools/docs/browsers.mjs` fails a link or button of the header whose content is wider than its box or that an ancestor cuts, with the site's faces in use on every page and with every font file refused on two pages at each width. The link's accessible name is the site's title.
