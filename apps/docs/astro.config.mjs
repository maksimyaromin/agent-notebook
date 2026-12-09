// @ts-check
import starlight from '@astrojs/starlight'
import mermaid from 'astro-mermaid'
import { defineConfig } from 'astro/config'
import starlightLlmsTxt from 'starlight-llms-txt'

import { relativeMarkdownLinks } from './src/relative-links.js'
import { sidebar } from './src/sidebar.js'
import { site } from './src/site.js'

const repository = 'https://github.com/maksimyaromin/agent-notebook'

/**
 * Adds the link rewriter to the Markdown pipeline Astro assembled, so a link
 * written as a path on disk (`../documentation/records.md`, which GitHub
 * renders) becomes the route the site serves.
 *
 * @see https://docs.astro.build/en/reference/configuration-reference/#markdownprocessor
 * @type {import('astro').AstroIntegration}
 */
const linkRewriting = {
  name: 'relative-markdown-links',
  hooks: {
    'astro:config:setup': ({ config }) => {
      const { options } = /** @type {{ options: { hastPlugins: unknown[] } }} */ (
        config.markdown.processor
      )

      options.hastPlugins.push(relativeMarkdownLinks)
    },
  },
}

/** @param {string} slug */
const pageUrl = (slug) => new URL(`/${slug}/`, site).href

export default defineConfig({
  site,
  // The largest chunk is the grammar tooling mermaid's diagram parsers share,
  // about 660 kB minified, fetched only by a page that shows a diagram. The
  // limit sits just above it so that growth past it still warns.
  vite: { build: { chunkSizeWarningLimit: 700 } },
  integrations: [
    mermaid({ theme: 'neutral', autoTheme: true }),
    linkRewriting,
    starlight({
      // Starlight runs its own Markdown transforms only on files under the
      // collection directory it expects; the book lives in `docs/` instead.
      markdown: { processedDirs: ['../../docs'] },
      // A wrapped part of a line keeps the line's indent plus 2 columns, so a
      // wrapped diagnostic or annotation reads as a continuation of its line.
      // A Markdown paragraph gets no extra indent, or it would read as a list
      // item. The copy button still copies the original lines.
      expressiveCode: {
        defaultProps: {
          wrap: true,
          preserveIndent: true,
          hangingIndent: 2,
          overridesByLang: { 'markdown,md': { hangingIndent: 0 } },
        },
      },
      customCss: ['./src/styles/content.css'],
      title: 'agent-notebook',
      description:
        'A dependable CLI for agent working memory, with skills you can make your own.',
      logo: { src: './src/assets/mark.svg', replacesTitle: false },
      // Starlight emits one link for the file named here. The rest are the
      // fallbacks it does not emit: a raster icon for the browsers that take
      // one over an SVG, and the icon a phone uses on its home screen.
      favicon: '/favicon.svg',
      // The 404 page is src/pages/404.astro, so the theme's own route is off.
      disable404Route: true,
      head: [
        { tag: 'link', attrs: { rel: 'icon', href: '/favicon-32.png', sizes: '32x32' } },
        { tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/apple-touch-icon.png' } },
      ],
      social: [{ icon: 'github', label: 'GitHub', href: repository }],
      editLink: { baseUrl: `${repository}/edit/main/` },
      routeMiddleware: './src/route-data.js',
      lastUpdated: true,
      plugins: [
        starlightLlmsTxt({
          projectName: 'agent-notebook',
          description:
            'agent-notebook keeps what a team and its agents know about a repository as Markdown records committed with the code, checks them against the code, and tells an agent session what they hold.',
          details:
            'Records are tasks, rules, decisions and notes. A decision can be bound to lines of code with a checksum, and anb check fails when those lines move, change or are deleted. anb context prints the current task and the rules at the start of a session, and the records bound to a file before the agent changes it; anb setup installs hooks that print the same texts.',
          optionalLinks: [
            {
              label: 'Commands',
              url: pageUrl('documentation/commands'),
              description: 'Every command with its arguments and flags, rendered from the binary.',
            },
            {
              label: 'Records',
              url: pageUrl('documentation/records'),
              description: 'The directory tree, the four record types, their fields, names, links and bindings.',
            },
            {
              label: 'Messages',
              url: pageUrl('documentation/messages'),
              description: 'Every reply, diagnostic and refusal the tool prints, rendered from the binary.',
            },
            {
              label: 'Settings',
              url: pageUrl('documentation/settings'),
              description: 'Every setting with its default and the source of the default.',
            },
          ],
        }),
      ],
      sidebar,
    }),
  ],
})
