/** Whether a line opens a command with the prompt `$ `. */
export const isPrompted = (text) => text.startsWith('$ ')

/**
 * The role of each line of a terminal block: `opens` for a line that starts a command, `continues` for a line after
 * a command that ends in a backslash, `output` for any other line of a session, and `blank` for an empty line of a
 * block in a shell language. In a session (`prompted`) a command opens with `$ `, and a blank line ends a command
 * and is output; in a block in a shell language every line that is not blank is a command.
 */
export function rolesOf(texts, prompted) {
  let continues = false
  return texts.map((text) => {
    const blank = text.trim() === ''
    const role = prompted ? (isPrompted(text) ? 'opens' : continues && !blank ? 'continues' : 'output') : blank ? 'blank' : continues ? 'continues' : 'opens'
    if (role !== 'blank') continues = role !== 'output' && text.trimEnd().endsWith('\\')
    return role
  })
}

/**
 * The classes each line of a terminal block gets from its role: `is-command`, with `is-prompted` where the
 * stylesheet draws a `$ ` before it and `follows-output` on a command after output, or `is-output`.
 */
export function roleMarks(roles) {
  let previous = null
  return roles.map((role) => {
    if (role === 'blank') return []
    if (role === 'output') {
      previous = role
      return ['is-output']
    }
    const marks = ['is-command', ...(role === 'opens' ? ['is-prompted'] : []), ...(previous === 'output' ? ['follows-output'] : [])]
    previous = role
    return marks
  })
}
