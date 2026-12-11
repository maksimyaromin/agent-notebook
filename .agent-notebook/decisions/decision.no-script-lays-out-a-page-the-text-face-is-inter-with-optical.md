---
title: No script lays out a page, the text face is Inter with optical sizes, and the code face is served under its own file names
author: Maksim Yaromin
created: 2026-12-11
supersedes: decision.no-script-lays-out-hides-or-reveals-a-page-and-the-faces-arrive
paths:
  - path: apps/docs/astro.config.mjs#L63-L87
    checksum: 1a11f2128c98509c
  - apps/docs/src/components/Head.astro
  - path: apps/docs/src/code-face/face.css#L1-L55
    checksum: 03e59a1b73f3f9e1
  - apps/docs/src/code-face/foundry.css
  - apps/docs/src/code-face/metrics.js
  - apps/docs/src/code-face/fallback.css
  - apps/docs/src/components/CodeFace.astro
---
A page appears as soon as the browser can draw it; no script of the site holds it back or shows it. The text face is Inter 4.1 with optical sizes, the release's latin subset from the `inter-ui` package, served and preloaded through Astro's font support with font-display optional and a fallback face whose metrics match, so a late face is not swapped in and no line moves. The code face is a purchased face whose licence lets the webfont files its foundry's tool made sit in a public repository only as part of the source of the licensed site, under their own names, never offered for download apart from the site and never in a package. Its eighteen files are in `apps/docs/public/woff2/` and are served as they are, outside Astro's font support, which renames the files it serves; its `@font-face` rules are in `src/code-face/foundry.css` under the foundry's licence comment, word for word, and `src/components/CodeFace.astro` puts them inline in every page, since a stylesheet's minifier drops the comment. Those rules split the face by Unicode range, as the foundry's did, set font-display optional, as the text face does, and name the family `code face`: under the face's own name a browser takes a copy of the face installed on the reader's machine, another version, once the load of a file ends, and a line moves. A first visit whose code face arrives late reads in the fallback for that page and nothing moves; the next page has the face from the cache. The fallback in `src/code-face/fallback.css` is one family that names the system mono faces in turn, scaled to the face's advance of 0.64 em with its ascent and descent, so a line keeps its length and height whichever face draws it, and the characters the face's ranges leave out (box drawing, the brand's cursor) keep its grid. It is one family, set inline in the head with a script that asks for it before the body is laid out, and it names each system face by its family name last, since WebKit on Linux finds a local face by its family name alone and a bold fallback it could not find sent the brand to the generic mono face; Firefox sets text while the code face loads in the family right after it only if that family has already loaded, and otherwise in its own default mono face, which moves every line when the code face fails and the fallback takes over. The first window of a page preloads Inter's upright, the code face's upright range of ASCII and its italic one, which the lockup uses. Everything that names the code face, its sizes and the lengths counted in its characters is in `src/code-face/`, the numbers the build and the head need in `metrics.js`, so another face takes its place by a change there alone.
