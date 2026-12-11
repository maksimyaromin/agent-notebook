(() => {
  const lists = [...document.querySelectorAll('starlight-toc, mobile-starlight-toc')]
  if (!lists.length) return
  const ids = [...lists[0].querySelectorAll('a')].map((link) => decodeURIComponent(link.hash.slice(1)))
  const header = document.querySelector('header')
  const mobile = document.querySelector('mobile-starlight-toc')
  const summary = mobile?.querySelector('summary')

  // A heading below the parser's position is not in the document yet, so the list is kept only once parsing ends.
  let headings = null
  const findHeadings = () => {
    if (headings) return headings
    const found = ids.map((id) => document.getElementById(id)).filter(Boolean)
    if (document.readyState !== 'loading') headings = found
    return found
  }

  let current = null
  const markCurrent = (id) => {
    if (id === current) return
    current = id
    for (const list of lists) {
      for (const link of list.querySelectorAll('a')) {
        if (decodeURIComponent(link.hash.slice(1)) !== id) {
          link.removeAttribute('aria-current')
          continue
        }
        link.setAttribute('aria-current', 'true')
        if (list === mobile) mobile.querySelector('.display-current').textContent = link.textContent
      }
    }
  }
  // Starlight's own rule: the last heading above a line 32 pixels under the header and the phone's bar, plus the
  // 53 pixels of its observer's band.
  const update = () => {
    const found = findHeadings()
    if (!found.length) return
    const line = header.getBoundingClientRect().height + (summary?.offsetParent ? summary.getBoundingClientRect().height : 0) + 32 + 53
    let id = found[0].id
    for (const heading of found) {
      if (heading.getBoundingClientRect().top >= line) break
      id = heading.id
    }
    markCurrent(id)
  }
  requestAnimationFrame(update)
  addEventListener('scroll', update, { passive: true })
  addEventListener('resize', update)
  addEventListener('load', update)
  document.addEventListener('DOMContentLoaded', update)
  document.fonts.addEventListener('loadingdone', update)

  if (mobile) {
    const details = mobile.querySelector('details')
    const close = () => {
      details.open = false
    }
    for (const link of details.querySelectorAll('a')) link.addEventListener('click', close)
    addEventListener('click', (event) => {
      if (!details.contains(event.target)) close()
    })
    addEventListener('keydown', (event) => {
      if (event.key !== 'Escape' || !details.open) return
      const focused = details.contains(document.activeElement)
      close()
      if (focused) summary.focus()
    })
  }
})()
