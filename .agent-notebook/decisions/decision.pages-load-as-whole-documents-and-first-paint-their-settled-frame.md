---
title: Pages load as whole documents, and a page first paints the frame it settles in
author: Maksim Yaromin
created: 2026-12-11
paths:
  - path: apps/docs/src/components/NavigationHead.astro#L11-L13
    checksum: 179b79866d6a9550
  - path: apps/docs/src/navigation/head.js#L1-L22
    checksum: 05e2725d8ba5a248
  - path: apps/docs/src/navigation/menu.js#L1-L65
    checksum: 08aa60dc45e73fa4
  - path: apps/docs/src/navigation/outline.js#L1-L69
    checksum: 10a9134bc357d49b
  - path: apps/docs/src/components/Sidebar.astro#L18-L19
    checksum: 19fdbe406f7e49c3
  - path: apps/docs/src/components/TableOfContents.astro#L28
    checksum: 074c00d405d90c7b
  - path: apps/docs/src/components/PageSidebar.astro#L5-L6
    checksum: 0c5958920565d42a
  - path: apps/docs/src/components/Footer.astro#L8
    checksum: 1ef0e209d3a62b28
  - path: apps/docs/astro.config.mjs#L88-L90
    checksum: 162fbaf38df31a8e
  - path: apps/docs/astro.config.mjs#L142-L144
    checksum: 0d9909c566478963
  - path: apps/docs/src/components/Head.astro#L26-L28
    checksum: 02a1b855cf2d2b29
---
A move between pages of the documentation site loads the next page as a whole document, the way a browser loads any link, by the standards of HTML and with Chromium as the browser it is made and checked for. The site has no client router and animates nothing between pages: no view transition, no fade, no chevron that turns. What a reader should see is the old page until the new one can be shown, and then the new page complete, with nothing in between.

The first frame a page paints is the frame it settles in. Every page's head holds its first paint, with `<link rel="expect" href="#_top" blocking="render">`, until its title is parsed; the title is the first element after the header, the menu and the outline, and the browser keeps the old page on screen until then. A page that is to open at a section, or where the reader left it on Back, Forward or reload, is held until `#page-end` after the footer is parsed, since a page painted earlier can be too short to scroll that far; a fresh navigation to a section is scrolled there in the first animation frame. Everything a script used to set after the first paint is set before it: the menu's open groups during the parse, its scroll, the outline's marked entry and the header's shadow in the first animation frame and in every scroll and resize event, which run before the frame they cause is painted. A click on the current link of the menu loads nothing and takes the page to its top.

The menu and the outline are components of this site, rendered from Starlight's route data, because Starlight's own versions set that state after the first paint: its outline marks an entry from an idle callback and an intersection observer, its menu restores a scroll from a private session storage record during the parse. The menu's state lives in session storage under `anb-menu`. Astro's prefetch is off; speculation rules fetch a page while the pointer rests on its link or once it is pressed, and a browser that has them serves the click from that fetch, where Astro's prefetch was fetched again on the click under the published cache headers.

A client router was not taken: Starlight does not handle a router's lifecycle, so its inline scripts and custom elements would have to be run again by hand, and navigation, focus, scroll restoration and history would be rebuilt in script for pages that are static. A cross-document view transition was not taken: nothing in a move between two pages of one frame needs an animation, and the hold that matters is the one render-blocking already gives. An engine without render-blocking ignores the attribute and paints the page as it arrives, with the menu and the outline right from the moment they are drawn.

`tools/docs/navigation.mjs` records every frame of every page in Chromium and fails when a page's first frames differ from its settled frame, when the current link loads a page, when a page is drawn first at a scroll it then leaves, when the menu loses its place, when a chevron is drawn mid-turn, when the phone menu opens with its current link out of view, and when a page prints an error or a warning.
