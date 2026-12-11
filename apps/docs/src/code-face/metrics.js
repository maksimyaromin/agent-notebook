/**
 * The code face in numbers, for the build (src/markdown/reading.js) and the head (src/components/Head.astro). The
 * stylesheet's own copy of the sizes is in face.css; the two change together.
 */

/** The width of one character of the code face, upright or italic, in em. */
export const advance = 0.64

/**
 * Inline code is set at the size of the text around it: at 1 em its x-height is 0.55 em against Inter's 0.5425 em at
 * the optical size of a 14 to 16 pixel line, and its stem at weight 400 is 0.0875 em, as Inter's at 400, so a name
 * sits level with the words beside it.
 */
export const inlineSize = 1

/**
 * The narrowest text column the site lays out, in rem: a 320 pixel window less the page's padding, at a root of 16
 * pixels. A paragraph there holds 28 characters of inline code, and a table cell, at 0.875 rem, 32; a name one
 * character shorter is kept whole on a line, with room for a parenthesis beside it.
 */
export const narrowestColumn = 18

/** The narrowest column in which a table is drawn as a table, in rem; a narrower one stacks its rows (content.css). */
export const narrowestTable = 36

/**
 * The files of the code face that the first window of nearly every page draws, preloaded from the head: the upright
 * range of ASCII, for code, and the italic one, for the brand's lockup in the header. The other ranges load when a
 * page has a character in them.
 */
export const preload = ['/woff2/0-MonoLisa-normal.woff2', '/woff2/1-MonoLisa-italic.woff2']
