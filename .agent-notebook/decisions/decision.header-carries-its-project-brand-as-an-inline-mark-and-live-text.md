---
title: Header carries its project brand as an inline mark and live text
author: Maksim Yaromin
created: 2026-12-11
paths:
  - path: apps/docs/src/components/SiteTitle.astro#L1-L15
    checksum: 188ce8950ed967cb
  - path: apps/docs/src/styles/content.css#L772-L843
    checksum: 1d5e22f97e1a5945
---
The link to the front page is the project's brand as its files in `apps/docs/public/brand/` draw it: the mark of three chevrons over a rule, drawn inline as SVG with the chevrons in the overlay colour and the rule in rosewater, and the lockup `supolka(agent-notebook)` with a cursor, set as live text in the site's code face, upright and semibold, the name in the text colour and the inner word and the cursor in rosewater. Live text in the site's own face shows every visitor the same letters, where the brand's SVG as an image would fall back to whatever faces the visitor has installed. A container query on the title's box shows the full lockup where it fits beside search and the menu, the short lockup `supolka(anb)` where only that fits, and the mark alone below that, so the brand is whole at every width from 320 pixels and never clipped; `tools/docs/browsers.mjs` fails a link or button of the header whose content is wider than its box or that an ancestor cuts. The link's accessible name is the site's title.
