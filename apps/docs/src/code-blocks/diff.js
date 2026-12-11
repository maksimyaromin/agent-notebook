/** The classes of each line of a unified diff: inside a hunk, a line that starts with + was added and one with - removed. */
export function hunkMarks(texts) {
  let hunk = false
  return texts.map((text) => {
    if (text.startsWith('@@ ')) {
      hunk = true
      return []
    }
    if (hunk && /^[+-]/.test(text)) return [text.startsWith('+') ? 'is-added' : 'is-removed']
    if (hunk && !text.startsWith(' ')) hunk = false
    return []
  })
}
