import { setCopyText } from './code-blocks/copy.js'
import { hunkMarks } from './code-blocks/diff.js'
import { isPrompted, roleMarks, rolesOf } from './code-blocks/session.js'
import { wrapLine } from './code-blocks/wrap.js'

/**
 * An Expressive Code plugin that names the kind of every code block, so a reader tells a terminal from a file and a
 * person's words from what a program printed, and wraps its long lines (src/code-blocks/wrap.js).
 *
 * - A block whose first line starts with `$ `, or a block in a shell language, is a terminal session, titled
 *   Terminal. Its commands are highlighted by the shell grammar, its output keeps the plain text colour, the
 *   stylesheet draws the `$ ` before each command, and the copy button of a session copies its commands alone.
 * - A block in a language with a name, such as TOML or JSON, is titled with that name unless the fence gives a title.
 * - A block whose every line is an `anb` command line with no `$ ` is a synopsis, titled Synopsis.
 * - A block that draws a tree of files is titled Files, and any other block of text is titled Output.
 * - A fence marked `request` (`\`\`\`text request`) holds what a person typed to an agent. It is titled Request and
 *   set in the text face, since it is a sentence and not a terminal's output.
 *
 * @see https://expressive-code.com/reference/plugin-api/
 * @type {() => import('@expressive-code/core').ExpressiveCodePlugin}
 */
export function codeKinds() {
  const names = { json: 'JSON', toml: 'TOML', yaml: 'YAML', yml: 'YAML', markdown: 'Markdown', md: 'Markdown', diff: 'Diff', js: 'JavaScript', ts: 'TypeScript' }
  const shells = new Set(['sh', 'shell', 'bash', 'zsh', 'console', 'powershell'])
  const prose = new Set(['markdown', 'md'])

  // The kind of a block is read once, from the code as written, before a session's prompts leave its text.
  const kinds = new WeakMap()
  const kindOf = (codeBlock) => {
    if (!kinds.has(codeBlock)) {
      if (codeBlock.meta.split(/\s+/).includes('request')) kinds.set(codeBlock, 'request')
      else if (isPrompted(codeBlock.code) || shells.has(codeBlock.language)) kinds.set(codeBlock, 'terminal')
      else if (prose.has(codeBlock.language)) kinds.set(codeBlock, 'prose')
      else kinds.set(codeBlock, 'output')
    }
    return kinds.get(codeBlock)
  }
  // For each terminal block: whether it is a session that begins with `$ `, the role of each of its lines, and the
  // text of each line of output, set aside while the commands are highlighted.
  const terminals = new WeakMap()

  const titleOf = (codeBlock) => {
    if (names[codeBlock.language]) return names[codeBlock.language]
    const lines = codeBlock.code.split('\n').filter((line) => line.trim() !== '')
    if (lines.length > 0 && lines.every((line) => /^anb [a-z]/.test(line))) return 'Synopsis'
    if (/[├└]/.test(codeBlock.code)) return 'Files'
    return 'Output'
  }

  const classesOf = (node) => [node.properties.className ?? []].flat()
  // The elements under `node` that `test` accepts, without the elements inside those.
  const findAll = (node, test) => (node.type !== 'element' ? [] : test(node) ? [node] : (node.children ?? []).flatMap((child) => findAll(child, test)))
  const textOf = (node) => (node.type === 'text' ? node.value : (node.children ?? []).map(textOf).join(''))

  return {
    name: 'code-kinds',
    hooks: {
      // A session's commands are highlighted as a block in a shell language is, so a command reads the same in both:
      // its `$ ` leaves the text and the stylesheet draws it, and each line of output is emptied while the shell
      // grammar reads the block, so no quote or bracket a program printed carries over into the next command, then
      // put back without a colour of its own.
      preprocessLanguage({ codeBlock }) {
        if (kindOf(codeBlock) !== 'terminal') return
        const prompted = isPrompted(codeBlock.code)
        terminals.set(codeBlock, { prompted, roles: [], output: new Map() })
        if (prompted) codeBlock.language = 'sh'
      },
      preprocessCode({ codeBlock }) {
        const terminal = terminals.get(codeBlock)
        if (!terminal) return
        const lines = codeBlock.getLines()
        terminal.roles = rolesOf(
          lines.map((line) => line.text),
          terminal.prompted,
        )
        if (!terminal.prompted) return
        lines.forEach((line, index) => {
          const text = line.text
          if (terminal.roles[index] === 'opens') line.editText(0, 2, '')
          if (terminal.roles[index] === 'output' && text !== '') {
            terminal.output.set(index, text)
            line.editText(0, text.length, '')
          }
        })
      },
      performSyntaxAnalysis({ codeBlock }) {
        const terminal = terminals.get(codeBlock)
        if (!terminal) return
        const lines = codeBlock.getLines()
        for (const [index, text] of terminal.output) lines[index].editText(0, 0, text)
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
        const terminal = terminals.get(codeBlock)
        for (const figure of findAll(renderData.blockAst, (node) => node.tagName === 'figure')) figure.properties.className = [...classesOf(figure), 'kind-' + kind]
        const lines = findAll(renderData.blockAst, (node) => classesOf(node).includes('ec-line'))
        const texts = lines.map(textOf)
        const roles = terminal ? roleMarks(terminal.roles) : texts.map(() => [])
        const hunks = hunkMarks(texts)
        lines.forEach((line, index) => {
          const classes = classesOf(line)
          wrapLine(line, texts[index], roles[index].includes('is-prompted') ? 2 : 0, kind !== 'request')
          line.properties.className = [...classes, ...roles[index], ...hunks[index]]
        })
        // A session's copy button copies its commands, each with the lines that continue it, and no output.
        const commands = terminal?.prompted ? texts.filter((_, index) => terminal.roles[index] !== 'output') : []
        if (commands.length > 0) setCopyText(renderData.blockAst, commands)
      },
    },
  }
}
