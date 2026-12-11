/**
 * How code draws its letters, for the whole site, in one place.
 *
 * - `upright`: inline code and every token of a code block are upright, in the face's default letterforms. The build
 *   takes italic out of the syntax themes (astro.config.mjs).
 * - `script`: inline code is set in the face's italic with its script letterforms (the feature `ss02`), and the
 *   tokens the syntax themes set in italic (comments, parameters, some keywords) are drawn the same way; script.css
 *   beside this file holds those rules, and the build adds it to the stylesheets.
 *
 * @type {'upright' | 'script'}
 */
export const letterforms = 'upright'
