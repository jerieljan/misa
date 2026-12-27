import {readFile, writeFile} from 'node:fs/promises'
const read = name => readFile(new URL('../' + name, import.meta.url), 'utf8')
const catalog = JSON.parse(await read('dist/catalog.json'))
const imported = new Map(JSON.parse(await read('library/catalog.json')).map(r=>[r.id,r.source]))
const decks = []
for (const entry of catalog) {
  const deck = JSON.parse(await read('dist/' + entry.file))
  deck.source = imported.get(deck.id) || entry.source
  decks.push(deck)
}
const font = await readFile(new URL('../themes/inter-latin.woff2', import.meta.url))
const inter = (await read('themes/inter.css')).replace('inter-latin.woff2', 'data:font/woff2;base64,' + font.toString('base64'))
const bundle = {
  css: [await read('themes/classic.css'), await read('viewer/style.css'), inter,
    '/* ' + await read('themes/Inter-LICENSE.txt') + ' */'].join('\n'),
  js: (await read('tools/paginate.mjs')).replace('export function paginate','function paginate') + '\n' + await read('viewer/app.js'),
  data: JSON.stringify(decks).replaceAll('<','\\u003c')
}
const html = (await read('viewer/index.html')).replace(/@@(css|js|data)@@/g, (_,key)=>bundle[key])
await writeFile(new URL('../Viewer.html', import.meta.url),html)
console.log('Built Viewer.html with', decks.length, 'decks')
