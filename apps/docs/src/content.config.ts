import { i18nLoader } from '@astrojs/starlight/loaders'
import { docsSchema, i18nSchema } from '@astrojs/starlight/schema'
import { defineCollection } from 'astro:content'
import { glob } from 'astro/loaders'

// The documentation is the `docs/` tree of the repository, read where it
// lives. One copy means GitHub renders a page when someone browses the
// repository and this site renders the same file, and a relative link between
// two pages works in both.
export const collections = {
  docs: defineCollection({
    loader: glob({ base: '../../docs', pattern: '**/[^_]*.md' }),
    schema: docsSchema(),
  }),
  // Starlight reads its translations collection on every build. Declared and
  // empty, it reads as no translations; undeclared, Astro warns of a mistake.
  i18n: defineCollection({ loader: i18nLoader(), schema: i18nSchema() }),
}
