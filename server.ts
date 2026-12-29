import { createServer, type ServerResponse } from 'node:http'
import { execFile } from 'node:child_process'
import { randomBytes } from 'node:crypto'
import { existsSync, watch } from 'node:fs'
import { readFile } from 'node:fs/promises'
import { networkInterfaces } from 'node:os'
import { join } from 'node:path'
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

function sendStatus() {
  const displays = [...clients.values()].filter(Boolean).length
  for (const [client, display] of clients) {
    if (!display)
      client.write(`event: status\ndata: ${JSON.stringify({ displays, revision, failed })}\n\n`)
  }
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
    ]),
  )
  const decks = yield* Effect.tryPromise(() => loadDecks(paths))
  if (!decks.length) throw Error('No presentations found')
  catalog = JSON.stringify(decks)
  revision++
  failed = false
})
await Effect.runPromise(compile)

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
    path !== '/api/frame' ||
    req.method !== 'PUT' ||
    !sameOrigin ||
    req.headers['content-type'] !== 'application/json'
  )
    return res.writeHead(403).end()
  try {
    let body = ''
    req.setEncoding('utf8')
    for await (const chunk of req) {
      body += chunk
      if (body.length > 256000) return res.writeHead(413).end()
    }
    const value = JSON.parse(body)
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
            // White blocks on black keep the code readable in either terminal theme.
            console.log(`\x1b[97;40m${qr.createASCII(1, 4)}\x1b[0m`)
          }
        }
      }
    }
})
