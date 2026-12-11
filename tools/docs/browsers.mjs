// The documentation site in browsers: builds nothing, reads the site `pnpm docs:build` wrote to apps/docs/dist,
// serves it on a local port and opens every page in Chromium through Playwright. It fails when, at any of six window
// widths from a phone through a laptop to a large monitor:
//
// - a page scrolls sideways;
// - a line of text leaves the content box of the block that holds it, an ancestor that clips sideways cuts it, it
//   runs over a line of another block, or a control or a positioned box drawn above a line it does not hold covers
//   it, other than a code block's copy button over the end of its first row;
// - a link of the header, the menu or the outline ends outside the window;
// - a table, a code block or a list of facts does not run from the left edge of the text column to its right edge;
// - a code block scrolls sideways instead of wrapping its long lines;
// - at 390, 1440 or 2505 pixels, a long line of code continues inside a word shorter than half a line, instead of at
//   a space or after a separator;
// - a heading moves after the first text is drawn, on a load as served other than in a frame in which a face
//   arrives (a browser can lay out text in a fallback unseen while a face loads and set it again when the face comes),
//   or with the faces three seconds late in any frame;
// - a link or button of the header is wider than its box or cut by an ancestor, on every page with the site's faces
//   in use and on two pages with every font file refused;
// - an element of code outside a heading is drawn without the features `ss02`, `calt` and `liga`;
// - a continuation of a wrapped line of code starts left of its line's first character where a row starting there
//   holds the line's longest word that src/code-blocks/wrap.js keeps whole, or less than two characters into the block
//   where it does not;
// - a row of a code block at 390 pixels holds a number of characters other than the one src/code-blocks/wrap.js keeps
//   whole, the two that start a continuation and half a character to spare;
// - a word of code that src/code-blocks/wrap.js keeps whole and a continuation row could hold is split across rows, a
//   longer word starts a new row while the spaces before it and its first part fit the room left on the row before,
//   a row of code ends in the dashes of an option or in a colon before a digit, or a row of code begins with a comma;
// - tables of one page whose header rows read the same do not share their column edges;
// - a part of a page that shows text (the text column, the menu, the outline, the header) has no line measured, or
//   no terminal block is found on any page;
// - a command row of a terminal block has no character in a syntax colour, or an output row has one, in either theme;
// - a pair of colours the site uses for text, measured on the settings page and on a page with a diff, cannot be
//   measured, or, in the dark theme or the light one, falls under a contrast of 4.5; a pair set under 4.5 on purpose
//   (`given` below) fails instead when its ratio differs from the one written there.
//
// Every check but the one for moving headings is made with the site's faces in use: each width first loads every face
// into the browser's cache, and a page on which a face of the site is still loading or failed is a failure and is not
// measured. The header is measured once more with every font file refused, in the fallback faces, and a page on which
// a face of the site is loaded then is a failure too.
//
// The browser is the Chromium this Playwright version was built for. CI installs it on its runner with
// `playwright install --with-deps`; the Playwright container image of the same version carries it too
// (mcr.microsoft.com/playwright:v<version>-noble), so the check runs there unchanged. DOCS_BROWSERS, a list such as
// chromium,firefox,webkit, runs the same checks in other engines as well, which the site does not promise to pass. On
// a machine that has Chrome and no Playwright browsers, DOCS_CHANNEL=chrome runs Chromium's part in that Chrome.
import { createReadStream, existsSync, readFileSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium, firefox, webkit } from 'playwright'
import { advance } from '../../apps/docs/src/code-face/metrics.js'
import { whole } from '../../apps/docs/src/code-blocks/wrap.js'

const root = fileURLToPath(new URL('../..', import.meta.url))
const dist = join(root, 'apps/docs/dist')
if (!existsSync(join(dist, 'sitemap-index.xml'))) {
  console.error('docs: no built site in apps/docs/dist; run pnpm docs:build first')
  process.exit(1)
}

const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.xml': 'application/xml', '.txt': 'text/plain', '.wasm': 'application/wasm', '.pf_meta': 'application/octet-stream', '.pf_index': 'application/octet-stream', '.pf_fragment': 'application/octet-stream', '.pf_filter': 'application/octet-stream' }
const server = createServer((request, response) => {
  const path = normalize(decodeURIComponent(new URL(request.url, 'http://site').pathname)).replace(/^(\.\.[/\\])+/, '')
  let file = join(dist, path)
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html')
  // A browser that sends the cookie `faces=refused` gets no font file, so a page stands in the fallback faces.
  if (extname(file) === '.woff2' && /(^|;\s*)faces=refused/.test(request.headers.cookie ?? '')) {
    response.writeHead(404)
    response.end()
    return
  }
  if (!existsSync(file)) {
    response.writeHead(404, { 'content-type': 'text/html' })
    response.end(readFileSync(join(dist, '404.html')))
    return
  }
  response.writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' })
  createReadStream(file).pipe(response)
})
await new Promise((done) => server.listen(0, '127.0.0.1', done))
const base = 'http://127.0.0.1:' + server.address().port

const sitemap = readFileSync(join(dist, 'sitemap-0.xml'), 'utf8')
const pages = [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => new URL(match[1]).pathname)
const widths = [[320, 640, true], [390, 844, true], [768, 1024, true], [1280, 800, false], [1440, 900, false], [2505, 1358, false]]
const wordChecked = [390, 1440, 2505]
const engines = { chromium, firefox, webkit }
const chosen = (process.env.DOCS_BROWSERS ?? 'chromium').split(',')
const failures = []
let measuredInUse = 0
let measuredRefused = 0
const fail = (where, message) => failures.push(where + ': ' + message)

const contextFor = (browser, name, [width, height, touch], extra = {}) =>
  browser.newContext({ viewport: { width, height }, colorScheme: 'dark', ...(touch ? { hasTouch: true, isMobile: name !== 'firefox' } : {}), ...extra })

// What a page shows at one width, read in the page.
function measure([words, whole, advance]) {
  const column = document.querySelector('.sl-markdown-content')
  const out = { row: null, sideways: document.documentElement.scrollWidth - document.documentElement.clientWidth, offEdge: [], scrolling: 0, cut: [], midWord: [], clipped: [], joined: [], leftOfStart: [], columns: [], split: [], dashes: [], comma: [], early: [], colon: [] }
  const right = document.documentElement.clientWidth
  for (const link of document.querySelectorAll('.header-bar a, .header-bar button, nav a, nav summary, aside a, .sidebar a, .right-sidebar a')) {
    if (link.closest('main .sl-markdown-content') || !link.getClientRects().length || !link.checkVisibility({ visibilityProperty: true })) continue
    const range = document.createRange()
    range.selectNodeContents(link)
    const box = range.getBoundingClientRect()
    if (box.width === 0 || box.left >= right || box.right <= 0) continue
    if (box.right > right + 1 || box.left < -1) out.cut.push(link.textContent.trim().replace(/\s+/g, ' ').slice(0, 60))
  }
  // A link or button of the header whose content is wider than its box, or whose box an ancestor clips.
  for (const control of document.querySelectorAll('.header-bar a, .header-bar button')) {
    if (!control.getClientRects().length || !control.checkVisibility({ visibilityProperty: true })) continue
    // The content a reader sees: text and drawings, without a name kept for screen readers alone.
    let left = Infinity
    let right = -Infinity
    const walker = document.createTreeWalker(control, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT)
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const owner = node.nodeType === Node.TEXT_NODE ? node.parentElement : node
      if (owner.closest('.sr-only') || (node.nodeType === Node.ELEMENT_NODE && node.localName !== 'svg')) continue
      const range = document.createRange()
      range.selectNodeContents(node)
      for (const rect of node.nodeType === Node.TEXT_NODE ? range.getClientRects() : [node.getBoundingClientRect()]) {
        if (rect.width === 0) continue
        left = Math.min(left, rect.left)
        right = Math.max(right, rect.right)
      }
    }
    const content = { left, right, width: right - left }
    const box = control.getBoundingClientRect()
    if (!(content.width > 0)) continue
    const name = (control.getAttribute('aria-label') || control.textContent).trim().replace(/\s+/g, ' ').slice(0, 40)
    if (content.left < box.left - 1 || content.right > box.right + 1) out.clipped.push(name + ': its content is ' + Math.round(content.width) + ' px in a box of ' + Math.round(box.width))
    for (let parent = control.parentElement; parent && parent !== document.body; parent = parent.parentElement) {
      if (getComputedStyle(parent).overflowX === 'visible') continue
      const frame = parent.getBoundingClientRect()
      if (box.left < frame.left - 1 || box.right > frame.right + 1) out.clipped.push(name + ': an ancestor clips it to ' + Math.round(frame.width) + ' px')
    }
  }
  // Code is drawn with the script letterforms and the face's ligatures, except in a heading, where it is the heading's
  // text.
  for (const element of document.querySelectorAll('code:not(:is(h1, h2, h3, h4) code), kbd, .ec-line .code, .brand-lockup')) {
    const style = getComputedStyle(element)
    if (style.fontFeatureSettings !== '"calt", "liga", "ss02"' || style.fontVariantLigatures === 'none') out.joined.push(element.tagName.toLowerCase() + ' "' + element.textContent.trim().slice(0, 30) + '"')
  }
  // Tables of one page whose header rows read the same share their column edges where they are drawn as tables.
  const groups = {}
  for (const table of column ? column.querySelectorAll('table') : []) {
    if (getComputedStyle(table).display !== 'table') continue
    const heads = [...table.querySelectorAll('thead th')]
    const key = heads.map((cell) => cell.textContent.trim()).join(' | ')
    ;(groups[key] ??= []).push(heads.map((cell) => cell.getBoundingClientRect().left))
  }
  for (const [key, edges] of Object.entries(groups)) {
    for (const other of edges.slice(1)) {
      if (other.some((left, i) => Math.abs(left - edges[0][i]) > 1)) {
        out.columns.push('"' + key + '": columns at ' + edges[0].map(Math.round).join(', ') + ' and at ' + other.map(Math.round).join(', '))
        break
      }
    }
  }
  if (!column) return out
  // A wrapped line of code, read character by character: where the next character starts lower than the last one, the
  // line continues. A break between two letters or digits is inside a word, and is a fault when that word is shorter
  // than half the longest run of characters on one row of that line.
  const one = document.createRange()
  const letter = /[A-Za-z0-9]/
  const wrapped = []
  for (const line of column.querySelectorAll('pre .ec-line')) {
    const height = parseFloat(getComputedStyle(line).lineHeight) || 24
    if (line.getBoundingClientRect().height >= height * 1.5) wrapped.push([line, height, line.querySelector('.code') ?? line])
  }
  // The advance of one character of the code face is the engine's own `ch` of it, the unit the stylesheet counts the
  // columns of a continuation in; the boxes of single characters are no measure of it, since an engine can place each
  // character on a whole pixel. The row is counted in the face's own advance, the width src/code-blocks/wrap.js counts
  // in; an engine that places each character on a whole pixel draws it narrower, and its row holds more. Both are read
  // from one probe in each block of code, and every probe is put in, read and taken out before any line is read: a
  // probe put in between the readings of two lines has the engine lay the page out again for each line.
  const probes = new Map()
  for (const [line, , code] of wrapped) {
    const block = line.closest('pre')
    if (probes.has(block)) continue
    const probe = document.createElement('span')
    probe.style.cssText = 'display: inline-block; width: 1ch; text-indent: 0'
    code.append(probe)
    probes.set(block, { probe })
  }
  for (const entry of probes.values()) entry.cell = entry.probe.getBoundingClientRect().width
  for (const entry of probes.values()) entry.probe.style.width = 'var(--row)'
  for (const entry of probes.values()) entry.row = entry.probe.getBoundingClientRect().width
  for (const entry of probes.values()) entry.probe.remove()
  for (const [line, height, code] of wrapped) {
    const style = getComputedStyle(code)
    const codeBox = code.getBoundingClientRect()
    const base = codeBox.left + parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft) + parseFloat(style.textIndent)
    const edge = codeBox.right - parseFloat(style.paddingRight)
    const chars = []
    const walker = document.createTreeWalker(line, NodeFilter.SHOW_TEXT)
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      for (let i = 0; i < node.length; i++) {
        one.setStart(node, i)
        one.setEnd(node, i + 1)
        const box = one.getClientRects()[0]
        // A character inside a part kept whole that the row could not hold, and so spans several rows, ends where
        // that part ends: no text can follow it on its rows.
        const kept = node.parentElement.closest('.code > .unit')?.getBoundingClientRect()
        const end = kept && kept.height > height * 1.5 ? kept.right : box?.right
        if (box && box.width) chars.push({ c: node.data[i], top: box.top + box.height / 2, left: box.left, width: box.width, end })
        // A space at the end of a row can have no box; it still ends a word.
        else if (node.data[i].trim() === '' && chars.length) chars.push({ ...chars.at(-1), c: node.data[i], width: 0 })
      }
    }
    if (!chars.length) continue
    // Rows of the line, and the width of one character of the code face.
    const rows = [[]]
    for (let i = 0; i < chars.length; i++) {
      if (i && chars[i].top - chars[i - 1].top > height * 0.6) rows.push([])
      chars[i].row = rows.length - 1
      rows.at(-1).push(chars[i])
    }
    const { cell, row } = probes.get(line.closest('pre'))
    out.row ??= row / (advance * parseFloat(style.fontSize))
    const text = (row) => row.map((x) => x.c).join('')
    const wordsOf = []
    for (let i = 0; i < chars.length; i++) {
      if (chars[i].c.trim() === '') continue
      let j = i
      while (j + 1 < chars.length && chars[j + 1].c.trim() !== '') j++
      wordsOf.push(chars.slice(i, j + 1))
      i = j
    }
    // The lengths of the parts kept whole: a word, or the parts of a longer one after a slash, a comma, a colon no digit
    // follows or an equals sign, and the parts of a longer part after a hyphen, a dot or an underscore between two
    // letters or digits.
    const levels = [/(?<=[/,=])(?=[^/,:=])|(?<=:)(?=[^/,:=\d])/, /(?<=[\p{L}\p{N}][-._])(?=[\p{L}\p{N}])/u]
    const kept = (part, level = 0) => (part.length <= whole ? [part.length] : level < levels.length ? part.split(levels[level]).flatMap((piece) => kept(piece, level + 1)) : [])
    const longest = Math.max(0, ...wordsOf.flatMap((word) => kept(text(word))))
    // A continuation starts no further left than the line's first character, unless the line holds a word that a row
    // starting there could not hold with half a character to spare; then no further left than two characters into the
    // block.
    const first = chars.find((x) => x.c.trim() !== '')
    const room = Math.floor((edge - first.left) / cell - 0.5 + 0.01)
    const leftmost = longest <= room ? first.left : base + 2 * cell
    for (const row of rows.slice(1)) {
      if (row[0].left < leftmost - 1) {
        out.leftOfStart.push(text(rows[0]).trim().slice(0, 30))
        break
      }
    }
    // A word of up to `whole` characters that a continuation row could hold whole is never split across rows; a longer
    // word does not leave a row early when the spaces before it and the part it starts with fit the room left on that
    // row; no row ends in an option's dashes or in a colon before a digit, and none begins with a comma.
    const capacity = rows.length > 1 ? Math.floor((edge - rows[1][0].left) / cell + 0.01) : Infinity
    for (const word of wordsOf) {
      const at = chars.indexOf(word[0])
      if (word.length > whole && at > 0 && chars[at - 1].row < word[0].row) {
        const spelled = text(word)
        const piece = /^[^/,=:]*(?:[/,=]|:(?!\d))/.exec(spelled)?.[0] ?? spelled
        const start = piece.length > whole ? (/^.*?[\p{L}\p{N}][-._](?=[\p{L}\p{N}])/u.exec(piece)?.[0] ?? piece) : piece
        const last = chars.slice(0, at).findLast((x) => x.c.trim() !== '')
        const spaces = at - chars.indexOf(last) - 1
        if (last && last.row === word[0].row - 1 && start.length + spaces <= Math.floor((edge - last.end) / cell - 1 + 0.01)) out.early.push(spelled)
      }
      if (word[0].row === word.at(-1).row) continue
      if (word.length <= Math.min(capacity, whole)) out.split.push(text(word))
      for (let i = 1; i < word.length; i++) if (word[i].row !== word[i - 1].row && word[i - 1].c === ':' && /\d/.test(word[i].c)) out.colon.push(text(word))
      const head = word.filter((x) => x.row === word[0].row)
      if (/^-+$/.test(text(head))) out.dashes.push(text(word))
      for (let i = 1; i < word.length; i++) if (word[i].row !== word[i - 1].row && word[i].c === ',') out.comma.push(text(word))
    }
    if (!words) continue
    let widest = 0
    for (const row of rows) widest = Math.max(widest, row.length)
    for (let i = 1; i < chars.length; i++) {
      if (chars[i].row === chars[i - 1].row || !letter.test(chars[i - 1].c) || !letter.test(chars[i].c)) continue
      let a = i - 1
      while (a > 0 && letter.test(chars[a - 1].c)) a--
      let b = i
      while (b < chars.length - 1 && letter.test(chars[b + 1].c)) b++
      if (b - a + 1 < widest / 2) out.midWord.push(chars.slice(Math.max(0, i - 12), i).map((x) => x.c).join('') + ' / ' + chars.slice(i, i + 8).map((x) => x.c).join(''))
    }
  }
  const edge = column.getBoundingClientRect()
  for (const block of column.querySelectorAll(':scope > table, :scope > .expressive-code, :scope > dl')) {
    const box = block.getBoundingClientRect()
    if (Math.abs(box.left - edge.left) > 1 || Math.abs(box.right - edge.right) > 1) out.offEdge.push(block.tagName.toLowerCase() + ' ' + Math.round(box.width) + ' px in ' + Math.round(edge.width))
  }
  for (const pre of column.querySelectorAll('pre')) if (pre.scrollWidth > pre.clientWidth + 1) out.scrolling++
  return out
}

// Every text of a page, read line box by line box, against what holds it and what stands beside it: a line that
// leaves the content box of the nearest block holding it or of an inline block between them, a line an ancestor that
// clips sideways cuts, a line over a line of another block, and a control or a positioned box over a line it does not
// hold, other than a code block's copy button. Text a reader cannot see (hidden, transparent, scrolled out of a box that clips it, or in a box clipped to nothing, such as a link kept for
// keyboards) is left out.
function overlaps() {
  const out = { outside: [], cut: [], text: [], covered: [], unmeasured: [] }
  // A box of its own: anything but an inline box. A block-level box: one that is not inline-level either, so an
  // inline block such as a name kept whole is measured against its own box and against the block that holds it.
  const ownBox = (element) => !['inline', 'contents'].includes(getComputedStyle(element).display)
  const blockLevel = (element) => !/^(inline|contents)/.test(getComputedStyle(element).display)
  // A box clips what it holds only when its overflow is not visible: a box of no height whose content overflows it,
  // such as the menu's frame, hides nothing.
  const unseen = (element) => {
    for (let node = element; node && node !== document.body; node = node.parentElement) {
      const style = getComputedStyle(node)
      const box = node.getBoundingClientRect()
      const clips = style.overflowX !== 'visible' || style.overflowY !== 'visible'
      if (clips && (box.width <= 1 || box.height <= 1)) return true
      if (/^rect\(0(px)?,? 0(px)?,? 0(px)?,? 0(px)?\)$/.test(style.clip) || style.clipPath === 'inset(50%)') return true
    }
    return false
  }
  // The part of a box that its ancestors show: an ancestor whose overflow is not visible clips it to the ancestor's
  // height, so what is scrolled out of the menu, such as an entry that would sit under the header, is not drawn.
  // Clipping sideways is measured as a cut instead. Null when nothing of the box is shown.
  const shown = (element, rect) => {
    let [top, bottom] = [rect.top, rect.bottom]
    for (let ancestor = element; ancestor && ancestor !== document.documentElement; ancestor = ancestor.parentElement) {
      if (getComputedStyle(ancestor).overflowY === 'visible') continue
      const frame = ancestor.getBoundingClientRect()
      top = Math.max(top, frame.top)
      bottom = Math.min(bottom, frame.bottom)
    }
    return bottom > top ? DOMRect.fromRect({ x: rect.left, y: top, width: rect.width, height: bottom - top }) : null
  }
  const name = (element) => element.localName + (typeof element.className === 'string' && element.className.trim() ? '.' + element.className.trim().split(/\s+/).slice(0, 2).join('.') : '')
  const quote = (node) => '"' + node.data.trim().replace(/\s+/g, ' ').slice(0, 40) + '"'
  const lines = []
  const range = document.createRange()
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (!node.data.trim()) continue
    const parent = node.parentElement
    if (!parent || parent.closest('script, style, noscript, template, svg')) continue
    if (!parent.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true }) || unseen(parent)) continue
    const boxes = []
    let block = parent
    for (; !blockLevel(block); block = block.parentElement) if (ownBox(block)) boxes.push(block)
    boxes.push(block)
    range.selectNodeContents(node)
    const rects = [...range.getClientRects()].map((rect) => shown(parent, rect)).filter((rect) => rect && rect.width >= 0.5)
    let outside = 0
    let holder = block
    for (const element of boxes) {
      const style = getComputedStyle(element)
      const box = element.getBoundingClientRect()
      // A negative text-indent hangs the first line left of the content box, as the rows of a code block do.
      const left = box.left + parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft) + Math.min(0, parseFloat(style.textIndent) || 0)
      const right = box.right - parseFloat(style.borderRightWidth) - parseFloat(style.paddingRight)
      for (const rect of rects) {
        const by = Math.max(rect.right - right, left - rect.left)
        if (by > outside) [outside, holder] = [by, element]
      }
    }
    for (const rect of rects) lines.push({ left: rect.left, right: rect.right, top: rect.top + scrollY, bottom: rect.bottom + scrollY, block, node })
    let cut = 0
    let clipper = null
    for (let ancestor = block.parentElement; ancestor && ancestor !== document.documentElement; ancestor = ancestor.parentElement) {
      if (getComputedStyle(ancestor).overflowX === 'visible') continue
      const frame = ancestor.getBoundingClientRect()
      for (const rect of rects) {
        const by = Math.max(rect.right - frame.right, frame.left - rect.left)
        if (by > cut) [cut, clipper] = [by, ancestor]
      }
    }
    if (outside > 1) out.outside.push(quote(node) + ' leaves its ' + name(holder) + ' by ' + Math.round(outside) + ' px')
    else if (cut > 1) out.cut.push(quote(node) + ' is cut by ' + name(clipper) + ' by ' + Math.round(cut) + ' px')
  }
  // Two lines overlap when they share more than a pixel across and more than two down; lines of one block, or of a
  // block and a block inside it, are left to the browser's own line layout.
  const apart = (a, b) => a.block === b.block || a.block.contains(b.block) || b.block.contains(a.block)
  lines.sort((a, b) => a.top - b.top)
  for (let i = 0; i < lines.length; i++) {
    for (let j = i + 1; j < lines.length && lines[j].top < lines[i].bottom; j++) {
      const [a, b] = [lines[i], lines[j]]
      if (apart(a, b)) continue
      const across = Math.min(a.right, b.right) - Math.max(a.left, b.left)
      const down = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top)
      if (across > 1 && down > 2) out.text.push(quote(a.node) + ' and ' + quote(b.node) + ' overlap by ' + Math.round(across) + ' by ' + Math.round(down) + ' px')
    }
  }
  // A line drawn above a box that overlaps it is not covered, as the phone's menu button is drawn above the header it
  // sits on; the order is read where the two meet, when that point is in the window. Expressive Code's copy button
  // stands over the top right corner of a block's code by design, and covers the end of a first row there.
  const drawnAbove = (line, element) => {
    const box = shown(element.parentElement, element.getBoundingClientRect())
    const x = (Math.max(box.left, line.left) + Math.min(box.right, line.right)) / 2
    const y = (Math.max(box.top, line.top - scrollY) + Math.min(box.bottom, line.bottom - scrollY)) / 2
    const stack = document.elementsFromPoint(x, y)
    const own = stack.findIndex((item) => item.contains(line.node))
    return own !== -1 && own < stack.findIndex((item) => element.contains(item) || item === element)
  }
  for (const element of document.querySelectorAll('body *')) {
    const control = element.matches('button, input, select, textarea, summary, [role="button"]')
    if (!control && !['absolute', 'fixed', 'sticky'].includes(getComputedStyle(element).position)) continue
    if (element.closest('.expressive-code .copy')) continue
    if (!element.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue
    if (unseen(element)) continue
    const box = shown(element.parentElement, element.getBoundingClientRect())
    if (!box) continue
    const [top, bottom] = [box.top + scrollY, box.bottom + scrollY]
    for (const line of lines) {
      if (element.contains(line.node) || line.block.contains(element)) continue
      const across = Math.min(box.right, line.right) - Math.max(box.left, line.left)
      const down = Math.min(bottom, line.bottom) - Math.max(top, line.top)
      if (across > 1 && down > 2 && !drawnAbove(line, element)) out.covered.push(name(element) + ' covers ' + quote(line.node) + ' by ' + Math.round(across) + ' by ' + Math.round(down) + ' px')
    }
  }
  // Each part of the page a reader sees text in has lines measured, so a selector or a test of what is hidden that
  // stops matching shows as a part with nothing measured.
  const parts = { 'the text column': '.sl-markdown-content', 'the menu': '.sidebar-content', 'the outline': '.right-sidebar starlight-toc', 'the header': 'header.header' }
  for (const [part, selector] of Object.entries(parts)) {
    const element = document.querySelector(selector)
    if (!element || !element.checkVisibility({ visibilityProperty: true }) || !element.innerText.trim()) continue
    if (!lines.some((line) => element.contains(line.node))) out.unmeasured.push(part)
  }
  return out
}

// The state of the site's faces on a page, once the browser has settled them: `in use` when the text face is loaded
// and no face of the site that the page asked for is still loading or failed, `refused` when no face of the site
// is loaded, and otherwise a list of the faces and their status. A fallback face carries "fallback" in its family.
async function faces() {
  await document.fonts.ready
  const own = [...document.fonts].filter((face) => !/fallback/.test(face.family))
  const status = own.map((face) => face.family.replace(/-[0-9a-f]+$/, '') + ' ' + face.style + ' ' + face.status)
  const loaded = (family, style) => own.some((face) => face.family.startsWith(family) && face.style === style && face.status === 'loaded')
  if (loaded('Inter', 'normal') && !own.some((face) => face.status === 'loading' || face.status === 'error')) return 'in use'
  if (!own.some((face) => face.status === 'loaded')) return 'refused'
  return status.join(', ')
}

// Opens a page and waits until it has settled: loaded, no face still loading, no transition or animation running, and
// two rendering updates past, the second after every callback the first scheduled, such as the one in which the menu
// takes its scroll. A page measured at its load event alone can be read before that callback or after it.
async function open(page, path) {
  await page.goto(base + path, { waitUntil: 'load' })
  await page.waitForFunction(() => document.fonts.status === 'loaded' && !document.getAnimations().some((animation) => animation.playState === 'running'))
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))))
}

// Every page is measured with the site's faces in use. Each width first opens the front page and loads every face of
// the site, so the faces are in the browser's cache and each page after it gets them inside their block period; a
// page whose faces are not in use then is a failure and is not measured.
async function layout(name, browser) {
  for (const size of widths) {
    const context = await contextFor(browser, name, size)
    const page = await context.newPage()
    await page.goto(base + '/', { waitUntil: 'load' })
    await page.evaluate(() => Promise.all([...document.fonts].filter((face) => !/fallback/.test(face.family)).map((face) => face.load().catch(() => null))))
    for (const path of pages) {
      const where = name + ' ' + size[0] + ' ' + path
      await open(page, path)
      const state = await page.evaluate(faces)
      if (state !== 'in use') {
        fail(where, "the site's faces are not in use, so the page was not measured: " + state)
        continue
      }
      measuredInUse++
      const m = await page.evaluate(measure, [wordChecked.includes(size[0]), whole, advance])
      if (size[0] === 390 && m.row !== null && Math.floor(m.row - 2.5) !== whole) fail(where, 'a row of a code block holds ' + m.row.toFixed(2) + ' characters, so the longest word kept whole would be ' + Math.floor(m.row - 2.5) + ', where src/code-blocks/wrap.js keeps ' + whole)
      if (m.sideways > 0) fail(where, 'the page scrolls sideways by ' + m.sideways + ' px')
      for (const link of m.cut) fail(where, 'a link ends outside the window: ' + link)
      if (m.midWord.length) fail(where, m.midWord.length + ' lines of code continue inside a word, first "' + m.midWord[0] + '"')
      for (const block of m.offEdge) fail(where, 'a block leaves the edges of the text column: ' + block)
      if (m.scrolling) fail(where, m.scrolling + ' code blocks scroll sideways')
      for (const control of m.clipped) fail(where, 'a control of the header is cut: ' + control)
      if (m.joined.length) fail(where, m.joined.length + ' elements of code are drawn without the script letterforms and ligatures, first ' + m.joined[0])
      if (m.split.length) fail(where, m.split.length + ' words of code that fit a row are split across rows, first "' + m.split[0] + '"')
      if (m.dashes.length) fail(where, m.dashes.length + ' rows of code end in the dashes of an option, first "' + m.dashes[0] + '"')
      if (m.comma.length) fail(where, m.comma.length + ' rows of code begin with a comma, first "' + m.comma[0] + '"')
      if (m.early.length) fail(where, m.early.length + ' long words of code start a new row while their first part fits the row before, first "' + m.early[0] + '"')
      if (m.colon.length) fail(where, m.colon.length + ' rows of code end in a colon before a digit, first "' + m.colon[0] + '"')
      if (m.leftOfStart.length) fail(where, m.leftOfStart.length + ' wrapped lines of code continue left of their first character, first "' + m.leftOfStart[0] + '"')
      for (const group of m.columns) fail(where, 'tables with one header row do not share their column edges: ' + group)
      const o = await page.evaluate(overlaps)
      for (const line of o.outside) fail(where, 'a text leaves the box that holds it: ' + line)
      for (const line of o.cut) fail(where, 'a text is cut: ' + line)
      for (const pair of o.text) fail(where, 'two texts overlap: ' + pair)
      for (const cover of o.covered) fail(where, 'a box covers a text: ' + cover)
      for (const part of o.unmeasured) fail(where, 'no line of text was measured in ' + part)
    }
    await context.close()
  }
}

// Records, on every frame from the first, where each heading of the page stands, how wide the brand's lockup is, and
// the status of each face.
function watch() {
  const frames = []
  const take = () => {
    if (performance.now() < 10000) requestAnimationFrame(take)
    if (!document.body) return
    const places = {}
    for (const heading of document.querySelectorAll('main h2[id], main h3[id]')) places[heading.id] = Math.round(heading.getBoundingClientRect().top + window.scrollY)
    const brand = document.querySelector('header .site-title')
    if (brand) places['the width of the brand'] = Math.round(brand.getBoundingClientRect().width)
    frames.push({ time: Math.round(performance.now()), places, faces: [...document.fonts].map((face) => face.status) })
  }
  requestAnimationFrame(take)
  window.__frames = frames
}

// A move counts from the first text drawn. On the load as served, a frame in which a face goes from loading to
// loaded may move headings: a browser lays out text in a face that is still loading unseen, in a fallback, and sets
// it again once the face arrives, and how late that frame comes depends on the speed of the machine. With the faces
// held back no frame is excused, since a face that comes after its block period must not be swapped in.
const moved = (late) => {
  const frames = window.__frames
  const painted = performance.getEntriesByName('first-contentful-paint')[0]
  const from = painted ? painted.startTime : frames[0] ? frames[0].time : 0
  for (let i = 1; i < frames.length; i++) {
    if (frames[i].time < from) continue
    const arrived = frames[i].faces.some((status, face) => status === 'loaded' && frames[i - 1].faces[face] === 'loading')
    if (arrived && !late) continue
    for (const id in frames[i].places) {
      const before = frames[i - 1].places[id]
      if (before !== undefined && Math.abs(frames[i].places[id] - before) > 1) return '"' + id + '" moved ' + (frames[i].places[id] - before) + ' px at ' + frames[i].time + ' ms'
    }
  }
  return null
}

// The header with every font file refused: each width opens two pages in the fallback faces, confirms that no face of
// the site is loaded, and fails when a control of the header is cut or a link ends outside the window.
async function fallback(name, browser) {
  for (const size of widths) {
    const context = await contextFor(browser, name, size)
    await context.addCookies([{ name: 'faces', value: 'refused', url: base }])
    const page = await context.newPage()
    for (const path of ['/', '/documentation/personal-and-global-notebooks/']) {
      const where = name + ' ' + size[0] + ' ' + path + ', faces refused'
      await open(page, path)
      const state = await page.evaluate(faces)
      if (state !== 'refused') {
        fail(where, 'the faces could not be refused, so the header was not measured: ' + state)
        continue
      }
      measuredRefused++
      const m = await page.evaluate(measure, [false, whole, advance])
      for (const link of m.cut) fail(where, 'a link ends outside the window: ' + link)
      for (const control of m.clipped) fail(where, 'a control of the header is cut: ' + control)
    }
    await context.close()
  }
}

async function loading(name, browser) {
  for (const size of [widths[1], widths[4]]) {
    for (const late of [false, true]) {
      for (const path of ['/', '/documentation/settings/', '/documentation/commands/', '/sources/measurements/', '/documentation/setup/', '/recipes/']) {
        const context = await contextFor(browser, name, size)
        await context.addInitScript(watch)
        if (late) await context.route('**/*.woff2', async (route) => { await new Promise((done) => setTimeout(done, 3000)); await route.continue() })
        const page = await context.newPage()
        // The page is watched until a second after its load event, so a script that moves a heading after the load is seen.
        await page.goto(base + path, { waitUntil: 'load' })
        await page.waitForTimeout(1000)
        const result = await page.evaluate(moved, late)
        if (result) fail(name + ' ' + size[0] + ' ' + path + (late ? ', faces 3 s late' : ''), result)
        await context.close()
      }
    }
  }
}

// The contrast of every pair of colours the site sets text in, read from the computed styles of a page.
function contrasts(set) {
  const probe = document.createElement('canvas').getContext('2d', { willReadFrequently: true })
  const rgb = (colour) => {
    if (!colour || !CSS.supports('color', colour)) return null
    probe.clearRect(0, 0, 1, 1)
    probe.fillStyle = colour
    probe.fillRect(0, 0, 1, 1)
    const data = [...probe.getImageData(0, 0, 1, 1).data]
    // A colour that is not opaque, such as a transparent background, has no contrast of its own.
    return data[3] === 255 ? data.slice(0, 3) : null
  }
  const luminance = (colour) => {
    const [r, g, b] = rgb(colour).map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
  }
  const ratio = (a, b) => {
    if (!rgb(a) || !rgb(b)) return null
    const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p)
    return (x + 0.05) / (y + 0.05)
  }
  const token = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  const colour = (selector, property = 'color') => {
    const element = document.querySelector(selector)
    return element ? getComputedStyle(element)[property] : null
  }
  const surface = colour('.expressive-code pre', 'backgroundColor')
  // A ground that is not opaque, such as the tint of a line of a diff, is laid over the code block's surface.
  const over = (tint, ground) => {
    if (!tint || !ground || !CSS.supports('color', tint)) return null
    probe.clearRect(0, 0, 1, 1)
    probe.fillStyle = ground
    probe.fillRect(0, 0, 1, 1)
    probe.fillStyle = tint
    probe.fillRect(0, 0, 1, 1)
    const [r, g, b] = probe.getImageData(0, 0, 1, 1).data
    return 'rgb(' + r + ' ' + g + ' ' + b + ')'
  }
  // The colour behind an element: the first opaque background of the element or an ancestor, with every tint between
  // them laid over it, so a fill of the element's own is measured too.
  const behind = (selector) => {
    const element = document.querySelector(selector)
    const tints = []
    for (let node = element; node; node = node.parentElement) {
      const fill = getComputedStyle(node).backgroundColor
      if (rgb(fill)) return tints.reduceRight((ground, tint) => over(tint, ground), fill)
      if (CSS.supports('color', fill) && !/^(transparent|rgba\(0, 0, 0, 0\))$/.test(fill)) tints.push(fill)
    }
    return null
  }
  const diff = {
    'an added line of a diff': [colour('.expressive-code .ec-line.is-added .code'), over(colour('.expressive-code .ec-line.is-added', 'backgroundColor'), surface)],
    'a removed line of a diff': [colour('.expressive-code .ec-line.is-removed .code'), over(colour('.expressive-code .ec-line.is-removed', 'backgroundColor'), surface)],
  }
  // The feedback a copy shows exists only after a copy, so the check adds one where Expressive Code puts it.
  const feedback = () => {
    const copy = document.querySelector('.expressive-code .copy')
    if (!copy) return [null, null]
    const element = document.createElement('div')
    element.className = 'feedback'
    copy.append(element)
    const style = getComputedStyle(element)
    const pair = [style.color, style.backgroundColor]
    element.remove()
    return pair
  }
  const paper = token('--sl-color-bg')
  const pairs = set === 'diff' ? diff : {
    'text on the page': [token('--sl-color-text'), paper],
    'headings on the page': [token('--sl-color-white'), paper],
    'links on the page': [colour('.sl-markdown-content p a'), paper],
    'inline code on the page': [colour('.sl-markdown-content :is(p, li, dd) > code'), paper],
    'a label of a fact on the page': [colour('.sl-markdown-content dl.facts dt'), paper],
    'a label in the outline': [colour('.outline-panel h2'), paper],
    'an entry of the outline': [colour('.outline-panel a:not([aria-current="true"])'), paper],
    "the owner in the brand's lockup": [colour('.brand .brand-owner'), paper],
    "the parentheses in the brand's lockup": [colour('.brand .brand-paren'), paper],
    "the word in the brand's lockup": [colour('.brand .brand-word'), paper],
    "the cursor in the brand's lockup": [colour('.brand .brand-cursor'), paper],
    'the anchor of a heading': [colour('.sl-markdown-content .sl-anchor-link'), paper],
    "the header's search button": [colour('.header-bar site-search button[data-open-modal]'), behind('.header-bar site-search button[data-open-modal]')],
    "the header's link to the repository": [colour('.header-bar .header-preferences a'), behind('.header-bar .header-preferences a')],
    "the header's theme switch": [colour('.header-bar .theme-switch'), behind('.header-bar .theme-switch')],
    "the header's menu button": [colour('.header-bar .sl-menu-button'), behind('.header-bar .sl-menu-button')],
    "a label on a pager's card": [colour('.pagination-links .link-label'), colour('.pagination-links a', 'backgroundColor')],
    "a title on a pager's card": [colour('.pagination-links .link-title'), colour('.pagination-links a', 'backgroundColor')],
    'code in a code block': [colour('.expressive-code .ec-line .code'), surface],
    'output in a code block': [colour('.expressive-code .ec-line.is-output .code'), surface],
    "a code block's name on its tab": [colour('.expressive-code .frame:not(.is-terminal) .title'), colour('.expressive-code .frame:not(.is-terminal) .title', 'backgroundColor')],
    "a terminal's title": [colour('.expressive-code .frame.is-terminal .header'), colour('.expressive-code .frame.is-terminal .header', 'backgroundColor')],
    'an entry of the menu': [colour('.sidebar-content a:not([aria-current])'), paper],
    'the open page in the menu': [colour('.sidebar-content a[aria-current="page"]'), behind('.sidebar-content a[aria-current="page"]')],
    "a section's name in the menu": [colour('.sidebar-content .top-level > li > details > summary .large'), paper],
    'the feedback a copy shows': feedback(),
  }
  // A pair whose element or token is missing, or whose colour the browser cannot read, fails as unmeasured, so a
  // renamed token or selector cannot turn a check into a pass.
  return Object.entries(pairs).map(([what, [a, b]]) => [what, ratio(a, b) === null ? null : Math.round(ratio(a, b) * 100) / 100])
}

// The pairs whose two colours the palette's tokens set under a contrast of 4.5, by theme, with the ratio each has: the
// light theme's inline code, brand word and cursor, heading anchor, the header's controls and brand parentheses, and
// the label on a pager's card. A change of one of these colours shows as a changed ratio.
const given = {
  light: {
    'inline code on the page': 3.22,
    "the parentheses in the brand's lockup": 3.94,
    "the word in the brand's lockup": 3.22,
    "the cursor in the brand's lockup": 2.76,
    'the anchor of a heading': 2.76,
    "the header's search button": 3.94,
    "the header's link to the repository": 3.94,
    "the header's theme switch": 3.94,
    "the header's menu button": 3.94,
    "a label on a pager's card": 4.49,
  },
}

// The rows of terminal blocks that break the rule a terminal is drawn by: a command row with no character in a syntax
// colour, or an output row with a character in one, where a syntax colour is any colour other than the plain text
// colour of the row's code; a row's `$ ` is drawn by the stylesheet and is not a character of it.
function terminals() {
  const wrong = []
  const blocks = document.querySelectorAll('.expressive-code:has(figure.is-terminal)')
  for (const block of blocks) {
    for (const row of block.querySelectorAll('.ec-line')) {
      const code = row.querySelector('.code')
      const plain = getComputedStyle(code).color
      const coloured = [...code.querySelectorAll('span')].some((span) => span.textContent.trim() !== '' && ![...span.children].length && getComputedStyle(span).color !== plain)
      const text = code.textContent.trim()
      if (row.classList.contains('is-command') && !coloured) wrong.push('a command without syntax colour, "' + text.slice(0, 40) + '"')
      if (row.classList.contains('is-output') && coloured) wrong.push('output in syntax colour, "' + text.slice(0, 40) + '"')
    }
  }
  return { blocks: blocks.length, wrong }
}

async function colours(name, browser) {
  for (const theme of ['dark', 'light']) {
    const context = await contextFor(browser, name, widths[4], { colorScheme: theme })
    const page = await context.newPage()
    for (const [path, set] of [['/documentation/settings/', 'page'], ['/daily-work/reviewing-a-change/', 'diff']]) {
      await open(page, path)
      for (const [what, ratio] of await page.evaluate(contrasts, set)) {
        if (ratio === null) fail(name + ' ' + theme + ' ' + path, what + ' could not be measured: its element, its token or its colour is missing')
        else if (given[theme]?.[what] !== undefined) {
          if (ratio !== given[theme][what]) fail(name + ' ' + theme + ' ' + path, what + ' has a contrast of ' + ratio + ', where it is set at ' + given[theme][what])
        } else if (ratio < 4.5) fail(name + ' ' + theme + ' ' + path, what + ' has a contrast of ' + ratio)
      }
    }
    let blocks = 0
    for (const path of pages) {
      await open(page, path)
      const found = await page.evaluate(terminals)
      blocks += found.blocks
      for (const row of found.wrong) fail(name + ' ' + theme + ' ' + path, 'a terminal block has ' + row)
    }
    if (blocks === 0) fail(name + ' ' + theme, 'no terminal block was found on any page')
    await context.close()
  }
}

const started = Date.now()
await Promise.all(
  chosen.map(async (name) => {
    const browser = await engines[name].launch(process.env.DOCS_CHANNEL ? { channel: process.env.DOCS_CHANNEL } : {})
    try {
      await layout(name, browser)
      await fallback(name, browser)
      await loading(name, browser)
      if (name === 'chromium') await colours(name, browser)
    } finally {
      await browser.close()
    }
  }),
)
server.close()
console.log('docs: ' + measuredInUse + ' of ' + pages.length * widths.length * chosen.length + " page loads measured with the site's faces in use, " + measuredRefused + ' headers measured with the faces refused')

const seconds = Math.round((Date.now() - started) / 1000)
if (failures.length > 0) {
  for (const failure of failures) console.error('docs: ' + failure)
  console.error('docs: ' + failures.length + ' failures in ' + chosen.join(', ') + ', ' + seconds + ' s')
  process.exit(1)
}
console.log('docs: ' + pages.length + ' pages at ' + widths.length + ' widths in ' + chosen.join(', ') + ': no page scrolls sideways, no text leaves its box or overlaps another, no link is cut by the window, every block holds the edges of the column, no code block scrolls, no line of code continues inside a short word, no heading moves while the page loads, no header control is cut, all code is drawn with its letterforms and ligatures, no continuation starts left of its line, tables of one header row share their edges, every colour pair reaches 4.5 or the ratio set for it, every command of a terminal is in syntax colour and no output is (' + seconds + ' s)')
