import { readFile } from 'node:fs/promises'
const read = (name) => readFile(new URL('../' + name, import.meta.url), 'utf8')
export async function loadDecks() {
  const catalog = JSON.parse(await read('dist/catalog.json'))
  const imported = new Map(JSON.parse(await read('library/catalog.json')).map((r) => [r.id, r.source]))
  const decks = []
  for (const entry of catalog) {
    const deck = JSON.parse(await read('dist/' + entry.file))
    deck.source = imported.get(deck.id) || entry.source
    decks.push(deck)
  }
  return decks
}
