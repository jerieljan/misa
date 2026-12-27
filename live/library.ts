import { markChoruses } from '../viewer/render.mjs'

export type Page = {
  slide: number
  part?: number
  boxes: string[][]
  hidden?: boolean
  notes?: string
  heading?: string
  sectionName?: string
  section?: string
  use?: string
  media?: unknown[]
  needsReview?: boolean
}
export type Deck = {
  id: string
  group?: string
  title: string
  kind: string
  source: string
  tags?: string[]
  aliases?: string[]
  use?: string
  slides: Page[]
}
export type Frame = Pick<Deck, 'id' | 'kind' | 'title'> & { theme: string; page: Page }
export const number = (p: Page) => p.slide + (p.part ? '.' + p.part : '')
export const group = (d: Deck) => d.kind + ':' + (d.group || d.id)
const fold = (s: string) =>
  s
    .toLowerCase()
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim()

export function indexLibrary(decks: Deck[]) {
  const groups = new Map<string, Deck[]>()
  const index = decks
    .sort((a, b) => a.title.localeCompare(b.title))
    .map((deck) => {
      if (deck.kind === 'song') markChoruses(deck.slides)
      const key = group(deck)
      if (!groups.has(key)) groups.set(key, [])
      groups.get(key)!.push(deck)
      const title = fold(deck.title)
      const metadata = fold(
        [deck.source, deck.use, ...(deck.tags || []), ...(deck.aliases || [])].join(' '),
      )
      const pages = deck.slides.map((page) => {
        const line = page.boxes.flat().join(' ')
        return {
          page,
          line,
          lyrics: fold(line),
          labels: fold([page.heading, page.sectionName, page.section, page.use].join(' ')),
        }
      })
      const terms = [title, metadata, ...pages.map((p) => p.lyrics + ' ' + p.labels)].join(' ')
      return { deck, key, title, pages, terms }
    })

  function search(query: string, kind: string) {
    const q = fold(query)
    const words = q.split(' ')
    const matches = (text: string) => words.every((w) => text.includes(w))
    const ranked = index
      .filter((d) => (!kind || d.deck.kind === kind) && matches(d.terms))
      .map((d) => {
        const title = d.title
        const score = !q
          ? 0
          : title === q
            ? 6
            : title.startsWith(q)
              ? 5
              : title.includes(q)
                ? 4
                : matches(title)
                  ? 3
                  : 0
        const match =
          q && !score
            ? (d.pages.find((p) => p.lyrics.includes(q)) ?? d.pages.find((p) => matches(p.lyrics)))
            : undefined
        // Keep a late match visible even in a long verse.
        const offset = match
          ? Math.max(0, match.lyrics.indexOf(match.lyrics.includes(q) ? q : words[0]) - 10)
          : 0
        const hit = match && {
          page: match.page,
          lyrics: match.lyrics,
          snippet: (offset ? '…' : '') + match.line.slice(offset),
        }
        return {
          deck: d.deck,
          key: d.key,
          score: score || (hit?.lyrics.includes(q) ? 2 : hit ? 1 : 0),
          hit,
        }
      })
      .sort((a, b) => b.score - a.score)
    const seen = new Set<string>()
    return ranked.filter((r) => {
      if (seen.has(r.key)) return false
      seen.add(r.key)
      return true
    })
  }
  return { decks, groups, search }
}
