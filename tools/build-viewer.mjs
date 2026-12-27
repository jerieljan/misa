import {fileURLToPath} from 'node:url'
import { loadDecks } from './catalog.mjs'
import { readFile, writeFile } from 'node:fs/promises'
const read = (name) => readFile(new URL('../' + name, import.meta.url), 'utf8')
const decks = await loadDecks()
const font = await readFile(new URL('../themes/inter-latin.woff2', import.meta.url))
const inter = (await read('themes/inter.css')).replace(
  'inter-latin.woff2',
  'data:font/woff2;base64,' + font.toString('base64'),
)
const script = await Bun.build({
  entrypoints: [fileURLToPath(new URL('../viewer/app.js', import.meta.url))],
  target: 'browser',
  format: 'iife',
})
if (!script.success) throw new AggregateError(script.logs, 'Could not bundle the offline viewer')
const bundle = {
  css: [
    await read('themes/classic.css'),
    await read('viewer/slides.css'),
    await read('viewer/style.css'),
    inter,
    '/* ' + (await read('themes/Inter-LICENSE.txt')) + ' */',
  ].join('\n'),
  js: await script.outputs[0].text(),
  data: JSON.stringify(decks).replaceAll('<', '\\u003c'),
}
const html = (await read('viewer/index.html')).replace(/@@(css|js|data)@@/g, (_, key) => bundle[key])
await writeFile(new URL('../Viewer.html', import.meta.url), html)
console.log('Built Viewer.html with', decks.length, 'decks')
