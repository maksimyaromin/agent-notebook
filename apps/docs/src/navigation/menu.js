(() => {
  const key = 'anb-menu'
  const list = document.currentScript.previousElementSibling
  const pane = list.closest('[popover]')
  const current = list.querySelector('a[aria-current="page"]')
  let saved = null
  try {
    saved = JSON.parse(sessionStorage.getItem(key))
  } catch {}

  for (const group of list.querySelectorAll('details')) {
    const open = saved?.open?.[group.dataset.group]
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
    if (typeof saved?.scroll === 'number') box.scrollTop = saved.scroll
    if (current && saved?.clicked?.href === current.getAttribute('href')) box.scrollTop += current.getBoundingClientRect().top - saved.clicked.top
    else revealCurrent()
  }
  requestAnimationFrame(restoreScroll)
  pane?.addEventListener('toggle', (event) => {
    if (event.newState === 'open') revealCurrent()
  })

  let clicked = null
  list.addEventListener('click', (event) => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
    const link = event.target.closest('a[href]')
    if (!link) return
    if (link !== current) {
      clicked = { href: link.getAttribute('href'), top: link.getBoundingClientRect().top }
      return
    }
    event.preventDefault()
    if (pane?.matches(':popover-open')) pane.hidePopover()
    if (location.hash) history.pushState(history.state, '', link.href)
    scrollTo({ top: 0, behavior: 'instant' })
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
