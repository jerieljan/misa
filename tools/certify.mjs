// Regenerate from Markdown before measuring. A passing audit never grants approval.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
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
    'approve-editorial': { type: 'string', multiple: true, default: [] },
    'approve-layout': { type: 'string', multiple: true, default: [] },
    'migrate-approvals': { type: 'boolean' },
    'legacy-bin': { type: 'string' },
    reviewer: { type: 'string' },
  },
})
const layoutSelections = options['approve-layout'].map((selector) => {
  const [id, slide, geometry, extra] = selector.split(':')
  if (!id || extra !== undefined || (slide !== undefined && !/^[1-9]\d*$/.test(slide))
    || (geometry !== undefined && !geometry))
    throw Error('Use --approve-layout SONG-ID, SONG-ID:SLIDE or SONG-ID:SLIDE:GEOMETRY.')
  return { id, slide: slide === undefined ? null : Number(slide), geometry, selector }
})
const approvalIds = [...options.approve, ...options['approve-editorial'], ...layoutSelections.map(({ id }) => id)]
if (approvalIds.length && !options.reviewer?.trim()) throw Error('Supply --reviewer for manual approvals.')
if (!!options['legacy-bin'] !== !!options['migrate-approvals'])
  throw Error('Use --migrate-approvals with --legacy-bin PATH to verify the historical audit.')

const paths = resolveDataPaths({ data: options.data, out: options.out, artwork: options.artwork })
const read = (file) => readFileSync(file, 'utf8')
const load = (file) => JSON.parse(read(file))
const ledger = join(paths.libraryDir, 'readability-approvals.json')
const approvals = Object.assign(Object.create(null), existsSync(ledger) ? load(ledger) : {})
const queue = join(paths.libraryDir, 'readability-holds.json')
const holds = Object.assign(Object.create(null), existsSync(queue) ? load(queue) : {})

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
const env = {
  ...process.env,
  MISA_LIBRARY: paths.outDir,
  MISA_READABILITY: 'Projector',
  MISA_THEME: 'paper',
  ...(paths.artworkDir ? { MISA_ARTWORK: paths.artworkDir } : {}),
}
delete env.MISA_DECK
delete env.MISA_SLIDE
const songs = load(join(paths.outDir, 'catalog.json')).filter((entry) => entry.kind === 'song')
const songIds = new Set(songs.map(({ id }) => id))
for (const id of [...approvalIds, ...options.inspect])
  if (!songIds.has(id)) throw Error('Unknown song version ' + id)

function runAudit(executable, env) {
  const version = execFileSync(executable, ['rehearse', 'engine-hash'], { encoding: 'utf8', env }).trim()
  const output = execFileSync(executable, ['rehearse', 'certify'], {
    encoding: 'utf8',
    maxBuffer: 128 << 20,
    env,
  })
  const records = new Map(songs.map(({ id }) => [id, []]))
  for (const line of output.trim().split('\n').filter(Boolean)) {
    const row = JSON.parse(line)
    if (!records.has(row.deck)) throw Error('Unexpected song in audit ' + row.deck)
    records.get(row.deck).push(row)
  }
  return { version, records }
}

const themes = load(join(paths.outDir, 'themes.json'))
const palette = ({ id, background, text, accent, refrain }) => ({ id, background, text, accent, refrain })
const palettes = themes.map(palette)
const oldThemes = themes.filter((theme) => theme.format !== 'theme/2')

// Old readers reject the entire catalog on encountering a region array.
// Leave the live catalog untouched and reference the same compiled song files.
function historicalAudit(executable) {
  const dir = mkdtempSync(join(paths.outDir, '.legacy-'))
  try {
    const catalog = songs.map((song) => ({ ...song, file: resolve(paths.outDir, song.file) }))
    writeFileSync(join(dir, 'catalog.json'), JSON.stringify(catalog))
    writeFileSync(join(dir, 'themes.json'), JSON.stringify(oldThemes))
    return runAudit(executable, { ...env, MISA_LIBRARY: dir })
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}

// Capture historical evidence before cargo can replace the default release executable.
const legacy = options['legacy-bin'] ? historicalAudit(resolve(options['legacy-bin'])) : null
if (!options.bin) {
  execFileSync('cargo', ['build', '--release', '--locked'], {
    cwd: join(ENGINE_ROOT, 'native'),
    stdio: 'inherit',
  })
}

const { version, records } = runAudit(binary, env)
// Warn once per palette. Artwork, shading and projector conditions still need a visual check.
function luminance(rgb) {
  const [r, g, b] = [16, 8, 0].map((shift) => {
    const c = ((rgb >> shift) & 255) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}
const paletteWarnings = []
for (const palette of palettes) {
  const background = luminance(palette.background)
  for (const field of ['text', 'accent', 'refrain']) {
    const ink = luminance(palette[field])
    const contrast = (Math.max(ink, background) + 0.05) / (Math.min(ink, background) + 0.05)
    if (contrast < 4.5) paletteWarnings.push(`${palette.id} has ${contrast.toFixed(2)}:1 contrast for ${field} against its base color.`)
  }
}
const themeCount = 14 + palettes.length
const presetCount = 4
const configuration = ({ theme, preset }) => theme + '/' + preset
const hasGeometry = ({ geometry }) => typeof geometry === 'string' && geometry.length > 0
const review = options.reviewer?.trim() && {
  reviewer: options.reviewer.trim(),
  reviewed: new Date().toISOString().slice(0, 10),
}

function legacyMatches(fingerprint, version, deckText, rows, colors = palettes) {
  if (!fingerprint) return
  const builtIn = rows.filter(({ theme }) => !theme.startsWith('library:'))
  // The old per-deck hash included palette order and byte-for-byte deck JSON.
  // Removing only the added library rows reconstructs an audit with no library themes.
  for (const [themePalettes, covered] of [[colors, rows], [[], builtIn]]) {
    const oldRows = covered.map(({ geometry, ...row }) => row)
    const hash = createHash('sha256')
      .update(version)
      .update(themePalettes.length ? JSON.stringify(themePalettes) : '')
      .update(deckText)
      .update(JSON.stringify(oldRows))
      .digest('hex')
    if (hash === fingerprint) return covered
  }
}

function saveLayouts(layouts, variants, review) {
  for (const { slide, geometry, rows } of variants) {
    const approvals = layouts[slide] ??= Object.create(null)
    const previous = Object.hasOwn(approvals, geometry) ? approvals[geometry] : undefined
    approvals[geometry] = {
      ...review,
      configurations: [...new Set([...(previous?.configurations ?? []), ...rows.map(configuration)])].sort(),
    }
  }
}

function measureLayouts(rows) {
  const slides = new Map()
  for (const row of rows) {
    if (!slides.has(row.slide)) slides.set(row.slide, new Map())
    const variants = slides.get(row.slide)
    if (!variants.has(row.geometry)) variants.set(row.geometry, { slide: row.slide, geometry: row.geometry, rows: [] })
    variants.get(row.geometry).rows.push(row)
  }
  return slides
}

function inspectSlide(slide, variants, slideRows, approvedLayouts) {
  console.log('Slide ' + slide.slide + (slide.hidden ? ' (hidden)' : ''))
  const words = slide.boxes.flat().join(' ').trim().split(/\s+/)
  for (const { geometry, rows } of variants.values()) {
    const row = rows[0]
    let start = 0
    const lines = row.parts.map((part) =>
      part.words.map((n) => {
        const line = words.slice(start, start + n).join(' ')
        start += n
        return line
      }).join(' / ')).join('  ‖  ')
    const layout = row.issues.includes('Words changed or split') ? '[Inspect changed text in Misa]' : lines
    const status = rows.some(({ issues }) => issues.length) ? 'Needs review'
      : row.fixed ? 'Fixed' : Object.hasOwn(approvedLayouts, geometry) ? 'Approved' : 'Pending'
    console.log('  ' + (layout || '[' + (slide.type || 'no body text') + ']'))
    const choices = rows.map(({ theme, preset }) => theme + ' ' + preset)
    console.log('    ' + (rows.length === slideRows ? 'All configurations' : choices.join(', ')))
    console.log('    ' + status + ' · ' + row.deck + ':' + slide.slide + ':' + geometry)
  }
}

const findings = []
let ledgerChanged = false
const results = songs.map(({ id, title, source, slides, file }) => {
  const deckText = read(join(paths.outDir, file))
  const deck = JSON.parse(deckText)
  const fingerprint = createHash('sha256').update(deckText).digest('hex')
  const rows = records.get(id)
  const expectedRows = themeCount * presetCount
  const slideIds = new Set(deck.slides.map(({ slide }) => slide))
  const combinations = new Set(rows.map((row) => row.slide + '/' + configuration(row)))
  const auditedSlides = new Map()
  for (const row of rows) auditedSlides.set(row.slide, (auditedSlides.get(row.slide) ?? 0) + 1)
  if (slideIds.size !== slides || rows.length !== combinations.size
    || auditedSlides.size !== slides || [...slideIds].some((slide) => auditedSlides.get(slide) !== expectedRows))
    throw Error('Incomplete audit for ' + id)
  if (!rows.every(hasGeometry)) throw Error('The current audit executable must report geometry. Rebuild Misa or use --bin.')

  const layouts = measureLayouts(rows)
  const variants = [...layouts.values()].flatMap((slideLayouts) => [...slideLayouts.values()])
  const responsive = variants.filter(({ rows }) => !rows[0].fixed)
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
  const entry = approvals[id] ?? {}
  const approvedLayouts = entry.layouts ?? Object.create(null)
  let migrated = false
  if (legacy && entry.fingerprint) {
    const covered = legacyMatches(entry.fingerprint, legacy.version, deckText, legacy.records.get(id), oldThemes.map(palette))
    if (covered?.some((row) => !row.fixed) && !covered.some(({ issues }) => issues.length)) {
      // Historical rows only measured word counts and sizes. Never infer positions
      // or font identity from them, and never replace a newer manual review.
      entry.editorial ??= { reviewer: entry.reviewer, reviewed: entry.reviewed, fingerprint }
      entry.legacy = { reviewer: entry.reviewer, reviewed: entry.reviewed, fingerprint: entry.fingerprint }
      delete entry.fingerprint
      delete entry.reviewer
      delete entry.reviewed
      migrated = true
      console.log('Verified legacy editorial review for ' + id + '. Kept existing layout decisions.')
    } else {
      console.log('Could not verify the legacy approval for ' + id)
    }
  }

  const requests = layoutSelections.filter((selection) => selection.id === id)
  if (options.approve.includes(id)) requests.push({ slide: null, selector: id })
  for (const { slide, geometry, selector } of requests) {
    const selected = responsive.filter((variant) =>
      (slide === null || variant.slide === slide) && (geometry === undefined || variant.geometry === geometry))
    if (!selected.length) throw Error('No responsive layouts for ' + selector)
    if ((slide === null && problems.size) || selected.some(({ rows }) => rows.some(({ issues }) => issues.length)))
      throw Error('Cannot approve layouts with automated failures for ' + selector)
    saveLayouts(approvedLayouts, selected, review)
  }
  const editorialRequested = options.approve.includes(id) || options['approve-editorial'].includes(id)
  if (editorialRequested) {
    entry.editorial = { ...review, fingerprint }
    delete holds[id]
  }

  const editorialApproved = entry.editorial?.fingerprint === fingerprint
  const pending = responsive.filter(({ slide, geometry }) => !Object.hasOwn(approvedLayouts[slide] ?? {}, geometry))
  if (editorialApproved && !pending.length && (requests.length || editorialRequested)) {
    delete entry.fingerprint
    delete entry.reviewer
    delete entry.reviewed
  }
  if (migrated || requests.length || editorialRequested) {
    approvals[id] = { ...entry, layouts: approvedLayouts }
    ledgerChanged = true
  }

  const expired = []
  if (entry.fingerprint) expired.push('Legacy approval needs migration or a new review')
  if (entry.editorial && !editorialApproved) expired.push('Editorial review expired because the compiled deck changed')
  const changedSlides = new Set()
  for (const { slide, rows } of pending) {
    const previous = new Set(Object.values(approvedLayouts[slide] ?? {}).flatMap(({ configurations }) => configurations))
    if (rows.some((row) => previous.has(configuration(row)))) changedSlides.add(slide)
  }
  if (changedSlides.size)
    expired.push('Layout review expired because measured layout or font changed (slides ' + [...changedSlides].join(', ') + ')')

  const hold = holds[id]
  if (hold) {
    const label = hold.slides.length === 1 ? 'Slide' : 'Slides'
    const matches = hold.fingerprint === fingerprint || legacyMatches(hold.fingerprint, version, deckText, rows)
    details.push(label + ' ' + hold.slides.join(', ') + (matches ? '' : ' (previous version)') + ' — ' + hold.reason)
  }
  details.push(...expired)
  const status = problems.size ? 'Needs review'
    : hold ? 'Editorial follow-up'
    : fixed.size === slides ? 'Fixed layout'
    : editorialApproved && !pending.length && !expired.length ? 'Certified'
    : 'Passes automated checks'
  if (editorialApproved && pending.length && !changedSlides.size) {
    const slides = [...new Set(pending.map(({ slide }) => slide))]
    details.push('New layouts pending review (slides ' + slides.join(', ') + ')')
  }
  if (details.length) findings.push({ title, source, details, status })
  const summary = [...details]
  if (fixed.size) summary.push('Fixed slides (' + [...fixed].join(', ') + ')')
  if (!editorialApproved) summary.push('Editorial review pending')
  if (pending.length) summary.push('Layout review pending for ' + pending.length + ' of ' + responsive.length + ' variants')
  if (options.inspect.includes(id)) {
    console.log('\n' + id)
    for (const slide of deck.slides)
      inspectSlide(slide, layouts.get(slide.slide), expectedRows, approvedLayouts[slide.slide] ?? {})
    console.log([status, ...summary].join('\n'))
  }
  return {
    id, source, status, fingerprint, details: summary, checks: rows,
    editorialApproved, layoutApproved: responsive.length - pending.length, layoutTotal: responsive.length, expired,
  }
})
if (ledgerChanged) {
  mkdirSync(paths.libraryDir, { recursive: true })
  writeFileSync(ledger, JSON.stringify(approvals, null, 2) + '\n')
}
if ((options.approve.length || options['approve-editorial'].length) && existsSync(queue))
  writeFileSync(queue, JSON.stringify(holds, null, 2) + '\n')

const statuses = ['Needs review', 'Editorial follow-up', 'Passes automated checks', 'Certified', 'Fixed layout']
const counts = statuses.map((status) => [status, results.filter((song) => song.status === status).length])
const summary = counts.map(([status, count]) => status + ' — ' + count).join(' · ')
const presentationsRel = relative(paths.outDir, paths.presentationsDir).replaceAll('\\', '/')
const report = [
  '# Song readability',
  '',
  `Checked ${results.length} song versions across ${themeCount} themes and ${presetCount} presets, including hidden slides.`,
  '',
  findings.length
    ? 'Review the findings below. Numbers refer to slides in the linked source.'
    : 'No automated failures, editorial holds or expired approvals.',
  '',
]
if (paletteWarnings.length) {
  report.push('## Check palette contrast', '', ...paletteWarnings.map((message) => '- ' + message), '')
  for (const warning of paletteWarnings) console.warn(warning)
}
for (const [heading, select] of [
  ['Needs review', (song) => song.status === 'Needs review'],
  ['Editorial follow-up', (song) => song.status === 'Editorial follow-up'],
  ['Approval follow-up', (song) => !['Needs review', 'Editorial follow-up'].includes(song.status)],
]) {
  const entries = findings.filter(select)
  if (!entries.length) continue
  report.push(`## ${heading} (${entries.length})`, '')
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
writeFileSync(jsonPath, JSON.stringify({ version, paletteWarnings, results }) + '\n')
console.log(summary + '\nSee ' + reportPath + ' and ' + jsonPath)
if (options.check && results.some((r) => r.status === 'Needs review' || r.expired.length))
  process.exitCode = 1
