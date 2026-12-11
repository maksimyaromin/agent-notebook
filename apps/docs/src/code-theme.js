/**
 * The colours of code blocks, one theme for each colour scheme. Code takes the text colour; two roles a reader scans a
 * file by carry a hue: values (strings, numbers, constants) and names (keys, keywords, tags, headings of a Markdown
 * file). Comments and punctuation are quieter than code. Nothing is italic or bold. The surfaces are the Catppuccin
 * Frappé and Latte bases, and the hues are the palette's tokens in src/styles/theme.css (text, overlay, success and
 * lavender), converted here from OKLCH to sRGB since Expressive Code reads colours as hex. Expressive Code raises a
 * colour that falls under its minimum contrast against the surface.
 */

/** @param {number} l @param {number} c @param {number} h */
const oklch = (l, c, h) => {
  const a = c * Math.cos((h * Math.PI) / 180)
  const b = c * Math.sin((h * Math.PI) / 180)
  const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3
  const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3
  const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3
  const linear = [
    4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
    -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
    -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
  ]
  const gamma = (v) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055)
  return '#' + linear.map((v) => Math.round(Math.min(1, Math.max(0, gamma(v))) * 255).toString(16).padStart(2, '0')).join('')
}

/**
 * @param {'dark' | 'light'} type
 * @param {{ background: string, header: string, text: string, quiet: string, value: string, name: string }} roles
 */
const theme = (type, roles) => ({
  name: 'agent-notebook-' + type,
  type,
  colors: {
    'editor.background': roles.background,
    'editor.foreground': roles.text,
    'editorGroupHeader.tabsBackground': roles.header,
    'tab.activeBackground': roles.background,
    'tab.activeForeground': roles.text,
    'tab.activeBorderTop': roles.background,
    'tab.border': roles.header,
    'titleBar.activeBackground': roles.header,
    'titleBar.activeForeground': roles.text,
    'terminal.background': roles.background,
    'terminal.foreground': roles.text,
  },
  tokenColors: [
    { settings: { foreground: roles.text } },
    { scope: ['comment', 'punctuation', 'meta.brace', 'keyword.operator'], settings: { foreground: roles.quiet, fontStyle: '' } },
    { scope: ['string', 'constant', 'support.constant', 'markup.inline.raw', 'markup.fenced_code'], settings: { foreground: roles.value, fontStyle: '' } },
    { scope: ['keyword', 'storage', 'entity.name.tag', 'support.type.property-name', 'entity.other.attribute-name', 'meta.mapping.key', 'entity.name.function', 'support.function', 'variable.other.key', 'markup.heading', 'entity.name.section'], settings: { foreground: roles.name, fontStyle: '' } },
    { scope: ['markup.italic', 'markup.bold', 'variable', 'variable.parameter', 'entity.name.type'], settings: { fontStyle: '' } },
  ],
})

export const codeThemes = [
  theme('dark', { background: '#303446', header: '#292c3c', text: oklch(0.92, 0.026, 273), quiet: oklch(0.7, 0.043, 273), value: oklch(0.78, 0.13, 152), name: oklch(0.84, 0.09, 283) }),
  theme('light', { background: '#eff1f5', header: '#e6e9ef', text: oklch(0.34, 0.042, 279), quiet: oklch(0.52, 0.034, 279), value: oklch(0.5, 0.15, 152), name: oklch(0.62, 0.17, 273) }),
]
