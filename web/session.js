import { load, edited, quickEdit, sourceKey, setLiveEdit } from './edit.js'
const display = /^\/display\/?$/.test(location.pathname)
const notice = document.querySelector('#notice')
const status = document.querySelector('#status')
let catalog, revision, receive
let connection = 0
let online = false
let sending = false
let queued
const messages = new Map()
function report(kind, message) {
  if (message) messages.set(kind, message)
  else messages.delete(kind)
  status.textContent = [...messages.values()].join(' ')
}

let timer
function noticeForEdit(message) {
  clearTimeout(timer)
  report('edit', message)
  timer = setTimeout(() => report('edit', ''), 5500)
}

async function edit(id, page, source, live) {
  const key = sourceKey(id, page)
  const retry = 'Library is updating. Try editing again.'
  if (!key) return noticeForEdit(retry)
  if (!source) {
    setLiveEdit(live)
    quickEdit(id, page, deck => receive('edited', JSON.stringify([deck])))
    return
  }
  try {
    const response = await fetch('/api/edit-source', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ key, revision }),
    })
    if (response.status === 409) return noticeForEdit(retry)
    if (!response.ok) throw Error()
  } catch {
    noticeForEdit('Could not open Markdown. Check the file and its default app.')
  }
}

async function library() {
  const response = await fetch('/api/library')
  if (response.status === 403) throw Error('Open the presenter on the server computer or use its phone pairing link. Use /display on the projector.')
  if (!response.ok) throw Error('Cannot load the presentation library.')
  return { data: await response.text(), revision: Number(response.headers.get('X-Misa-Revision')) }
}

// Serialize writes so a slow request cannot overtake blackout. Coalesce rapid advances.
async function send(frame) {
  if (display || !online) return
  queued = frame
  if (sending) return
  const session = connection
  sending = true
  try {
    while (queued !== undefined && online) {
      const body = queued
      queued = undefined
      const response = await fetch('/api/frame', {
        method: 'PUT', headers: { 'Content-Type': 'application/json' }, body,
        signal: AbortSignal.timeout(5000),
      })
      if (session !== connection) break
      if (!response.ok) throw Error('Frame rejected')
      report('output', '')
    }
  } catch {
    if (session !== connection) return
    queued = undefined
    setLiveEdit(false)
    receive('hold', '')
    report('output', 'Could not confirm output. Check the display and try again.')
  } finally {
    sending = false
    if (online && queued !== undefined) void send(queued)
  }
}

function connect() {
  const events = new EventSource(display ? '/api/display' : '/api/presenter')
  events.onmessage = ({ data }) => {
    receive('frame', data)
    if (!online) {
      online = true
      report('connection', '')
      receive('online', 'true')
    }
  }
  events.onerror = () => {
    connection++
    online = false
    queued = undefined
    setLiveEdit(false)
    receive('online', 'false')
    if (!display) report('connection', 'Disconnected. Displays hold their last slide.')
  }
  let refresh = 0
  events.addEventListener('status', async event => {
    const state = JSON.parse(event.data)
    receive('displays', String(state.displays))
    report('build', state.failed ? 'Using the previous library. ' + (state.buildError || 'Library build failed.') : '')
    if (state.revision !== revision) {
      const request = ++refresh
      try {
        const next = await library()
        if (request === refresh && next.revision >= state.revision && next.revision !== revision) {
          const updated = load(next.data)
          receive('library', updated.data)
          revision = next.revision
          report('refresh', '')
          if (!state.failed) noticeForEdit(updated.dropped
            ? 'Changes loaded. Quick edits on changed or moved slides were cleared.'
            : 'Library updated.')
        }
      } catch {
        if (request === refresh) report('refresh', 'Library refresh failed. Reload the presenter to retry.')
      }
    }
  })
}

async function loadArtwork() {
  const art = new Map()
  try {
    const manifest = await fetch('/api/artwork/manifest.json')
    if (!manifest.ok) return art
    const names = await manifest.json()
    await Promise.all(
      names.map(async name => {
        const res = await fetch('/api/artwork/' + encodeURIComponent(name))
        if (res.ok) art.set(name, new Uint8Array(await res.arrayBuffer()))
      }),
    )
  } catch {
    // Missing or unreachable artwork falls back to solid backgrounds and text.
  }
  return art
}

// Software rendering spends most of each frame rasterizing pixels on one CPU thread.
// Keep native resolution whenever WebGPU is available, and bound pixel count on CPU fallback.
async function detectRenderer() {
  const view = display ? 'audience display' : 'presenter view'
  if (!window.isSecureContext) {
    const localUrl =
      'http://127.0.0.1' + (location.port ? ':' + location.port : '') + (display ? '/display' : '/')
    return {
      cpu: true,
      warning:
        `[Misa] Running ${view} on an insecure HTTP address (${location.origin}), so this browser disabled WebGPU. ` +
        'Falling back to CPU software rendering with capped resolution; scrolling and transitions may run at a lower frame rate. ' +
        `Open ${localUrl} on the server computer, or serve Misa over trusted HTTPS on a LAN, for hardware WebGPU acceleration.`,
    }
  }
  if (!navigator.gpu) {
    return {
      cpu: true,
      warning:
        `[Misa] WebGPU is not supported by this browser. Running ${view} with CPU software rendering ` +
        'and capped resolution; scrolling and transitions may run at a lower frame rate.',
    }
  }
  try {
    if (!(await navigator.gpu.requestAdapter())) {
      return {
        cpu: true,
        warning:
          `[Misa] No WebGPU adapter is available. Running ${view} with CPU software rendering ` +
          'and capped resolution; scrolling and transitions may run at a lower frame rate.',
      }
    }
    return { cpu: false, warning: '' }
  } catch (error) {
    return {
      cpu: true,
      warning:
        `[Misa] WebGPU adapter request failed (${error?.message || error}). Running ${view} with CPU software rendering ` +
        'and capped resolution; scrolling and transitions may run at a lower frame rate.',
    }
  }
}

const maxCpuPixels = 1920 * 1080
function cpuScale() {
  const dpr = window.devicePixelRatio || 1
  const area = Math.max(1, window.innerWidth * window.innerHeight)
  const areaLimit = Math.floor(Math.sqrt(maxCpuPixels / area) * 4) / 4
  return Math.min(dpr, 1.5, Math.max(1, areaLimit))
}

async function loadThemes() {
  for (let attempt = 0; attempt < 3; attempt++) {
    try {
      const response = await fetch('/api/themes.json', { signal: AbortSignal.timeout(15000) })
      if (response.status === 404) return '[]'
      if (!response.ok) throw Error('Theme download failed')
      const data = await response.text()
      if (!Array.isArray(JSON.parse(data))) throw Error('Invalid theme catalog')
      return data
    } catch (error) {
      console.warn(error)
    }
  }
  throw Error('Cannot load library themes. Check the connection and reload.')
}

async function start() {
  const rendererPromise = detectRenderer()
  const artworkPromise = loadArtwork()
  if (!display) {
    notice.textContent = 'Opening Misa…'
    const pairingKey = new URLSearchParams(location.hash.slice(1)).get('pair')
    if (pairingKey) {
      history.replaceState(null, '', location.pathname + location.search)
      const response = await fetch('/api/pair', {
        method: 'POST', headers: { Authorization: 'Bearer ' + pairingKey },
      })
      if (!response.ok) throw Error('Pairing failed. Use the phone presenter link from the current server.')
    }
    const initial = await library()
    catalog = load(initial.data).data
    revision = initial.revision
  }
  const [art, renderer] = await Promise.all([artworkPromise, rendererPromise])
  let themes = await loadThemes()
  if (renderer.warning) console.warn(renderer.warning)
  window.misa = {
    display: () => display,
    pixelRatio: cpuScale,
    // An empty box list makes Rune measure contentRect using the same scale.
    pixelBoxes: entry => (window.devicePixelRatio || 1) > cpuScale() ? [] : entry.devicePixelContentBoxSize,
    readability: () => {
      try { return display ? '' : localStorage.getItem('misa.readability') || '' }
      catch { return '' }
    },
    saveReadability: value => {
      try { localStorage.setItem('misa.readability', value); return true }
      catch { return false }
    },
    catalog: () => { const data = catalog; catalog = undefined; return data },
    themes: () => { const data = themes; themes = undefined; return data },
    artwork: name => art.get(name) || new Uint8Array(0),
    send,
    edit, edited,
    enableEditShortcut: enabled => { window.misa.editShortcut = enabled },
    canOpenSource: () => !display && ['127.0.0.1', 'localhost'].includes(location.hostname),
    openDisplay: () => window.open('/display', 'misa-display'),
  }
  const runtime = await import(renderer.cpu ? '/misa-cpu.js' : '/misa.js')
  receive = runtime.receive
  await runtime.default()
  if (window.misa.canOpenSource()) {
    window.addEventListener('keydown', event => {
      if (!window.misa.editShortcut || document.querySelector('#edit').open) return
      if ((event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey &&
          event.key.toLowerCase() === 'e') {
        event.preventDefault()
        event.stopImmediatePropagation()
        if (!event.repeat) receive('source', '')
      }
    }, true)
  }
  document.title = display ? 'Misa · Audience' : 'Misa'
  notice.textContent = ''
  connect()
}
start().catch(error => {
  console.error(error)
  if (!display) notice.textContent = 'Misa could not start. ' + error.message
})
