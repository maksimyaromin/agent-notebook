/**
 * An Expressive Code plugin that names the kind of every code block and wraps its long lines, so a reader tells a
 * terminal from a file and a person's words from what a program printed, and reads every character without
 * scrolling the block sideways.
 *
 * Every block gets a strip with a name:
 *
 * - A block whose first line starts with `$ `, or a block in a shell language, is a terminal session, titled
 *   Terminal. In a session that begins with `$ `, a line that starts with `$ ` is a command, and so is a line that
 *   follows a command ending in a backslash; every other line is output. Its commands are highlighted by the shell
 *   grammar and its output keeps the theme's plain text colour, and the copy button copies the commands alone,
 *   without their `$ `, so what it copies can be run. In a block in a shell language every line is a command. In
 *   both, the `$ ` is drawn by the stylesheet in front of each command that does not continue the line before it, so
 *   a command looks the same in both.
 * - A block in a language with a name, such as TOML or JSON, is titled with that name unless the fence gives a title.
 * - A block whose every line is an `anb` command line with no `$ ` is a synopsis, titled Synopsis.
 * - A block that draws a tree of files is titled Files, and any other block of text is titled Output.
 * - A fence marked `request` (`\`\`\`text request`) holds what a person typed to an agent. It is titled Request and
 *   set in the text face, since it is a sentence and not a terminal's output.
 *
 * In a unified diff, the lines a hunk adds and removes are marked for the stylesheet to colour.
 *
 * Every block wraps a line wider than the column, and a word of up to `whole` characters is kept whole. This plugin
 * sets each word of code and output (a run of characters between spaces) of up to `whole` characters in a `span.unit`, its
 * parts after a slash, a comma, a colon that no digit follows, or an equals sign in units inside it, and their parts
 * after a hyphen, a dot or an underscore between two letters or digits in units inside those, with an empty
 * `span.break` between two parts, where the stylesheet puts a zero-width space. The stylesheet sets a unit as an
 * inline block no wider than its row, so a word that fits goes to the next row whole and an option keeps its dashes.
 * A longer word flows as text from where its line puts it: its parts of up to `whole` characters are units, a longer part
 * flows at the next level, and a run of letters and digits breaks only where its row ends. None of this adds a
 * character to the text a reader selects or copies. Each line also gets `--word-1` to `--word-4`, the lengths of
 * its four longest units, and `--hang`, the column its text starts at plus two: the first character after its
 * indentation and the lines of a drawn file tree, after the `$ ` the stylesheet draws before a command, or after the
 * tab or the two or more spaces that follow a line number at the start of a line, as in a listing `cat -n` printed.
 * The stylesheet starts every continuation of the line at that column, so a continuation stands two characters right
 * of where its line starts and the layout of the output is kept, unless a row starting there could not hold one of
 * the line's units that a row can hold; then the continuation starts as far right as still holds it, and at least
 * two characters into the block. A request wraps as a paragraph does, its words set in the same spans.
 *
 * @see https://expressive-code.com/reference/plugin-api/
 * @type {() => import('@expressive-code/core').ExpressiveCodePlugin}
 */
/**
 * The longest word or part of code, in characters, that is kept whole: what a continuation row of a code block holds,
 * with half a character to spare, in a window 390 pixels wide. tools/docs/browsers.mjs measures that row and fails when
 * the two disagree.
 */
export const whole = 33

export function codeKinds() {
  const names = { json: 'JSON', toml: 'TOML', yaml: 'YAML', yml: 'YAML', markdown: 'Markdown', md: 'Markdown', diff: 'Diff', js: 'JavaScript', ts: 'TypeScript' }
  const shells = new Set(['sh', 'shell', 'bash', 'zsh', 'console', 'powershell'])
  const prose = new Set(['markdown', 'md'])
  // The copy button carries the text it copies in data-code, with each line break written as this character.
  const lineBreak = String.fromCharCode(0x7f)
  const isRequest = (codeBlock) => codeBlock.meta.split(/\s+/).includes('request')
  const isSession = (codeBlock) => codeBlock.code.startsWith('$ ') || shells.has(codeBlock.language)

  // The kind of a block is read once, from the code as written, before a session's prompts leave its text.
  const kinds = new WeakMap()
  const kindOf = (codeBlock) => {
    if (!kinds.has(codeBlock)) {
      if (isRequest(codeBlock)) kinds.set(codeBlock, 'request')
      else if (isSession(codeBlock)) kinds.set(codeBlock, 'terminal')
      else if (prose.has(codeBlock.language)) kinds.set(codeBlock, 'prose')
      else kinds.set(codeBlock, 'output')
    }
    return kinds.get(codeBlock)
  }
  // For each session that begins with `$ `, the role of each of its lines: a command that opens with `$ `, a command
  // that continues the one before it, or output; and the text of each line of output, set aside while the commands
  // are highlighted.
  const sessions = new WeakMap()

  const titleOf = (codeBlock) => {
    if (names[codeBlock.language]) return names[codeBlock.language]
    const lines = codeBlock.code.split('\n').filter((line) => line.trim() !== '')
    if (lines.length > 0 && lines.every((line) => /^anb [a-z]/.test(line))) return 'Synopsis'
    if (/[├└]/.test(codeBlock.code)) return 'Files'
    return 'Output'
  }

  const classesOf = (node) => [node.properties.className ?? []].flat()
  // Units a line breaks into, from the largest to the smallest: words between spaces; the parts of a word after a
  // slash, a comma, a colon that no digit follows, or an equals sign, so a line and column stay with their file; the
  // parts of those after a hyphen, a dot or an underscore between two letters or digits. Each splitter returns the
  // offsets, inside the unit, at which a new part starts.
  const splitters = [
    (text) => [...text.matchAll(/(?<=[/,=])(?=[^/,:=])|(?<=:)(?=[^/,:=\d])/g)].map((match) => match.index),
    (text) => [...text.matchAll(/(?<=[\p{L}\p{N}][-._])(?=[\p{L}\p{N}])/gu)].map((match) => match.index),
  ]
  // The text runs of a line's code, each with the elements around it, so a unit can be rebuilt across token spans.
  const runsOf = (node, chain = []) =>
    (node.children ?? []).flatMap((child) => {
      if (child.type === 'text') return [{ text: child.value, chain }]
      if (child.type !== 'element') return []
      return runsOf(child, [...chain, child])
    })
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
  // A run that breaks where its row ends keeps a comma at its end with the character before it, in a `span.tie`
  // the stylesheet does not break, so no row begins with a comma.
  const leaf = (runs, text, from, to) =>
    to - from > 2 && text[to - 1] === ',' ? [...rebuild(runs, from, to - 2), { type: 'element', tagName: 'span', properties: { className: ['tie'] }, children: rebuild(runs, to - 2, to) }] : rebuild(runs, from, to)
  // A unit in a `span.unit`, which the stylesheet sets as an inline block no wider than its row: a unit that fits a
  // row moves to the next row whole, and a wider one breaks only inside, between its parts. Its parts follow, each
  // in a span of its own, a break opportunity between each two.
  const unit = (runs, text, from, to, level) => {
    const starts = level < splitters.length ? splitters[level](text.slice(from, to)).map((offset) => from + offset) : []
    if (starts.length === 0 && level < splitters.length) return unit(runs, text, from, to, level + 1)
    const edges = [from, ...starts, to]
    return edges.slice(1).flatMap((end, i) => [...(i ? [breakSpan()] : []), ...(level < splitters.length ? [part(runs, text, edges[i], end, level + 1)] : leaf(runs, text, edges[i], end))])
  }
  const part = (runs, text, from, to, level) => ({ type: 'element', tagName: 'span', properties: { className: ['unit'] }, children: level < splitters.length ? unit(runs, text, from, to, level) : leaf(runs, text, from, to) })
  // A word or part longer than `whole` flows as text, so its first part goes on in the row the text before it
  // leaves and a row is filled before the next begins. Its parts follow each other with a break opportunity between
  // each two; a part up to `whole` long is a unit, and a longer one flows the same way at the next level, or breaks
  // where its row ends at the last. `kept` collects the length of every unit.
  const flow = (runs, text, from, to, level, kept) => {
    const starts = level < splitters.length ? splitters[level](text.slice(from, to)).map((offset) => from + offset) : []
    if (starts.length === 0 && level < splitters.length) return flow(runs, text, from, to, level + 1, kept)
    if (level >= splitters.length) return leaf(runs, text, from, to)
    const edges = [from, ...starts, to]
    return edges.slice(1).flatMap((end, i) => {
      const piece = end - edges[i] <= whole ? (kept.add(end - edges[i]), [part(runs, text, edges[i], end, level + 1)]) : flow(runs, text, edges[i], end, level + 1, kept)
      return [...(i ? [breakSpan()] : []), ...piece]
    })
  }
  // How many of a line's longest unit lengths the line carries for the stylesheet.
  const words = 4
  const columnOf = (indentation) => [...indentation].reduce((column, character) => (character === '\t' ? (Math.floor(column / tabSize) + 1) * tabSize : column + 1), 0)
  const wordsIn = (code, prompt = 0) => {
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
          children.push(...flow(runs, text, from, to, 0, lengths))
          continue
        }
        lengths.add(to - from)
        if (leads && from > 0) children.push(breakSpan())
        const lead = leads ? { className: ['unit', 'lead'], style: '--lead:' + (prompt + columnOf(text.slice(0, from))) + 'ch' } : { className: ['unit'] }
        children.push({ type: 'element', tagName: 'span', properties: lead, children: unit(runs, text, from, to, 0) })
      }
    }
    code.children = children
    return [...lengths].sort((a, b) => b - a).slice(0, words)
  }
  const textOf = (node) => (node.type === 'text' ? node.value : (node.children ?? []).map(textOf).join(''))
  // The column, in characters, at which the text of a line starts; a tab moves to the next multiple of eight.
  const tabSize = 8
  const startOf = (text) => {
    const numbered = /^ *\d+(\t| {2,})(?=\S)/.exec(text)
    const lead = numbered ? numbered[0] : /^[ \t│├└─|]*/.exec(text)[0]
    let column = 0
    for (const character of lead) column = character === '\t' ? (Math.floor(column / tabSize) + 1) * tabSize : column + 1
    return column
  }

  return {
    name: 'code-kinds',
    hooks: {
      // A session's commands are highlighted as a block in a shell language is, so a command reads the same in both:
      // its `$ ` leaves the text and the stylesheet draws it, and each line of output is emptied while the shell
      // grammar reads the block, so no quote or bracket a program printed carries over into the next command, then
      // put back without a colour of its own.
      preprocessLanguage({ codeBlock }) {
        if (kindOf(codeBlock) === 'terminal' && codeBlock.code.startsWith('$ ')) {
          sessions.set(codeBlock, { roles: [], output: new Map() })
          codeBlock.language = 'sh'
        }
      },
      preprocessCode({ codeBlock }) {
        const session = sessions.get(codeBlock)
        if (!session) return
        // A line after a command that ends in a backslash continues that command. A blank line ends the command and
        // is output.
        let continues = false
        codeBlock.getLines().forEach((line, index) => {
          const text = line.text
          const role = text.startsWith('$ ') ? 'opens' : continues && text.trim() !== '' ? 'continues' : 'output'
          session.roles.push(role)
          continues = role !== 'output' && text.trimEnd().endsWith('\\')
          if (role === 'opens') line.editText(0, 2, '')
          if (role === 'output' && text !== '') {
            session.output.set(index, text)
            line.editText(0, text.length, '')
          }
        })
      },
      performSyntaxAnalysis({ codeBlock }) {
        const session = sessions.get(codeBlock)
        if (!session) return
        const lines = codeBlock.getLines()
        for (const [index, text] of session.output) lines[index].editText(0, 0, text)
      },
      preprocessMetadata({ codeBlock }) {
        const props = codeBlock.props
        props.wrap = true
        props.preserveIndent = false
        props.hangingIndent = 0
        switch (kindOf(codeBlock)) {
          case 'request':
            props.frame = 'code'
            props.title = 'Request'
            return
          case 'terminal':
            props.frame = 'terminal'
            props.title ||= 'Terminal'
            return
          default:
            props.frame = 'code'
            props.title ||= titleOf(codeBlock)
        }
      },
      postprocessRenderedBlock({ codeBlock, renderData }) {
        const kind = kindOf(codeBlock)
        const session = sessions.get(codeBlock)
        const shell = kind === 'terminal' && !session
        const wraps = kind !== 'request'
        const commands = []
        let previous = null
        let continues = false
        let hunk = false
        let index = 0
        const visit = (node) => {
          if (node.type !== 'element') return
          const classes = classesOf(node)
          if (node.tagName === 'figure') node.properties.className = [...classes, 'kind-' + kind]
          if (classes.includes('ec-line')) {
            const text = textOf(node)
            const marks = []
            if (session) {
              // A command is copied with the lines that continue it; output is not copied.
              const role = session.roles[index++]
              const command = role !== 'output'
              if (command) commands.push(text)
              marks.push(...(command ? ['is-command', ...(role === 'opens' ? ['is-prompted'] : []), ...(previous === 'output' ? ['follows-output'] : [])] : ['is-output']))
              previous = command ? 'command' : 'output'
            }
            if (shell && text.trim() !== '') {
              marks.push('is-command', ...(continues ? [] : ['is-prompted']))
              continues = text.trimEnd().endsWith('\\')
            }
            const prompt = marks.includes('is-prompted') ? 2 : 0
            let lengths = []
            for (const child of node.children ?? []) if (child.type === 'element' && classesOf(child).includes('code')) lengths = wordsIn(child, prompt)
            if (wraps) node.properties.style = [node.properties.style, '--hang:' + (startOf(text) + prompt + 2), ...lengths.map((length, i) => '--word-' + (i + 1) + ':' + length)].filter(Boolean).join(';')
            // Inside a hunk of a unified diff, a line that starts with + was added and one that starts with - removed.
            if (text.startsWith('@@ ')) hunk = true
            else if (hunk && /^[+-]/.test(text)) marks.push(text.startsWith('+') ? 'is-added' : 'is-removed')
            else if (hunk && !text.startsWith(' ')) hunk = false
            node.properties.className = [...classes, ...marks]
            return
          }
          for (const child of node.children ?? []) visit(child)
        }
        visit(renderData.blockAst)
        if (commands.length === 0) return
        const copyCommands = (node) => {
          if (node.type !== 'element') return
          if (node.tagName === 'button' && node.properties.dataCode !== undefined) node.properties.dataCode = commands.join(lineBreak)
          for (const child of node.children ?? []) copyCommands(child)
        }
        copyCommands(renderData.blockAst)
      },
    },
  }
}

