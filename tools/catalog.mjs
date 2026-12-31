import { existsSync } from 'node:fs'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { resolveDataPaths } from './paths.mjs'

export async function loadDecks(options = {}, sources = new Map()) {
  const { outDir, libraryDir } = options.outDir ? options : resolveDataPaths(options)
  const catalog = JSON.parse(await readFile(join(outDir, 'catalog.json'), 'utf8'))
  const importCatalog = join(libraryDir, 'catalog.json')
  const imported = existsSync(importCatalog)
    ? new Map(JSON.parse(await readFile(importCatalog, 'utf8')).map((r) => [r.id, r.source]))
    : new Map()
  const decks = []
  for (const entry of catalog) {
    const deck = JSON.parse(await readFile(join(outDir, entry.file), 'utf8'))
    // Imported display names can point to the original PowerPoint instead of Markdown.
    sources.set(deck.id, entry.source)
    deck.source = imported.get(deck.id) || entry.source
    decks.push(deck)
  }
  return decks
}
