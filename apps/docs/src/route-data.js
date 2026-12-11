import { posix } from 'node:path'

import { defineRouteMiddleware } from '@astrojs/starlight/route-data'

/**
 * A page's title, in the page's head as on the page, the menu's labels, the outline's entries and the pager's titles
 * with the quotes and apostrophes the Markdown processor gives the page's headings and text. For the text these labels
 * hold the two agree: a straight quote at the start of the label or after a space or an opening bracket opens, and any
 * other closes, which is also the apostrophe. A quote beside a digit (12", '90s) or a backtick is read otherwise by
 * the processor, so a label that holds one fails the build instead of drawing another character than its heading.
 */
const unset = /\d['"]|(^|[\s([{])['"]\d|`/

const typographic = (text) => {
  if (unset.test(text)) throw new Error(`a label holds a quote beside a digit or a backtick, which the labels are not set for: ${text}`)
  return text
    .replace(/(^|[\s([{])"/g, '$1“')
    .replace(/"/g, '”')
    .replace(/(^|[\s([{])'/g, '$1‘')
    .replace(/'/g, '’')
}

const typesetMenu = (entries) => {
  for (const entry of entries) {
    entry.label = typographic(entry.label)
    if (entry.type === 'group') typesetMenu(entry.entries)
  }
}

const typesetOutline = (items) => {
  for (const item of items) {
    item.text = typographic(item.text)
    typesetOutline(item.children)
  }
}

/**
 * Points each page's "Edit page" link at the file the page was built from.
 *
 * Starlight forms that link by joining `editLink.baseUrl` with the entry's path as the loader reports it, and the
 * loader reports a path relative to this app. The documentation is two directories above, so the joined string climbs
 * back out with `../../` and the URL constructor collapses those segments together with the `edit/main` they climb
 * through. Rebasing the path on the repository root first leaves nothing to collapse.
 *
 * @see https://starlight.astro.build/guides/route-data/
 */

const editBase = 'https://github.com/maksimyaromin/agent-notebook/edit/main/'

export const onRequest = defineRouteMiddleware((context) => {
  const route = context.locals.starlightRoute

  if (route.entry) route.entry.data.title = typographic(route.entry.data.title)
  typesetMenu(route.sidebar)
  if (route.toc) typesetOutline(route.toc.items)
  for (const link of [route.pagination.prev, route.pagination.next]) if (link) link.label = typographic(link.label)
  for (const entry of route.head) {
    if (entry.tag === 'title') entry.content = typographic(entry.content)
    else if (entry.tag === 'meta' && /^(og|twitter):title$/.test(entry.attrs?.property ?? entry.attrs?.name ?? '')) entry.attrs.content = typographic(entry.attrs.content)
  }

  // The front page is titled with the site's name, and Starlight would add the name again after it.
  const title = route.head.find((entry) => entry.tag === 'title')
  if (title && route.entry?.data.title === route.siteTitle) {
    title.content = route.siteTitle
  }

  const filePath = route.entry?.filePath

  if (typeof filePath !== 'string') {
    return
  }

  const inRepository = posix.normalize(`apps/docs/${filePath}`)

  // Starlight synthesises an entry for the 404 page, and its path names a file this repository does not carry. There
  // is nothing to edit, so the link goes rather than pointing at a page that does not exist.
  route.editUrl = inRepository.startsWith('docs/') ? new URL(inRepository, editBase) : undefined
})
