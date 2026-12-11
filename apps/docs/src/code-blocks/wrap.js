/**
 * How a code block wraps a line wider than its column. Each word of code (a run of characters between spaces) of up
 * to `whole` characters is set in a `span.unit`, which the stylesheet draws as an inline block no wider than its row,
 * so a word that fits goes to the next row whole. A unit's parts after a separator are units inside it, with an empty
 * `span.break` between two parts, where the stylesheet puts a zero-width space. A longer word flows as text: its parts
 * of up to `whole` characters are units, a longer part flows at the next separators, and a run of letters and digits
 * breaks where its row ends, keeping a comma at its end with the character before it. Each line gets `--hang`, the column its continuations start at, and `--word-1` to
 * `--word-4`, the lengths of its longest units, from which the stylesheet moves a continuation left when a row
 * starting at `--hang` could not hold one of them.
 */

/**
 * The longest word or part of code, in characters, that is kept whole: what a continuation row of a code block holds,
 * with half a character to spare, in a window 390 pixels wide. tools/docs/browsers.mjs measures that row and fails when
 * the two disagree.
 */
export const whole = 33

/**
 * The separators a word breaks at, from the largest parts to the smallest: after a slash, a comma, a colon that no
 * digit follows, or an equals sign, so a line and column stay with their file; then after a hyphen, a dot or an
 * underscore between two letters or digits.
 */
export const separators = [/(?<=[/,=])(?=[^/,:=])|(?<=:)(?=[^/,:=\d])/g, /(?<=[\p{L}\p{N}][-._])(?=[\p{L}\p{N}])/gu]

/** How many of a line's longest unit lengths the line carries for the stylesheet. */
const carried = 4

/** The offsets inside `text` at which a part starts after a separator of the given level. */
const partStarts = (text, level) => (level < separators.length ? [...text.matchAll(separators[level])].map((match) => match.index) : [])

/** The text runs of a line's code, each with the elements around it, so a unit can be rebuilt across token spans. */
const runsOf = (node, chain = []) =>
  (node.children ?? []).flatMap((child) => {
    if (child.type === 'text') return [{ text: child.value, chain }]
    if (child.type !== 'element') return []
    return runsOf(child, [...chain, child])
  })

/** The characters from `from` to `to` of a line's runs, each piece in copies of the token spans around it. */
const rebuild = (runs, from, to) => {
  const out = []
  let at = 0
  for (const run of runs) {
    const start = Math.max(from, at)
    const end = Math.min(to, at + run.text.length)
    if (start < end) {
      let node = { type: 'text', value: run.text.slice(start - at, end - at) }
      for (const element of [...run.chain].reverse()) node = { ...element, properties: { ...element.properties }, children: [node] }
      out.push(node)
    }
    at += run.text.length
  }
  return out
}

const breakSpan = () => ({ type: 'element', tagName: 'span', properties: { className: ['break'] }, children: [] })

/**
 * The characters of a run that breaks where its row ends; a comma at its end stays with the character before it, in
 * a `span.tie` the stylesheet does not break, so no row begins with a comma.
 */
const leaf = (runs, text, from, to) =>
  to - from > 2 && text[to - 1] === ',' ? [...rebuild(runs, from, to - 2), { type: 'element', tagName: 'span', properties: { className: ['tie'] }, children: rebuild(runs, to - 2, to) }] : rebuild(runs, from, to)

/** The parts of a unit at the first level of separators it has, each a unit of its own, with a break between two. */
const splitUnit = (runs, text, from, to, level) => {
  const starts = partStarts(text.slice(from, to), level).map((offset) => from + offset)
  if (starts.length === 0 && level < separators.length) return splitUnit(runs, text, from, to, level + 1)
  const edges = [from, ...starts, to]
  return edges.slice(1).flatMap((end, i) => [...(i ? [breakSpan()] : []), ...(level < separators.length ? [keepPart(runs, text, edges[i], end, level + 1)] : leaf(runs, text, edges[i], end))])
}

/** A part kept whole: a `span.unit` holding its own parts. */
const keepPart = (runs, text, from, to, level) => ({ type: 'element', tagName: 'span', properties: { className: ['unit'] }, children: level < separators.length ? splitUnit(runs, text, from, to, level) : leaf(runs, text, from, to) })

/**
 * A word or part longer than `whole`, set to flow as text, so its first part goes on in the row the text before it
 * leaves. Its parts of up to `whole` characters are kept whole and their lengths added to `kept`.
 */
const flowPart = (runs, text, from, to, level, kept) => {
  const starts = partStarts(text.slice(from, to), level).map((offset) => from + offset)
  if (starts.length === 0 && level < separators.length) return flowPart(runs, text, from, to, level + 1, kept)
  if (level >= separators.length) return leaf(runs, text, from, to)
  const edges = [from, ...starts, to]
  return edges.slice(1).flatMap((end, i) => {
    const piece = end - edges[i] <= whole ? (kept.add(end - edges[i]), [keepPart(runs, text, edges[i], end, level + 1)]) : flowPart(runs, text, edges[i], end, level + 1, kept)
    return [...(i ? [breakSpan()] : []), ...piece]
  })
}

const tabSize = 8

/** The column at which the text after `indentation` starts; a tab moves to the next multiple of eight. */
const columnOf = (indentation) => [...indentation].reduce((column, character) => (character === '\t' ? (Math.floor(column / tabSize) + 1) * tabSize : column + 1), 0)

/**
 * The column at which the text of a line starts: after its indentation and the lines of a drawn file tree, or after
 * the tab or the two or more spaces that follow a line number, as in a listing `cat -n` printed.
 */
const startOf = (text) => {
  const numbered = /^ *\d+(\t| {2,})(?=\S)/.exec(text)
  return columnOf(numbered ? numbered[0] : /^[ \t│├└─|]*/.exec(text)[0])
}

/**
 * Sets the words of a line's code in units and returns the lengths of its longest units. `prompt` is the width of
 * the `$ ` the stylesheet draws before a command.
 */
const setUnits = (code, prompt) => {
  const runs = runsOf(code)
  const text = runs.map((run) => run.text).join('')
  const children = []
  const lengths = new Set()
  for (const match of text.matchAll(/\S+|\s+/g)) {
    const [from, to] = [match.index, match.index + match[0].length]
    if (/^\s/.test(match[0])) children.push(...rebuild(runs, from, to))
    else {
      // The word that starts the line after its indentation is a `span.lead`, and `--lead` the column it starts at,
      // counting the `$ ` the stylesheet puts before a command, so the stylesheet can let it take the rest of the
      // first row. A break opportunity after the indentation lets it, or the first part of a longer word, move to the
      // next row when it fits there and not on the first.
      const leads = text.slice(0, from).trim() === ''
      if (to - from > whole) {
        if (leads && from > 0) children.push(breakSpan())
        children.push(...flowPart(runs, text, from, to, 0, lengths))
        continue
      }
      lengths.add(to - from)
      if (leads && from > 0) children.push(breakSpan())
      const lead = leads ? { className: ['unit', 'lead'], style: '--lead:' + (prompt + columnOf(text.slice(0, from))) + 'ch' } : { className: ['unit'] }
      children.push({ type: 'element', tagName: 'span', properties: lead, children: splitUnit(runs, text, from, to, 0) })
    }
  }
  code.children = children
  return [...lengths].sort((a, b) => b - a).slice(0, carried)
}

/**
 * Sets the words of a rendered line in units and, when `hangs`, gives the line its `--hang` and the lengths of its
 * longest units. `text` is the line's text and `prompt` the width of the `$ ` drawn before it.
 */
export function wrapLine(line, text, prompt, hangs) {
  let lengths = []
  for (const child of line.children ?? []) if (child.type === 'element' && [child.properties.className ?? []].flat().includes('code')) lengths = setUnits(child, prompt)
  if (hangs) line.properties.style = [line.properties.style, '--hang:' + (startOf(text) + prompt + 2), ...lengths.map((length, i) => '--word-' + (i + 1) + ':' + length)].filter(Boolean).join(';')
}
