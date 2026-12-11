---
title: No script lays out, hides or reveals a page, and the faces arrive as preloaded files
author: Maksim Yaromin
created: 2026-12-10
paths:
  - path: apps/docs/astro.config.mjs#L64-L98
    checksum: 15c07d176fba5521
  - path: apps/docs/src/components/Head.astro#L1-L10
    checksum: 1d161ea02e565153
---
A page appears as soon as the browser can draw it; no script of the site holds it back or shows it. The two faces, Inter for text and Victor Mono for code and labels, are files served from the site and preloaded through Astro's own font support, with font-display optional and a fallback face whose metrics match, so a face that comes after its block period is not swapped in and no line moves then. Firefox can lay out text in the fallback unseen while a face loads and set it again in the frame in which the face arrives, which can come well after the first text on a slow machine; lines move in no other frame. The first window of a page preloads Inter's upright and both styles of the code face, since inline code and the labels are in its italic. Every stylesheet names a face only through its variable, so a change of face leaves the stylesheets alone and moves the `fonts` entry, the package that serves the files in `apps/docs/package.json` and the lockfile, and the preload in `Head.astro` when the new face's styles differ. A reader on a slow first visit reads that page in the fallback and the next page in the faces from the cache.
