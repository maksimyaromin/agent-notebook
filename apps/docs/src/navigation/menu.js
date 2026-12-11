(() => {
  const key = 'anb-menu'
  const list = document.currentScript.previousElementSibling
  // The menu's pane, which is a popover only in a window too narrow for the menu's margin.
  const pane = list.closest('#starlight__sidebar')
  const current = list.querySelector('a[aria-current="page"]')
  // Session storage is written by other versions of this script and can be edited by hand, so only fields of the right
  // type are taken from it.
  const saved = (() => {
    let record = null
    try {
      record = JSON.parse(sessionStorage.getItem(key))
    } catch {}
    const open = record?.open && typeof record.open === 'object' ? record.open : {}
    const scroll = Number.isFinite(record?.scroll) ? record.scroll : null
    const clicked = typeof record?.clicked?.href === 'string' && Number.isFinite(record.clicked.top) ? record.clicked : null
    return { open, scroll, clicked }
  })()

  for (const group of list.querySelectorAll('details')) {
    const open = saved.open[group.dataset.group]
    if (typeof open === 'boolean') group.open = open
  }
  for (let group = current?.closest('details'); group; group = group.parentElement.closest('details')) group.open = true

  let scroller = null
  const findScroller = () => {
    scroller ??= list.parentElement
    while (scroller && !/auto|scroll/.test(getComputedStyle(scroller).overflowY)) scroller = scroller.parentElement
    return scroller
  }
  const revealCurrent = () => {
    const box = findScroller()
    if (!current || !box) return
    const item = current.getBoundingClientRect()
    const view = box.getBoundingClientRect()
    if (item.top >= view.top && item.bottom <= view.bottom) return
    box.scrollTop += item.top - view.top - (view.height - item.height) / 2
  }
  const restoreScroll = () => {
    const box = findScroller()
    if (!box || box.clientHeight >= box.scrollHeight) return
    if (saved.scroll !== null) box.scrollTop = saved.scroll
    if (current && saved.clicked?.href === current.getAttribute('href')) box.scrollTop += current.getBoundingClientRect().top - saved.clicked.top
    else revealCurrent()
  }
  requestAnimationFrame(restoreScroll)
  pane?.addEventListener('toggle', (event) => {
    if (event.newState === 'open') revealCurrent()
  })

  list.addEventListener('click', (event) => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
    const link = event.target.closest('a[href]')
    if (link !== current) return
    event.preventDefault()
    if (pane?.matches(':popover-open')) pane.hidePopover()
    if (location.hash) history.pushState(history.state, '', link.href)
    scrollTo({ top: 0, behavior: 'instant' })
  })
  // The link of the menu that started the last navigation of this page, if a link of the menu did: a click whose
  // navigation another script prevents starts none, and a later navigation from anywhere else replaces it.
  let clicked = null
  window.navigation?.addEventListener('navigate', (event) => {
    const link = event.sourceElement
    clicked = link && list.contains(link) ? { href: link.getAttribute('href'), top: link.getBoundingClientRect().top } : null
  })
  addEventListener('pagehide', () => {
    const open = {}
    for (const group of list.querySelectorAll('details')) open[group.dataset.group] = group.open
    try {
      sessionStorage.setItem(key, JSON.stringify({ open, scroll: findScroller()?.scrollTop ?? 0, clicked }))
    } catch {}
    clicked = null
  })
})()
