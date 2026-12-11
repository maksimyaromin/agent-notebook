/**
 * The files of the code face that the first window of nearly every page draws, preloaded from the head
 * (src/components/Head.astro): the upright range of ASCII, for code, and the italic one, for the brand's lockup in
 * the header. The other ranges load when a page has a character in them.
 */
export const preload = ['/woff2/0-MonoLisa-normal.woff2', '/woff2/1-MonoLisa-italic.woff2']
