(() => {
  const fragment = () => {
    try {
      return decodeURIComponent(location.hash.slice(1))
    } catch {
      return location.hash.slice(1)
    }
  }
  const type = window.navigation?.activation?.navigationType
  const restored = type === 'traverse' || type === 'reload'
  const id = fragment()
  // A page painted before its end is parsed can be too short to scroll to its section or to where the reader left it,
  // and an engine may scroll to a fragment only after the first paint.
  if (id || restored) {
    const hold = document.createElement('link')
    hold.rel = 'expect'
    hold.href = '#page-end'
    hold.setAttribute('blocking', 'render')
    document.head.append(hold)
  }
  if (id && !restored) requestAnimationFrame(() => document.getElementById(id)?.scrollIntoView())
})()
