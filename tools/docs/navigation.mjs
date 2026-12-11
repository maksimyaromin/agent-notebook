// Moving between pages of the documentation site, in Chromium through Playwright: builds nothing, reads the site
// pnpm docs:build wrote to apps/docs/dist and serves it on a local port, with the cache headers the published site
// sends. A recorder in every page reads the state of the page's frame in every rendering update, after the animation
// frame callbacks and before paint: the theme, the header's shadow, the menu's current link, open groups and scroll,
// whether the phone menu is open, the outline's marked entry and the phone bar's text, the page's scroll, and which of
// the header, the menu, the outline and the title are parsed. It fails when, at 1440 by 900 pixels or on a 390 by 844
// touch screen:
//
// - R1: a new page shows, in any frame of its first 900 milliseconds before the next click, a state of that frame
//   other than the one it settles in, or a frame in which the header, the menu, the outline or the title is not
//   parsed yet;
// - R2: a click on the current link of the menu, or Enter on it, loads a page or leaves the page anywhere but at its
//   top;
// - R3: a click in the outline draws the scrolled page with another entry marked than the one it settles on;
// - R4: a page reached at a section of it, by Back or by Forward, is drawn first at a scroll it then leaves;
// - R5: after a click in a scrolled menu, the new page's menu has other groups open or another scroll than the old one;
// - R6: a chevron of the menu is drawn turned part of the way;
// - R7: a page prints an error or a warning, or throws;
// - R8: the phone menu opens with its current link out of view.
//
// A rule fails as well when what it reads is missing: a click after which no page is recorded, a page that settles
// without its header, menu, outline or title, with another current link than its own, with no outline entry marked or
// an empty phone bar, a menu with no chevron, an outline click that scrolls nothing, a menu that was not scrolled.
//
// The pages move on clicks, on Enter, by Back and Forward, at a section of the same page and of another, on a page
// that does not exist, in the light theme and with reduced motion, and over a slow network (the first byte after 300
// milliseconds, then 8 KB every 80 milliseconds). Every case runs twice, so a pass that depends on timing shows.
//
// DOCS_CHANNEL=chrome runs it in an installed Chrome, as for tools/docs/browsers.mjs.
import { existsSync, readFileSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright'

const root = fileURLToPath(new URL('../..', import.meta.url))
const dist = join(root, 'apps/docs/dist')
if (!existsSync(join(dist, 'sitemap-index.xml'))) {
  console.error('docs: no built site in apps/docs/dist; run pnpm docs:build first')
  process.exit(1)
}

const types = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.xml': 'application/xml', '.txt': 'text/plain', '.wasm': 'application/wasm' }
const network = { slow: false }
const server = createServer(async (request, response) => {
  const path = normalize(decodeURIComponent(new URL(request.url, 'http://site').pathname)).replace(/^(\.\.[/\\])+/, '')
  let file = join(dist, path)
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html')
  let status = 200
  if (!existsSync(file)) {
    status = 404
    file = join(dist, '404.html')
  }
  const html = extname(file) === '.html'
  const headers = { 'content-type': types[extname(file)] ?? 'application/octet-stream', 'cache-control': html ? 'public, max-age=0, must-revalidate' : 'public, max-age=14400, must-revalidate' }
  const body = readFileSync(file)
  if (!(html && network.slow)) {
    response.writeHead(status, headers)
    response.end(body)
    return
  }
  await new Promise((done) => setTimeout(done, 300))
  response.writeHead(status, headers)
  for (let at = 0; at < body.length && !response.destroyed; at += 8192) {
    response.write(body.subarray(at, at + 8192))
    await new Promise((done) => setTimeout(done, 80))
  }
  response.end()
})
await new Promise((done) => server.listen(0, '127.0.0.1', done))
const base = 'http://127.0.0.1:' + server.address().port

// The recorder, run in every document before its own scripts.
function recorder() {
  if (location.protocol !== 'http:') return
  const doc = location.pathname + location.hash
  // A binding of the browser context can reach a new document after its first scripts run, so events wait for it.
  const queue = []
  const flush = () => {
    while (queue.length && typeof window.__navigation === 'function') window.__navigation(queue.shift())
  }
  const send = (kind, data) => {
    queue.push({ kind, doc, at: performance.timeOrigin + performance.now(), ...data })
    flush()
  }
  addEventListener('pagehide', flush)
  send('start', {})
  const turned = (element) => {
    const matrix = getComputedStyle(element).transform.match(/matrix\(([^)]+)\)/)
    if (!matrix) return 0
    const [a, b] = matrix[1].split(',').map(Number)
    return Math.round((Math.atan2(b, a) * 180) / Math.PI)
  }
  const state = () => {
    const pane = document.getElementById('starlight__sidebar')
    const current = pane && pane.querySelector('a[aria-current="page"]')
    const outline = document.querySelector('starlight-toc a[aria-current="true"]')
    const bar = document.querySelector('mobile-starlight-toc .display-current')
    return {
      theme: document.documentElement.dataset.theme || '',
      scrolled: document.documentElement.classList.contains('scrolled'),
      parsed: [document.querySelector('header.header') && 'H', pane && 'M', document.querySelector('.sidebar-content > .md\\:sl-hidden') && 'm', document.querySelector('starlight-toc') && 'O', document.querySelector('main h1') && 'T'].filter(Boolean).join(''),
      menuCurrent: current ? current.getAttribute('href') : null,
      menuOpen: pane ? [...pane.querySelectorAll('details')].map((group) => (group.open ? 1 : 0)).join('') : '',
      menuScroll: pane ? Math.round(pane.scrollTop) : null,
      popover: pane ? pane.matches(':popover-open') : null,
      chevrons: pane ? pane.querySelectorAll('details > summary .caret').length : 0,
      turning: pane ? [...pane.querySelectorAll('details > summary .caret')].map(turned).filter((angle) => angle !== 0 && angle !== 90).length : 0,
      outline: outline ? outline.getAttribute('href') : null,
      phoneBar: bar ? bar.textContent : null,
      scrollY: Math.round(scrollY),
    }
  }
  let last = ''
  // A ResizeObserver made in an animation frame callback reports in the same rendering update, after every callback
  // and after layout, so the state read there is the state that frame paints.
  const frame = () => {
    flush()
    const observer = new ResizeObserver(() => {
      observer.disconnect()
      const now = state()
      const key = JSON.stringify(now)
      if (key !== last) send('frame', { s: now })
      last = key
    })
    observer.observe(document.documentElement)
    requestAnimationFrame(frame)
  }
  requestAnimationFrame(frame)
}

const failures = []
const START = '/documentation/settings/'
const OTHER = '/documentation/records/'
const DEEP = '/contributing/release-a-version/'
const SECTION = '/documentation/settings/#every-setting'
const desktop = { viewport: { width: 1440, height: 900 } }

// Where to click a link: a point inside it that the link itself is under, in the window and below the header.
const point = (page, selector) =>
  page.evaluate((selector) => {
    for (const element of document.querySelectorAll(selector)) {
      const box = element.getBoundingClientRect()
      if (!(box.width > 0 && box.top > 70 && box.bottom < innerHeight - 10)) continue
      const x = box.left + Math.min(box.width / 2, 30)
      const y = box.top + box.height / 2
      const hit = document.elementFromPoint(x, y)
      if (hit && hit.closest('a, summary') === element) return { x, y, href: element.getAttribute('href') }
    }
    return null
  }, selector)
const pause = (page, ms = 600) => page.waitForTimeout(ms)
const click = async (page, selector) => {
  const at = await point(page, selector)
  if (!at) throw new Error('nothing to click for ' + selector)
  await page.mouse.click(at.x, at.y)
  return at
}
const menuLink = '#starlight__sidebar a:not([aria-current])'
const currentLink = '#starlight__sidebar a[aria-current="page"]'

const cases = {
  async 'another page'({ page, mark }) {
    await page.goto(base + OTHER)
    await pause(page, 500)
    await page.goto(base + START)
    await pause(page)
    mark('click')
    await click(page, '#starlight__sidebar a[href="' + OTHER + '"]')
    await page.waitForLoadState('load')
    await pause(page)
    mark('group')
    const group = await click(page, '#starlight__sidebar details > summary')
    await pause(page, 500)
    await page.mouse.click(group.x, group.y)
    await pause(page, 500)
  },
  async 'first visit'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    mark('click')
    await click(page, menuLink)
    await page.waitForLoadState('load')
    await pause(page)
  },
  async 'current link'({ page, mark, same }) {
    await page.goto(base + START)
    await pause(page)
    await page.evaluate(() => scrollTo(0, 900))
    await pause(page, 300)
    for (let i = 0; i < 4; i++) {
      mark('click')
      await click(page, currentLink)
      await pause(page, 150)
    }
    await pause(page)
    same()
  },
  async 'current link from a section'({ page, mark, same }) {
    await page.goto(base + SECTION)
    await pause(page)
    mark('click')
    await click(page, currentLink)
    await pause(page)
    if (new URL(page.url()).hash) throw new Error('the address keeps its section: ' + page.url())
    same()
  },
  async 'keyboard'({ page, mark, same }) {
    await page.goto(base + START)
    await pause(page)
    await page.evaluate(() => scrollTo(0, 900))
    await pause(page, 300)
    await page.focus(currentLink)
    mark('enter')
    await page.keyboard.press('Enter')
    await pause(page)
    same()
    const other = await point(page, menuLink)
    await page.focus('#starlight__sidebar a[href="' + other.href + '"]')
    mark('enter')
    await page.keyboard.press('Enter')
    await page.waitForURL(base + other.href, { waitUntil: 'load' })
    await pause(page)
  },
  async 'section of this page'({ page, mark, outline }) {
    await page.goto(base + START)
    await pause(page)
    mark('click')
    const entry = await click(page, 'starlight-toc a:not([href="#_top"])')
    await pause(page)
    outline(entry.href)
  },
  async 'section of another page'({ page, mark, place }) {
    await page.goto(base + '/daily-work/when-nothing-arrived/')
    await pause(page)
    const selector = 'main a[href="' + SECTION + '"]'
    await page.evaluate((selector) => document.querySelector(selector).scrollIntoView({ block: 'center' }), selector)
    await pause(page, 300)
    mark('click')
    await click(page, selector)
    await page.waitForLoadState('load')
    await pause(page, 1000)
    place()
  },
  async 'back and forward'({ page, mark, place }) {
    await page.goto(base + START)
    await pause(page)
    await page.evaluate(() => scrollTo(0, 1200))
    await pause(page, 300)
    await click(page, menuLink)
    await page.waitForLoadState('load')
    await pause(page)
    await page.evaluate(() => scrollTo(0, 700))
    await pause(page, 300)
    mark('back')
    await page.goBack({ waitUntil: 'load' })
    await pause(page, 1000)
    mark('forward')
    await page.goForward({ waitUntil: 'load' })
    await pause(page, 1000)
    place()
  },
  async 'groups'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    const group = await point(page, '#starlight__sidebar details > summary')
    for (let i = 0; i < 3; i++) {
      mark('group')
      await page.mouse.click(group.x, group.y)
      await pause(page, 500)
    }
    mark('click')
    await click(page, menuLink)
    await page.waitForLoadState('load')
    await pause(page)
  },
  async 'scrolled menu'({ page, mark, kept }) {
    await page.goto(base + START)
    await pause(page)
    for (let i = 0; i < 20; i++) {
      let group = await point(page, '#starlight__sidebar details:not([open]) > summary')
      if (!group) {
        await page.evaluate(() => (document.getElementById('starlight__sidebar').scrollTop += 300))
        group = await point(page, '#starlight__sidebar details:not([open]) > summary')
      }
      if (!group) break
      await page.mouse.click(group.x, group.y)
      await pause(page, 200)
    }
    await page.evaluate(() => {
      const pane = document.getElementById('starlight__sidebar')
      pane.scrollTop = pane.scrollHeight
    })
    await pause(page, 500)
    const links = await page.evaluate(() => [...document.querySelectorAll('#starlight__sidebar a:not([aria-current])')].map((link) => link.getAttribute('href')))
    let target = null
    for (const href of links.reverse()) if ((target = await point(page, '#starlight__sidebar a[href="' + href + '"]'))) break
    mark('click')
    await page.mouse.click(target.x, target.y)
    await page.waitForLoadState('load')
    await pause(page)
    kept()
  },
  async 'scrolled page'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    await page.evaluate(() => scrollTo(0, 2000))
    await pause(page, 300)
    mark('click')
    await click(page, menuLink)
    await page.waitForLoadState('load')
    await pause(page)
  },
  async 'page that does not exist'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    mark('missing')
    await page.evaluate(() => (location.href = '/no-such-page/'))
    await page.waitForURL(base + '/no-such-page/', { waitUntil: 'load' })
    await pause(page)
    mark('click')
    await click(page, '#starlight__sidebar a, main a[href^="/"]')
    await page.waitForLoadState('load')
    await pause(page)
  },
  async 'slow network'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    network.slow = true
    mark('click')
    await click(page, menuLink)
    await page.waitForLoadState('load')
    await pause(page, 1000)
    network.slow = false
  },
  async 'click while a page loads'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    network.slow = true
    mark('click')
    const first = await click(page, menuLink)
    await pause(page, 900)
    const second = await point(page, menuLink + ':not([href="' + first.href + '"])')
    if (second) {
      mark('click')
      await page.mouse.click(second.x, second.y)
    }
    await page.waitForURL(base + (second ?? first).href, { waitUntil: 'load' })
    await pause(page, 1000)
    network.slow = false
  },
  async 'phone menu'({ page, mark }) {
    await page.goto(base + START)
    await pause(page)
    await page.click('button.sl-menu-button')
    await pause(page, 400)
    mark('click')
    await click(page, menuLink)
    await page.waitForLoadState('load')
    await pause(page)
  },
  async 'phone menu, current link'({ page, mark, same }) {
    await page.goto(base + START)
    await pause(page)
    await page.evaluate(() => scrollTo(0, 900))
    await pause(page, 300)
    for (let i = 0; i < 3; i++) {
      await page.click('button.sl-menu-button')
      await pause(page, 300)
      mark('click')
      await click(page, currentLink)
      await pause(page, 300)
    }
    same()
    if (await page.evaluate(() => document.getElementById('starlight__sidebar').matches(':popover-open'))) throw new Error('the phone menu stays open')
  },
  async 'phone menu on a deep page'({ page, fail }) {
    await page.goto(base + DEEP)
    await pause(page)
    await page.click('button.sl-menu-button')
    await pause(page, 500)
    const seen = await page.evaluate(() => {
      const pane = document.getElementById('starlight__sidebar')
      const link = pane.querySelector('a[aria-current="page"]').getBoundingClientRect()
      const view = pane.getBoundingClientRect()
      return link.top >= view.top && link.bottom <= view.bottom
    })
    if (!seen) fail('R8 phone menu', 'the current link is out of view when the menu opens on ' + DEEP)
  },
}
const phone = new Set(['phone menu', 'phone menu, current link', 'phone menu on a deep page'])
const staying = new Set(['current link', 'current link from a section', 'section of this page', 'phone menu, current link', 'phone menu on a deep page'])
const MISSING = '/no-such-page/'
const variants = { 'another page': [{}, { colorScheme: 'light', label: 'light theme' }, { reducedMotion: 'reduce', label: 'reduced motion' }] }

// Splits a case's events into the documents it loaded, each with its frames.
const documentsOf = (events) => {
  const documents = []
  for (const event of events) {
    if (event.kind === 'start') documents.push({ doc: event.doc, start: event.at, frames: [] })
    else if (event.kind === 'frame') documents.findLast((d) => d.doc === event.doc)?.frames.push(event)
  }
  return documents
}
const STATE = ['theme', 'scrolled', 'menuCurrent', 'menuOpen', 'menuScroll', 'popover', 'outline', 'phoneBar']

async function run(browser, name, options, round) {
  const where = name + (options.label ? ' (' + options.label + ')' : '') + ', run ' + round
  const fail = (rule, message) => failures.push(where + ': ' + rule + ': ' + message)
  const context = await browser.newContext({ colorScheme: options.colorScheme ?? 'dark', reducedMotion: options.reducedMotion ?? 'no-preference', ...(phone.has(name) ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : desktop) })
  const events = []
  await context.exposeBinding('__navigation', (_source, event) => events.push(event))
  await context.addInitScript(recorder)
  const page = await context.newPage()
  const printed = []
  page.on('pageerror', (error) => printed.push('throws ' + error.message))
  page.on('console', (message) => {
    if (message.type() !== 'error' && message.type() !== 'warning') return
    // The status of the page that does not exist is the one the case asks for.
    if (name === 'page that does not exist' && /404/.test(message.text()) && /no-such-page/.test(message.location().url ?? '')) return
    printed.push(message.type() + ' ' + message.text())
  })
  const marks = []
  const loadedAfter = () => documentsOf(events).filter((d) => d.start > marks[0]).length
  const checks = {
    page,
    fail,
    mark: (label) => marks.push(Date.now()),
    same: () => {
      const loaded = loadedAfter()
      if (loaded) fail('R2 current link', loaded + ' page loads')
      const top = documentsOf(events).at(-1)?.frames.at(-1)?.s.scrollY
      if (top !== 0) fail('R2 current link', 'the page stays at ' + top)
    },
    outline: (href) => {
      const [document] = documentsOf(events)
      const before = document.frames.filter((f) => f.at < marks[0]).at(-1)
      const frames = document.frames.filter((f) => f.at > marks[0])
      const moved = frames.find((f) => f.s.scrollY !== before.s.scrollY)
      const settled = frames.at(-1)
      if (!moved) fail('R3 outline', 'the page did not scroll')
      else if (settled.s.outline !== href) fail('R3 outline', 'the page settles with ' + settled.s.outline + ' marked after a click on ' + href)
      else if (moved.s.outline !== settled.s.outline) fail('R3 outline', 'the scroll is drawn with ' + moved.s.outline + ' marked, then ' + settled.s.outline)
    },
    place: () => {
      const arrived = documentsOf(events).filter((d) => d.start > marks[0])
      if (!arrived.length) fail('R4 place', 'no page was recorded')
      for (const document of arrived) {
        const first = document.frames[0]
        const settled = document.frames.at(-1)
        if (first && first.s.scrollY !== settled.s.scrollY) fail('R4 place', document.doc + ' is drawn first at ' + first.s.scrollY + ', then at ' + settled.s.scrollY)
      }
    },
    kept: () => {
      const documents = documentsOf(events)
      const before = documents.filter((d) => d.start < marks[0]).at(-1)?.frames.at(-1)?.s
      const after = documents.find((d) => d.start > marks[0])?.frames.at(-1)?.s
      if (!before || !after) fail('R5 menu', 'no page was recorded')
      else if (!(before.menuScroll > 0)) fail('R5 menu', 'the menu did not scroll before the click')
      else if (before.menuOpen !== after.menuOpen || Math.abs(before.menuScroll - after.menuScroll) > 1) fail('R5 menu', 'open groups ' + before.menuOpen + ' become ' + after.menuOpen + ', scroll ' + before.menuScroll + ' becomes ' + after.menuScroll)
    },
  }
  try {
    await cases[name](checks)
  } catch (error) {
    fail('case', error.message.split('\n')[0])
  }
  await context.close()
  const documents = documentsOf(events)
  const arrived = documents.filter((d) => d.start > (marks[0] ?? Infinity))
  if (!staying.has(name) && !arrived.length) fail('R1 first frame', 'no page was recorded after the first click')
  for (const document of arrived) {
    const settled = document.frames.at(-1)?.s
    const path = new URL(document.doc, base).pathname
    if (!settled) fail('R1 first frame', document.doc + ' recorded no frame')
    else if (path !== MISSING && settled.parsed !== 'HMmOT') fail('R1 first frame', document.doc + ' settles without its ' + ['header', 'menu', 'menu footer', 'outline', 'title'].filter((_, i) => !settled.parsed.includes('HMmOT'[i])).join(', '))
    else if (path !== MISSING && settled.menuCurrent !== path) fail('R1 first frame', document.doc + ' settles with ' + settled.menuCurrent + ' as the current link of the menu')
    else if (settled.parsed.includes('O') && !settled.outline) fail('R1 first frame', document.doc + ' settles with no entry of the outline marked')
    else if (settled.parsed.includes('O') && phone.has(name) && !settled.phoneBar) fail('R1 first frame', document.doc + ' settles with an empty phone bar')
    else if (settled.parsed.includes('M') && !settled.chevrons) fail('R6 chevron', document.doc + ' has no chevron to measure')
  }
  for (const document of arrived) {
    // The frames until 900 milliseconds have passed or the case acts again, whichever comes first.
    const end = Math.min(document.start + 900, marks.find((at) => at > document.start) ?? Infinity)
    const window = document.frames.filter((f) => f.at < end)
    const last = window.at(-1)
    for (const frame of window) {
      const differs = STATE.filter((key) => JSON.stringify(frame.s[key]) !== JSON.stringify(last.s[key])).map((key) => key + ' ' + JSON.stringify(frame.s[key]) + ' for ' + JSON.stringify(last.s[key]))
      const missing = [...last.s.parsed].filter((part) => !frame.s.parsed.includes(part))
      if (missing.length) differs.push('not parsed yet: ' + missing.join(''))
      if (differs.length) {
        fail('R1 first frame', document.doc + ' at ' + Math.round(frame.at - document.start) + ' ms: ' + differs.join(', '))
        break
      }
    }
  }
  const turning = documents.find((d) => d.frames.some((f) => f.s.turning > 0))
  if (turning) fail('R6 chevron', turning.doc + ' draws a chevron part of the way turned')
  for (const message of new Set(printed)) fail('R7 printed', message.slice(0, 300))
}

const browser = await chromium.launch(process.env.DOCS_CHANNEL ? { channel: process.env.DOCS_CHANNEL } : {})
for (const name of Object.keys(cases)) {
  for (const options of variants[name] ?? [{}]) {
    for (const round of [1, 2]) await run(browser, name, options, round)
  }
}
const version = browser.version()
await browser.close()
server.close()

if (failures.length) {
  for (const failure of failures) console.error('docs: ' + failure)
  process.exit(1)
}
console.log('docs: every move between pages shows a page whole in its first frame, in Chromium ' + version)
