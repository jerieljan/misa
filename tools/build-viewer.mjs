import { readFile, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs } from 'node:util'
import { loadDecks } from './catalog.mjs'
import { ENGINE_ROOT, resolveDataPaths } from './paths.mjs'

const { values: options } = parseArgs({
  options: {
    data: { type: 'string' },
    out: { type: 'string' },
    html: { type: 'string' },
  },
})

const paths = resolveDataPaths({ data: options.data, out: options.out })
const readEngine = (name) => readFile(join(ENGINE_ROOT, name), 'utf8')
const decks = await loadDecks(paths)
const font = await readFile(join(ENGINE_ROOT, 'themes/inter-latin.woff2'))
const inter = (await readEngine('themes/inter.css')).replace(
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
    await readEngine('themes/classic.css'),
    await readEngine('viewer/slides.css'),
    await readEngine('viewer/style.css'),
    inter,
    '/* ' + (await readEngine('themes/Inter-LICENSE.txt')) + ' */',
  ].join('\n'),
  js: await script.outputs[0].text(),
  data: JSON.stringify(decks).replaceAll('<', '\\u003c'),
}
const html = (await readEngine('viewer/index.html')).replace(/@@(css|js|data)@@/g, (_, key) => bundle[key])
const target = options.html ? resolve(options.html) : join(paths.dataDir, 'Viewer.html')
await writeFile(target, html)
console.log('Built', target, 'with', decks.length, 'decks')
