import { createServer, type ServerResponse } from 'node:http'
import { execFile, spawn } from 'node:child_process'
import { randomBytes } from 'node:crypto'
import { existsSync, watch } from 'node:fs'
import { readFile, realpath, stat } from 'node:fs/promises'
import { networkInterfaces } from 'node:os'
import { dirname, join, sep } from 'node:path'
import { parseArgs, promisify } from 'node:util'
import { Effect } from 'effect'
import qrcode from 'qrcode-generator'
import sirv from 'sirv'
import { loadDecks } from './tools/catalog.mjs'
import { ARTWORK_FILES, ENGINE_ROOT, readConfig, resolveDataPaths } from './tools/paths.mjs'

const { values: cli } = parseArgs({
  options: {
    dev: { type: 'boolean', default: false },
    lan: { type: 'boolean', default: false },
    'remote-presenter': { type: 'boolean', default: false },
    react: { type: 'boolean', default: false },
    data: { type: 'string' },
    out: { type: 'string' },
    artwork: { type: 'string' },
  },
})

const dev = cli.dev
const react = cli.react
const config = readConfig()
const remotePresenter = !dev && !react && (cli['remote-presenter'] || config.remote_presenter === true)
const lan = !dev && (cli.lan || config.lan === true || remotePresenter)
const pairingKey = remotePresenter ? randomBytes(24).toString('base64url') : undefined
const presenterCookie = pairingKey && `misa_presenter=${pairingKey}`
const port = Number(process.env.PORT || 5173)
const paths = resolveDataPaths({ data: cli.data, out: cli.out, artwork: cli.artwork }, config)
const clients = new Map<ServerResponse, boolean>()
let frame = 'null'
let catalog = ''
let revision = 0
let failed = false
let buildError = ''
let sources = new Map<string, string>()

function sendStatus() {
  const displays = [...clients.values()].filter(Boolean).length
  for (const [client, display] of clients) {
    if (!display)
      client.write(`event: status\ndata: ${JSON.stringify({ displays, revision, failed, buildError })}\n\n`)
  }
}

async function openMarkdown(file: string) {
  const root = await realpath(paths.presentationsDir)
  const target = await realpath(file)
  if (!target.startsWith(root + sep) || !target.toLowerCase().endsWith('.md') || !(await stat(target)).isFile())
    return false
  if (process.platform === 'darwin') {
    await promisify(execFile)('open', [target])
    return true
  }
  // Some desktop handlers stay open with the editor. Report immediate launch
  // failures without making the presenter wait for the editor to close.
  const windows = process.platform === 'win32'
  return new Promise<boolean>(resolve => {
    const child = spawn(windows ? 'explorer.exe' : 'xdg-open', [target], {
      detached: true, stdio: 'ignore', windowsHide: true,
    })
    child.once('error', () => resolve(false))
    child.once('exit', code => resolve(code === 0 || (windows && code === 1)))
    child.once('spawn', () => {
      child.unref()
      setTimeout(() => resolve(true), 750).unref()
    })
  })
}

const compile = Effect.gen(function* () {
  yield* Effect.tryPromise(() =>
    promisify(execFile)('uv', [
      'run',
      join(ENGINE_ROOT, 'tools/presentations.py'),
      'build',
      '--source',
      paths.presentationsDir,
      '--out',
      paths.outDir,
      ...(revision ? ['--markdown-only'] : []),
    ]).catch(error => {
      const message = String(error.stderr ?? '').split('\nValueError: ').pop() ?? ''
      buildError = message.startsWith(paths.presentationsDir + sep)
        ? message.replaceAll(paths.presentationsDir + sep, '').replaceAll(ENGINE_ROOT + sep, '').trim().slice(0, 450)
        : ''
      throw error
    }),
  )
  const files = new Map<string, string>()
  const decks = yield* Effect.tryPromise(() => loadDecks(paths, files))
  if (!decks.length) throw Error('No presentations found')
  const next = new Map<string, string>()
  for (const deck of decks) {
    const file = join(paths.presentationsDir, files.get(deck.id)!)
    if (deck.format === 'collection/1') {
      for (const section of deck.sections)
        next.set(deck.id + '/' + section.id, join(dirname(file), 'sections', section.id + '.md'))
    } else next.set(deck.id, file)
  }
  sources = next
  catalog = JSON.stringify(decks)
  revision++
  buildError = ''
  failed = false
})
await Effect.runPromise(compile)
// Freeze the public theme catalog for this session so both windows use the same styles.
const themes = await Effect.runPromise(Effect.tryPromise(() => readFile(join(paths.outDir, 'themes.json'))))

// An edit made during compilation schedules another pass. Publish only complete catalogs.
let dirty = false
let running = false
async function refresh() {
  dirty = true
  if (running) return
  running = true
  while (dirty) {
    dirty = false
    try {
      await Effect.runPromise(compile)
    } catch (error) {
      console.error(error)
      failed = true
    }
    sendStatus()
  }
  running = false
}
let timer: NodeJS.Timeout
watch(paths.presentationsDir, { recursive: true }, (_, file) => {
  if (file && !file.endsWith('.md') && !file.endsWith('preferred.json')) return
  clearTimeout(timer)
  timer = setTimeout(refresh, 180)
})
setInterval(() => {
  for (const client of clients.keys()) client.write(': keepalive\n\n')
}, 10000)

const server = createServer()
const serve = dev
  ? (
      await (
        await import('vite')
      ).createServer({
        root: join(ENGINE_ROOT, 'live'),
        plugins: [(await import('@vitejs/plugin-react')).default()],
        server: { middlewareMode: true, hmr: { server }, fs: { allow: [ENGINE_ROOT] } },
      })
    ).middlewares
  // Read Rune asset sizes at request time so a rebuild cannot leave stale Content-Length headers.
  : sirv(join(ENGINE_ROOT, react ? 'dist/live' : 'dist/web'), {
      single: true,
      gzip: true,
      dev: !react,
    })

server.on('request', async (req, res) => {
  const path = req.url?.split('?')[0]
  if (!path?.startsWith('/api/')) return serve(req, res)
  res.setHeader('Cache-Control', 'no-store')
  if (path === '/api/themes.json') {
    if (req.method !== 'GET' && req.method !== 'HEAD') return res.writeHead(405).end()
    return res.writeHead(200, { 'Content-Type': 'application/json' }).end(themes)
  }
  if (path === '/api/artwork/manifest.json') {
    const dir = paths.artworkDir
    const available = dir ? ARTWORK_FILES.filter((name) => existsSync(join(dir, name))) : []
    return res.writeHead(200, { 'Content-Type': 'application/json' }).end(JSON.stringify(available))
  }
  if (path.startsWith('/api/artwork/')) {
    const name = path.slice('/api/artwork/'.length)
    const dir = paths.artworkDir
    if (!dir || !ARTWORK_FILES.includes(name)) return res.writeHead(404).end()
    const file = join(dir, name)
    if (!existsSync(file)) return res.writeHead(404).end()
    return res.writeHead(200, { 'Content-Type': 'image/jpeg' }).end(await readFile(file))
  }
  const display = path === '/api/display'
  const local =
    req.socket.remoteAddress === '127.0.0.1' &&
    ['127.0.0.1', 'localhost'].includes(req.headers.host?.split(':')[0] || '')
  const sameOrigin = req.headers.origin === 'http://' + req.headers.host
  if (path === '/api/pair') {
    if (!pairingKey || req.method !== 'POST' || !sameOrigin ||
        req.headers.authorization !== `Bearer ${pairingKey}`)
      return res.writeHead(403).end()
    return res.writeHead(204, {
      'Set-Cookie': `${presenterCookie}; HttpOnly; SameSite=Strict; Path=/api/`,
    }).end()
  }
  const paired = presenterCookie && req.headers.cookie?.split(';').some(cookie =>
    cookie.trim() === presenterCookie)
  if (!display && !local && !paired) return res.writeHead(403).end()
  if (path === '/api/library')
    return res.writeHead(200, { 'Content-Type': 'application/json', 'X-Misa-Revision': revision }).end(catalog)
  if (display || path === '/api/presenter') {
    res.writeHead(200, { 'Content-Type': 'text/event-stream' })
    clients.set(res, display)
    res.on('close', () => {
      clients.delete(res)
      sendStatus()
    })
    res.write(`data: ${frame}\n\n`)
    sendStatus()
    return
  }
  if (
    (path !== '/api/frame' && path !== '/api/edit-source') ||
    req.method !== (path === '/api/edit-source' ? 'POST' : 'PUT') ||
    !sameOrigin ||
    req.headers['content-type'] !== 'application/json'
  )
    return res.writeHead(403).end()
  if (path === '/api/edit-source' && !local) return res.writeHead(403).end()
  try {
    let body = ''
    req.setEncoding('utf8')
    for await (const chunk of req) {
      body += chunk
      if (body.length > 256000) return res.writeHead(413).end()
    }
    const value = JSON.parse(body)
    if (path === '/api/edit-source') {
      if (value?.revision !== revision) return res.writeHead(409).end()
      const file = sources.get(value.key)
      if (!file) return res.writeHead(404).end()
      const opened = await Effect.runPromise(
        Effect.tryPromise(() => openMarkdown(file)).pipe(Effect.catch(() => Effect.succeed(false))),
      )
      return res.writeHead(opened ? 204 : 422).end()
    }
    if (value?.black === true && typeof value.transition === 'string') {
      frame = JSON.stringify({ black: true, transition: value.transition })
    } else {
      if (value !== null && (!Array.isArray(value.page.boxes) || value.page.hidden || value.page.notes))
        return res.writeHead(400).end()
      frame = JSON.stringify(value)
    }
    for (const client of clients.keys()) client.write(`data: ${frame}\n\n`)
    res.writeHead(204).end()
  } catch {
    res.writeHead(400).end()
  }
})
server.listen(port, lan ? '0.0.0.0' : '127.0.0.1', () => {
  const address = server.address()
  if (!address || typeof address === 'string') return
  const { port } = address
  console.log(`Library    ${paths.presentationsDir}`)
  console.log(`Presenter  http://127.0.0.1:${port}/`)
  console.log(`Display    http://127.0.0.1:${port}/display`)
  if (lan)
    for (const item of Object.values(networkInterfaces()).flat()) {
      if (item?.family === 'IPv4' && !item.internal) {
        console.log(`LAN display  http://${item.address}:${port}/display`)
        if (pairingKey) {
          const url = `http://${item.address}:${port}/#pair=${pairingKey}`
          console.log(`Phone presenter  ${url}`)
          if (process.stdout.isTTY) {
            const qr = qrcode(0, 'M')
            qr.addData(url)
            qr.make()
            console.log(qr.createASCII(1, 4))
          }
        }
      }
    }
})
