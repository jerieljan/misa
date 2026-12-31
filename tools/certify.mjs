// Regenerate from Markdown before measuring. Never grant editorial approval on a build.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, relative, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import { ENGINE_ROOT, resolveDataPaths } from './paths.mjs'

const { values: options } = parseArgs({
  options: {
    check: { type: 'boolean' },
    data: { type: 'string' },
    out: { type: 'string' },
    artwork: { type: 'string' },
    bin: { type: 'string' },
    inspect: { type: 'string', multiple: true, default: [] },
    approve: { type: 'string', multiple: true, default: [] },
    reviewer: { type: 'string' },
  },
})
if (options.approve.length && !options.reviewer?.trim())
  throw Error('Supply --reviewer and an --approve ID for each version you reviewed.')

const paths = resolveDataPaths({ data: options.data, out: options.out, artwork: options.artwork })
const read = (file) => readFileSync(file, 'utf8')
const load = (file) => JSON.parse(read(file))
const ledger = join(paths.libraryDir, 'readability-approvals.json')
const approvals = existsSync(ledger) ? load(ledger) : {}
const queue = join(paths.libraryDir, 'readability-holds.json')
const holds = existsSync(queue) ? load(queue) : {}

execFileSync(
  'uv',
  [
    'run',
    join(ENGINE_ROOT, 'tools/presentations.py'),
    'build',
    '--source',
    paths.presentationsDir,
    '--out',
    paths.outDir,
  ],
  { stdio: 'inherit' },
)

const binary = options.bin ? resolve(options.bin) : join(ENGINE_ROOT, 'native/target/release/misa')
if (!options.bin) {
  execFileSync('cargo', ['build', '--release', '--locked'], {
    cwd: join(ENGINE_ROOT, 'native'),
    stdio: 'inherit',
  })
}

const env = {
  ...process.env,
  MISA_LIBRARY: paths.outDir,
  MISA_READABILITY: 'Projector',
  MISA_THEME: 'paper',
  ...(paths.artworkDir ? { MISA_ARTWORK: paths.artworkDir } : {}),
}

const version = execFileSync(binary, ['rehearse', 'engine-hash'], { encoding: 'utf8', env }).trim()
const songs = load(join(paths.outDir, 'catalog.json')).filter((entry) => entry.kind === 'song')
const records = new Map(songs.map((entry) => [entry.id, []]))
const output = execFileSync(binary, ['rehearse', 'certify'], {
  encoding: 'utf8',
  maxBuffer: 128 << 20,
  env,
})
for (const line of output.trim().split('\n').filter(Boolean)) {
  const row = JSON.parse(line)
  records.get(row.deck).push(row)
}

// Song layouts use the palette but never the service portrait or templates.
const palettes = load(join(paths.outDir, 'themes.json')).map(({ id, background, text, accent, refrain }) =>
  ({ id, background, text, accent, refrain }))
const themeCount = 14 + palettes.length
const presetCount = 4
const findings = []
const results = songs.map(({ id, title, source, slides, file }) => {
  const deckPath = join(paths.outDir, file)
  const rows = records.get(id)
  const combinations = new Set(rows.map((r) => [r.slide, r.theme, r.preset].join('/')))
  if (combinations.size !== slides * themeCount * presetCount || rows.length !== combinations.size)
    throw Error('Incomplete audit for ' + id)
  const inspect = options.inspect.includes(id)
  if (inspect) {
    console.log('\n' + id)
    for (const slide of load(deckPath).slides) {
      const words = slide.boxes.flat().join(' ').trim().split(/\s+/)
      const variants = new Map()
      for (const row of rows.filter((r) => r.slide === slide.slide)) {
        if (row.issues.includes('Words changed or split')) throw Error('Inspect changed text in Misa')
        let start = 0
        const layout = row.parts
          .map((part) =>
            part.words
              .map((n) => {
                const line = words.slice(start, start + n).join(' ')
                start += n
                return line
              })
              .join(' / '),
          )
          .join('  ‖  ')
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
  const fingerprint = createHash('sha256')
    .update(version)
    .update(palettes.length ? JSON.stringify(palettes) : '')
    .update(read(deckPath))
    .update(JSON.stringify(rows))
    .digest('hex')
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
    approvals[id] = {
      fingerprint,
      reviewer: options.reviewer.trim(),
      reviewed: new Date().toISOString().slice(0, 10),
    }
    delete holds[id]
  }
  const approved = approvals[id]?.fingerprint === fingerprint
  const hold = holds[id]
  const current = [...details]
  if (hold && !approved) {
    const label = hold.slides.length === 1 ? 'Slide' : 'Slides'
    const matches = hold.fingerprint === fingerprint
    const location = label + ' ' + hold.slides.join(', ')
    const note = location + (matches ? '' : ' (previous version)') + ' — ' + hold.reason
    details.push(note)
    if (matches) current.push(note)
  }
  if (current.length)
    findings.push({ title, source, details: current, status: problems.size ? 'Needs review' : 'Editorial follow-up' })
  if (!approved && stale) details.push('Review expired')
  if (fixed.size) details.push('Fixed slides (' + [...fixed].join(', ') + ')')
  const status = problems.size
    ? 'Needs review'
    : fixed.size === slides
      ? 'Fixed layout'
      : approved
        ? 'Certified'
        : hold
          ? 'Editorial follow-up'
          : 'Passes automated checks'
  if (inspect) console.log([status, ...details].join('\n'))
  return { id, source, status, fingerprint, details, checks: rows }
})
for (const id of [...options.approve, ...options.inspect])
  if (!records.has(id)) throw Error('Unknown song version ' + id)
if (options.approve.length) {
  mkdirSync(paths.libraryDir, { recursive: true })
  writeFileSync(ledger, JSON.stringify(approvals, null, 2) + '\n')
  if (existsSync(queue)) writeFileSync(queue, JSON.stringify(holds, null, 2) + '\n')
}
const counts = ['Needs review', 'Editorial follow-up', 'Passes automated checks', 'Certified', 'Fixed layout'].map(
  (status) => [status, results.filter((song) => song.status === status).length],
)
const summary = counts.map(([status, count]) => status + ' — ' + count).join(' · ')
const presentationsRel = relative(paths.outDir, paths.presentationsDir).replaceAll('\\', '/')
const report = [
  '# Song readability',
  '',
  `Checked ${results.length} song versions across ${themeCount} themes and ${presetCount} presets, including hidden slides.`,
  '',
  findings.length
    ? 'Only current layout issues and editorial concerns are listed. Numbers refer to slides in the linked source.'
    : 'No current layout issues or editorial concerns.',
  '',
]
for (const status of ['Needs review', 'Editorial follow-up']) {
  const entries = findings.filter((song) => song.status === status)
  if (!entries.length) continue
  report.push(`## ${status} (${entries.length})`, '')
  for (const song of entries) {
    const title = song.title.replaceAll('[', '\\[').replaceAll(']', '\\]')
    const link = '[' + title + '](<' + encodeURI(presentationsRel + '/' + song.source) + '>)'
    report.push('- ' + [link, ...song.details].join(' · '))
  }
  report.push('')
}
const reportPath = join(paths.outDir, 'READABILITY.md')
const jsonPath = join(paths.outDir, 'readability.json')
writeFileSync(reportPath, report.join('\n'))
writeFileSync(jsonPath, JSON.stringify({ version, results }) + '\n')
console.log(summary + '\nSee ' + reportPath + ' and ' + jsonPath)
if (options.check && results.some((r) => r.status === 'Needs review' || r.details.includes('Review expired')))
  process.exitCode = 1
