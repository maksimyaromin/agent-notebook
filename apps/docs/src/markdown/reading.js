/**
 * Build-time transforms that set the documentation's Markdown for reading on any screen. Each works on the HTML the
 * Markdown processor produces, so the Markdown stays as GitHub renders it, and no script runs in the reader's
 * browser to lay a page out.
 *
 * @see https://docs.astro.build/en/reference/configuration-reference/#markdownprocessor
 */

const isElement = (node, ...tags) => node?.type === 'element' && (tags.length === 0 || tags.includes(node.tagName))
const elementsOf = (node) => (node.children ?? []).filter((child) => child.type === 'element')
const textOf = (node) => (node.type === 'text' ? node.value : (node.children ?? []).map(textOf).join(''))

/**
 * Labels each cell of a table with the heading of its column, in `data-label`, and gives the rows the ARIA roles of
 * a table. Where the column is too narrow for a table, the stylesheet sets each row as a group of labelled lines,
 * and the roles keep it a table to a screen reader, which would otherwise read the restyled rows as plain text.
 *
 * The table also gets `data-columns`, its number of columns, and the class `figures` when it has three columns at
 * most and every cell after the first column is a short figure such as `12 of 16` or `0.051`. A table of figures stays a table in a narrow
 * column, its figures aligned on their right edge, since its rows are compared. A table of three columns or more
 * with a cell after the first column longer than 80 characters, a sentence, gets the class `entries`: the stylesheet
 * sets it as one group a row at every width, since its columns would otherwise squeeze one another.
 *
 * Every body cell after the first holds its content in a `span.cell-value`, so the stylesheet can set the column's
 * heading beside it as a label; an empty cell gets no label. Tables of one page whose heading rows read the same get
 * the class `aligned` and one set of column widths, a share of the row for each column in proportion to the longest
 * cell of that column in any of them (counted to 60 characters at most), so their columns share their edges.
 */
const longestCounted = 60
const headingsOf = (table) => {
  const head = elementsOf(table).find((section) => isElement(section, 'thead'))
  return head ? elementsOf(elementsOf(head)[0] ?? {}).map((cell) => textOf(cell).trim()) : []
}
const bodyRowsOf = (table) => elementsOf(table).filter((section) => isElement(section, 'tbody')).flatMap(elementsOf)
export function tableLabels() {
  return {
    name: 'table-labels',
    element: {
      filter: ['table'],
      visit(node, ctx) {
        const sections = elementsOf(node).filter((section) => isElement(section, 'thead', 'tbody'))
        const head = sections.find((section) => isElement(section, 'thead'))
        const headings = head ? elementsOf(elementsOf(head)[0] ?? {}).map((cell) => textOf(cell).trim()) : []
        const body = sections.filter((section) => section !== head).flatMap(elementsOf)
        const values = body.flatMap((row) => elementsOf(row).slice(1).map((cell) => textOf(cell).trim()))
        const figures = headings.length <= 3 && values.length > 0 && values.every((value) => value.length <= 12 && /^[\d.,]+( of [\d.,]+)?%?$/.test(value))
        ctx.setProperty(node, 'role', 'table')
        ctx.setProperty(node, 'dataColumns', String(headings.length))
        const sentences = headings.length >= 3 && values.some((value) => value.length > 80)
        const key = headings.join('|')
        const group = elementsOf(ctx.parent(node) ?? {}).filter((other) => isElement(other, 'table') && headingsOf(other).join('|') === key)
        const aligned = !figures && !sentences && headings.length > 0 && group.length > 1
        if (figures) ctx.setProperty(node, 'className', ['figures'])
        if (sentences) ctx.setProperty(node, 'className', ['entries'])
        if (aligned) {
          const longest = headings.map((_, column) =>
            Math.max(1, ...group.flatMap(bodyRowsOf).map((row) => Math.min(longestCounted, textOf(elementsOf(row)[column] ?? { type: 'text', value: '' }).trim().length))),
          )
          const total = longest.reduce((sum, length) => sum + length, 0)
          const cols = longest.map((length) => ({ type: 'element', tagName: 'col', properties: { style: 'width:' + ((100 * length) / total).toFixed(2) + '%' }, children: [] }))
          ctx.setProperty(node, 'className', ['aligned'])
          ctx.setField(node, 'children', [{ type: 'element', tagName: 'colgroup', properties: {}, children: cols }, ...(node.children ?? [])])
        }
        for (const section of sections) {
          ctx.setProperty(section, 'role', 'rowgroup')
          for (const row of elementsOf(section)) {
            ctx.setProperty(row, 'role', 'row')
            elementsOf(row).forEach((cell, column) => {
              ctx.setProperty(cell, 'role', section === head ? 'columnheader' : 'cell')
              if (section === head || textOf(cell).trim() === '') return
              if (headings[column]) ctx.setProperty(cell, 'dataLabel', headings[column])
              if (column === 0) return
              ctx.setField(cell, 'children', [{ type: 'element', tagName: 'span', properties: { className: ['cell-value'] }, children: cell.children ?? [] }])
            })
          }
        }
      },
    },
  }
}

/**
 * Keeps a name in running text whole wherever it fits a line. Each space-separated word of a piece of inline code up
 * to 32 characters long, or 33 in a table cell, is set in a `span.name` that the stylesheet keeps on one line, so
 * `config.toml` moves to the next line whole instead of breaking after its dot. A row of a table stacked in a
 * column of 320 pixels holds 33 characters of inline code. A longer word, which a phone's line may not hold, is set
 * in a `span.long` with an empty `span.break` after each slash, each dot between two letters or digits, each hyphen
 * and each underscore, where the stylesheet puts a zero-width space, so it breaks only at its own separators; in a
 * table wide enough not to be stacked, the stylesheet keeps it on one line, and the table widens its column. Neither
 * adds a character to the text, so the name copies and searches as written.
 */
const longest = 32
const longestInCell = 33
const separator = /(?<=\/)(?!\/)|(?<=[\p{L}\p{N}]\.)(?=[\p{L}\p{N}])|(?<=[\p{L}\p{N}][-_])(?=[\p{L}\p{N}])/u
const breakAfter = () => ({ type: 'element', tagName: 'span', properties: { className: ['break'] }, children: [] })

const wordOf = (word, inCell) =>
  word.length <= (inCell ? longestInCell : longest)
    ? [{ type: 'element', tagName: 'span', properties: { className: ['name'] }, children: [{ type: 'text', value: word }] }]
    : [{ type: 'element', tagName: 'span', properties: { className: ['long'] }, children: word.split(separator).flatMap((part, index) => [...(index === 0 ? [] : [breakAfter()]), { type: 'text', value: part }]) }]

export function nameBreaks() {
  return {
    name: 'name-breaks',
    element: {
      filter: ['code'],
      visit(node, ctx) {
        if (isElement(ctx.parent(node), 'pre')) return
        const children = node.children ?? []
        if (children.length !== 1 || children[0].type !== 'text') return
        let inCell = false
        for (let parent = ctx.parent(node); parent && !inCell; parent = ctx.parent(parent)) inCell = isElement(parent, 'td', 'th')
        const pieces = children[0].value.split(/( +)/).filter((piece) => piece !== '')
        ctx.setField(
          node,
          'children',
          pieces.flatMap((piece) => (piece.trim() === '' ? [{ type: 'text', value: piece }] : wordOf(piece, inCell))),
        )
      },
    },
  }
}

/**
 * Sets a list of facts about one name as a description list. A reference entry is a heading that names one thing,
 * such as a setting, followed by a list in which every item begins with a label and a colon (`- Default: 1000`).
 * GitHub shows it as that list; the site sets each label apart from its value, so a reader finds a fact by its
 * label. A list in which any item lacks such a label stays a list.
 */
const longestLabel = 40

function splitItem(item) {
  const children = item.children ?? []
  const label = []
  for (const [index, child] of children.entries()) {
    const colon = child.type === 'text' ? child.value.indexOf(': ') : -1
    if (colon === -1) {
      if (child.type === 'text' && child.value.includes('\n')) return undefined
      label.push(child)
      continue
    }
    const head = child.value.slice(0, colon)
    const remainder = child.value.slice(colon + 2)
    const labelNodes = [...label, ...(head === '' ? [] : [{ type: 'text', value: head }])]
    const length = labelNodes.map(textOf).join('').length
    if (length === 0 || length > longestLabel) return undefined
    return { label: labelNodes, value: [...(remainder === '' ? [] : [{ type: 'text', value: remainder }]), ...children.slice(index + 1)] }
  }
  return undefined
}

export function factLists() {
  return {
    name: 'fact-lists',
    element: {
      filter: ['ul'],
      visit(node, ctx) {
        const parent = ctx.parent(node)
        const index = ctx.indexOf(node)
        if (!parent || index === undefined) return
        const before = elementsOf({ children: parent.children.slice(0, index) }).at(-1)
        // Starlight wraps a heading with its anchor link in a div.sl-heading-wrapper.
        const heading = isElement(before, 'div') ? elementsOf(before)[0] : before
        if (!isElement(heading, 'h3', 'h4')) return
        const items = elementsOf(node)
        const splits = items.map(splitItem)
        if (items.length < 2 || splits.some((split) => split === undefined)) return
        ctx.replaceNode(node, {
          type: 'element',
          tagName: 'dl',
          properties: { className: ['facts'] },
          children: splits.flatMap(({ label, value }) => [
            { type: 'element', tagName: 'dt', properties: {}, children: label },
            { type: 'element', tagName: 'dd', properties: {}, children: value },
          ]),
        })
      },
    },
  }
}

/**
 * Marks a heading that names one thing as the entry for that name. A heading that is one piece of inline code, such
 * as `### \`delivery.rules\``, or one `anb` command, such as `## anb close`, gets the highest weight the search
 * index gives, so a search for the name ranks its entry above the sections that only mention it. A dotted name also
 * becomes the heading's id, so the address of its entry is the name a reader searched for
 * (`settings/#delivery.rules`) rather than the name with its dots dropped.
 *
 * @see https://pagefind.app/docs/weighting/
 */
const dottedName = /^[a-z0-9][a-z0-9_-]*(\.[a-z0-9_-]+)+$/
const command = /^anb [a-z]+$/

export function nameIds() {
  return {
    name: 'name-ids',
    element: {
      filter: ['h2', 'h3', 'h4'],
      visit(node, ctx) {
        const children = elementsOf(node)
        const text = textOf(node).trim()
        const code = children.length === 1 && isElement(children[0], 'code') && text === textOf(children[0])
        if (!code && !command.test(text)) return
        ctx.setProperty(node, 'dataPagefindWeight', '10')
        if (code && dottedName.test(text)) ctx.setProperty(node, 'id', text)
      },
    },
  }
}
