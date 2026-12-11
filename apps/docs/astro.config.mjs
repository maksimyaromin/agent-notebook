// @ts-check
import starlight from '@astrojs/starlight'
import { defineConfig, fontProviders } from 'astro/config'
import starlightLlmsTxt from 'starlight-llms-txt'

import { codeKinds } from './src/code-kinds.js'
import { factLists, nameBreaks, nameIds, tableLabels } from './src/markdown/reading.js'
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

      options.hastPlugins.push(relativeMarkdownLinks, nameIds, tableLabels, nameBreaks, factLists)
    },
  },
}

/**
 * Keeps two or three hyphens in prose as typed. The Markdown processor sets
 * `--` as an en dash and `---` as an em dash by default, and an option
 * named in plain text, such as `node --test` in a rule's title or a flag in
 * a help line rendered onto a lookup page, would then copy as a command that
 * does not run. Curly quotes and the ellipsis stay as the processor sets them.
 *
 * @see https://docs.astro.build/en/reference/configuration-reference/#markdownprocessor
 * @type {import('astro').AstroIntegration}
 */
const plainDashes = {
  name: 'plain-dashes',
  hooks: {
    'astro:config:setup': ({ config }) => {
      const { options } = /** @type {{ options: { features: Record<string, unknown> } }} */ (
        config.markdown.processor
      )

      options.features.smartPunctuation = { dashes: false }
    },
  },
}

/** @param {string} slug */
const pageUrl = (slug) => new URL(`/${slug}/`, site).href

export default defineConfig({
  site,
  // The text face is served from this site and preloaded, and Astro sets a fallback face with its metrics, so a line set
  // before the face arrives keeps its length when it does. The code face is not set here: its files are served under
  // their own names, which this pipeline would change, so its rules and fallbacks are in src/code-face/. Every rule of
  // the stylesheets names a face by its variable alone.
  // https://docs.astro.build/en/guides/fonts/
  fonts: [
    {
      provider: fontProviders.local(),
      name: 'Inter',
      cssVariable: '--font-inter',
      fallbacks: ['sans-serif'],
      // A face that arrives after the first paint is not swapped in, so no line moves under the reader; a reader
      // whose face is late reads that page in the fallback, and the next page in the face from the cache.
      display: 'optional',
      // Inter 4.1 as its authors release it, with optical sizes, so a heading is drawn in the cut for its size; the
      // files are the release's latin subsets, which hold every character the pages set in the text face.
      options: {
        variants: [
          { src: ['./node_modules/inter-ui/variable-latin/InterVariable-subset.woff2'], weight: '100 900', style: 'normal' },
          { src: ['./node_modules/inter-ui/variable-latin/InterVariable-Italic-subset.woff2'], weight: '100 900', style: 'italic' },
        ],
      },
    },
  ],
  // Starlight turns on Astro's prefetch for every link; the speculation rules in src/components/NavigationHead.astro
  // fetch a page ahead instead, and a browser serves the click from that fetch.
  prefetch: false,
  integrations: [
    linkRewriting,
    plainDashes,
    starlight({
      // Starlight runs its own Markdown transforms only on files under the
      // collection directory it expects; the documentation lives in `docs/`
      // instead.
      markdown: { processedDirs: ['../../docs'] },
      // A line wider than the column wraps (src/code-kinds.js), so no block scrolls sideways. A block is drawn in the
      // Catppuccin theme for the reader's colour scheme, Frappé or Latte, with the theme's own surface and syntax
      // colours, a border of 1.5 pixels in the overlay colour, Expressive Code's own radius, sizes, interface face and
      // diff markers (Starlight sets others, which the overrides below restore), and the frame of its kind: a tab with
      // the block's name, or a terminal's title bar. A token the themes set in italic is drawn in the code face's
      // italic, with its script letterforms (face.css).
      expressiveCode: {
        themes: ['catppuccin-frappe', 'catppuccin-latte'],
        plugins: [codeKinds()],
        // The styles of the code blocks go inline, ahead of the first block of a page, instead of into a stylesheet
        // linked from there: Firefox draws a page before a stylesheet linked from its body arrives, and every block,
        // with what follows it, would move when the stylesheet applied.
        emitExternalStylesheet: false,
        useStarlightUiThemeColors: false,
        styleOverrides: {
          borderColor: 'var(--overlay-0)',
          borderWidth: '1.5px',
          borderRadius: '0.3rem',
          codeFontFamily: 'var(--__sl-font-mono)',
          codeFontSize: '0.85rem',
          codeLineHeight: '1.65',
          codePaddingBlock: '1rem',
          codePaddingInline: '1.35rem',
          uiFontFamily: "ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,'Helvetica Neue',Arial,'Noto Sans',sans-serif,'Apple Color Emoji','Segoe UI Emoji','Segoe UI Symbol','Noto Color Emoji'",
          uiFontSize: '0.9rem',
          uiFontWeight: '400',
          frames: {
            shadowColor: 'transparent',
            inlineButtonBorder: 'var(--overlay-0)',
            inlineButtonForeground: 'var(--subtext-0)',
            inlineButtonBackground: 'var(--surface-1)',
            inlineButtonBackgroundIdleOpacity: '0',
            inlineButtonBackgroundHoverOrFocusOpacity: '0.35',
            inlineButtonBackgroundActiveOpacity: '0.5',
          },
          textMarkers: {
            lineDiffIndicatorMarginLeft: '0.3rem',
            defaultChroma: '40',
            backgroundOpacity: '50%',
          },
        },
      },
      customCss: [
        './src/code-face/face.css',
        './src/styles/theme.css',
        './src/styles/prose.css',
        './src/styles/content.css',
        './src/styles/frame.css',
      ],
      components: {
        Head: './src/components/Head.astro',
        PageFrame: './src/components/PageFrame.astro',
        TwoColumnContent: './src/components/TwoColumnContent.astro',
        Header: './src/components/Header.astro',
        ThemeSelect: './src/components/ThemeSelect.astro',
        PageTitle: './src/components/PageTitle.astro',
        Hero: './src/components/Hero.astro',
        EditLink: './src/components/EditLink.astro',
        SiteTitle: './src/components/SiteTitle.astro',
        MobileMenuToggle: './src/components/MobileMenuToggle.astro',
        PageSidebar: './src/components/PageSidebar.astro',
        Pagination: './src/components/Pagination.astro',
        // Moving between pages: src/navigation/.
        Sidebar: './src/components/Sidebar.astro',
        Footer: './src/components/Footer.astro',
      },
      title: 'agent-notebook',
      description:
        'A notebook in your repository that your coding agents keep: they write down the rules and decisions you make as you work, every session gets the ones that apply to it, and a check fails when code changes under a decision.',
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
            'agent-notebook is a notebook in your repository that your coding agents keep, shared by everyone who works there and every agent they use. The agents write down the rules and decisions you make as you work, at the steps of your process that a paragraph in CLAUDE.md or AGENTS.md names. A decision bound to a piece of code fails anb check when that code changes, until someone says whether it still holds.',
          details:
            'A rule that names no path is listed by title when a session starts. The rules and decisions bound to a file arrive the first time in a session the agent works with that file: when it reads or changes the file with its file tools, points a search tool at it, or names it in a shell command. In Claude Code and Codex, the hooks that anb setup installs print these texts, and in Pi its extension does. Codex runs the hooks once a person has reviewed them, and Pi loads the extension once the project is trusted. An agent without hooks gets the same texts from anb context and anb context <path>. A session that starts on a task\'s branch opens on the task and its last log entry, in any clone. When the lines under a decision change, anb check fails and names the decision until someone binds it again, edits it, supersedes it or archives it; lines that only shift or are indented together still pass. The check calls no model and uses no network.',
          optionalLinks: [
            {
              label: 'Commands',
              url: pageUrl('documentation/commands'),
              description: 'Every command with its arguments and flags, rendered from the binary.',
            },
            {
              label: 'Records',
              url: pageUrl('documentation/records'),
              description: 'The directory tree, the record types, their fields, names, links and bindings.',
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
