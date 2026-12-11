/** The copy button carries the text it copies in data-code, with each line break written as this character. */
const lineBreak = String.fromCharCode(0x7f)

/** Makes the copy button of a rendered block copy `lines`, one to a line. */
export function setCopyText(node, lines) {
  if (node.type !== 'element') return
  if (node.tagName === 'button' && node.properties.dataCode !== undefined) node.properties.dataCode = lines.join(lineBreak)
  for (const child of node.children ?? []) setCopyText(child, lines)
}
