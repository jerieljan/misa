// Regenerate from Markdown before measuring. Never grant editorial approval on a build.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { parseArgs } from 'node:util'

const { values: options } = parseArgs({ options: {
  check: { type: 'boolean' },
  inspect: { type: 'string', multiple: true, default: [] },
  approve: { type: 'string', multiple: true, default: [] },
  reviewer: { type: 'string' },
} })
if (options.approve.length && !options.reviewer?.trim())
  throw Error('Supply --reviewer and an --approve ID for each version you reviewed.')
process.chdir(fileURLToPath(new URL('..', import.meta.url)))
const read = file => readFileSync(file, 'utf8')
const load = file => JSON.parse(read(file))
const ledger = 'library/readability-approvals.json'
const approvals = existsSync(ledger) ? load(ledger) : {}
const queue = 'library/readability-holds.json'
const holds = existsSync(queue) ? load(queue) : {}
execFileSync('uv', ['run', 'tools/presentations.py', 'build'], { stdio: 'inherit' })
execFileSync('cargo', ['build', '--release', '--locked'], { cwd: 'native', stdio: 'inherit' })
const songs = load('dist/catalog.json').filter(entry => entry.kind === 'song')
const records = new Map(songs.map(entry => [entry.id, []]))
const output = execFileSync('native/target/release/misa', ['rehearse', 'certify'], {
  encoding: 'utf8', maxBuffer: 128 << 20,
  env: { ...process.env, MISA_LIBRARY: fileURLToPath(new URL('../dist/', import.meta.url)),
    MISA_READABILITY: 'Projector', MISA_THEME: 'paper' },
})
for (const line of output.trim().split('\n')) {
  const row = JSON.parse(line)
  records.get(row.deck).push(row)
}
const engine = createHash('sha256')
const sources = readdirSync('native/src').filter(file => file.endsWith('.rs')).sort()
for (const name of ['native/Cargo.lock', ...sources.map(file => 'native/src/' + file),
  'themes/AlloVariable.ttf', 'themes/SourceSerif4.ttf', 'themes/inter-latin.woff2']) {
  engine.update(readFileSync(name))
}
const version = engine.digest('hex')
const themeCount = 9
const presetCount = 4
const results = songs.map(({ id, source, slides, file }) => {
  const rows = records.get(id)
  const combinations = new Set(rows.map(r => [r.slide, r.theme, r.preset].join('/')))
  if (combinations.size !== slides * themeCount * presetCount || rows.length !== combinations.size)
    throw Error('Incomplete audit for ' + id)
  const inspect = options.inspect.includes(id)
  if (inspect) {
    console.log('\n' + id)
    for (const slide of load('dist/' + file).slides) {
      const words = slide.boxes.flat().join(' ').trim().split(/\s+/)
      const variants = new Map()
      for (const row of rows.filter(r => r.slide === slide.slide)) {
        if (row.issues.includes('Words changed or split')) throw Error('Inspect changed text in Misa')
        let start = 0
        const layout = row.parts.map(part => part.words.map(n => {
          const line = words.slice(start, start + n).join(' ')
          start += n
          return line
        }).join(' / ')).join('  ‖  ')
        if (!variants.has(layout)) variants.set(layout, [])
        variants.get(layout).push(row.theme + ' ' + row.preset)
      }
      console.log('Slide ' + slide.slide + (slide.hidden ? ' (hidden)' : ''))
      for (const [text, choices] of variants) {
        console.log('  ' + (text || '[' + (slide.type || 'no body text') + ']'))
        console.log('    ' + (choices.length === rows.length / slides ? 'All configurations' : choices.join(', ')))
      }
    }
  }
  const fingerprint = createHash('sha256').update(version).update(read('dist/' + file))
    .update(JSON.stringify(rows)).digest('hex')
  const problems = new Map()
  const fixed = new Set()
  for (const row of rows) {
    if (row.fixed) fixed.add(row.slide)
    for (const issue of row.issues) {
      if (!problems.has(issue)) problems.set(issue, new Set())
      problems.get(issue).add(row.slide)
    }
  }
  const details = [...problems].map(([issue, numbers]) => issue + ' (' + [...numbers].join(', ') + ')')
  const stale = !!approvals[id] && approvals[id].fingerprint !== fingerprint
  if (options.approve.includes(id)) {
    if (problems.size || fixed.size === slides) throw Error('Cannot approve ' + id + ' as responsive')
    approvals[id] = { fingerprint, reviewer: options.reviewer.trim(), reviewed: new Date().toISOString().slice(0, 10) }
    delete holds[id]
  }
  const approved = approvals[id]?.fingerprint === fingerprint
  const hold = holds[id]
  if (hold && !approved) {
    const label = hold.slides.length === 1 ? 'Slide' : 'Slides'
    const previous = hold.fingerprint === fingerprint ? '' : ' (previous version)'
    details.push(label + ' ' + hold.slides.join(', ') + previous + ' — ' + hold.reason)
  }
  if (!approved && stale) details.push('Review expired')
  if (fixed.size) details.push('Fixed slides (' + [...fixed].join(', ') + ')')
  const status = problems.size ? 'Needs review' : fixed.size === slides ? 'Fixed layout'
    : approved ? 'Certified' : hold ? 'Editorial follow-up' : 'Passes automated checks'
  if (inspect) console.log([status, ...details].join('\n'))
  return { id, source, status, fingerprint, details, checks: rows }
})
for (const id of [...options.approve, ...options.inspect]) if (!records.has(id)) throw Error('Unknown song version ' + id)
if (options.approve.length) {
  writeFileSync(ledger, JSON.stringify(approvals, null, 2) + '\n')
  if (existsSync(queue)) writeFileSync(queue, JSON.stringify(holds, null, 2) + '\n')
}
const counts = ['Needs review', 'Editorial follow-up', 'Passes automated checks', 'Certified', 'Fixed layout']
  .map(status => [status, results.filter(song => song.status === status).length])
const summary = counts.map(([status, count]) => status + ' — ' + count).join(' · ')
const report = ['# Song readability', '', summary, '',
  `Checks include hidden slides, ${themeCount} themes and ${presetCount} presets. Editorial follow-up means the layout passed but a reviewer raised a concern. ` +
  'Open the source to inspect a finding. See [the review guide](../READABILITY.md) for sign-off.', '']
for (const [status, count] of counts) {
  if (!count) continue
  report.push('## ' + status, '')
  for (const song of results.filter(r => r.status === status)) {
    const link = '[' + song.id + '](../presentations/' + encodeURI(song.source) + ')'
    report.push('- ' + [link, ...song.details].join(' · '))
  }
  report.push('')
}
writeFileSync('dist/READABILITY.md', report.join('\n'))
writeFileSync('dist/readability.json', JSON.stringify({ version, results }) + '\n')
console.log(summary + '\nSee dist/READABILITY.md and dist/readability.json')
if (options.check && results.some(r => r.status === 'Needs review' || r.details.includes('Review expired')))
  process.exitCode = 1
