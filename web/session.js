// Rune owns the UI. The host handles browser permissions and the LAN session.
const display = /^\/display\/?$/.test(location.pathname)
const notice = document.querySelector('#notice')
const status = document.querySelector('#status')
let catalog, revision, receive
let connection = 0
let online = false
let sending = false
let queued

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
    }
  } catch {
    if (session !== connection) return
    queued = undefined
    receive('hold', '')
    status.textContent = 'Could not confirm output. Check the display and try again.'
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
      receive('online', 'true')
    }
  }
  events.onerror = () => {
    connection++
    online = false
    queued = undefined
    receive('online', 'false')
    if (!display) status.textContent = 'Disconnected. Displays hold their last slide.'
  }
  let refresh = 0
  events.addEventListener('status', async event => {
    const state = JSON.parse(event.data)
    receive('displays', String(state.displays))
    status.textContent = state.failed ? 'Library build failed. Using the previous library.' : ''
    if (state.revision !== revision) {
      const request = ++refresh
      try {
        const next = await library()
        if (request === refresh && next.revision >= state.revision && next.revision !== revision) {
          receive('library', next.data)
          revision = next.revision
        }
      } catch {
        status.textContent = 'Library refresh failed. Reload the presenter to retry.'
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

// High-density phones spend most of a software frame rasterizing pixels.
// Keep CSS coordinates and use the native resolution on WebGPU devices.
async function usesMobileCpu() {
  if (!matchMedia('(pointer: coarse)').matches) return false
  try {
    return !(await navigator.gpu?.requestAdapter())
  } catch {
    return true
  }
}

async function start() {
  const mobileCpuPromise = usesMobileCpu()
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
    catalog = initial.data
    revision = initial.revision
  }
  const [art, mobileCpu] = await Promise.all([artworkPromise, mobileCpuPromise])
  const limit = 1.5
  window.misa = {
    mobileCpu: () => mobileCpu,
    display: () => display,
    pixelRatio: () => Math.min(window.devicePixelRatio, limit),
    // An empty box list makes Rune measure contentRect using the same scale.
    pixelBoxes: entry => window.devicePixelRatio > limit ? [] : entry.devicePixelContentBoxSize,
    readability: () => {
      try { return display ? '' : localStorage.getItem('misa.readability') || '' }
      catch { return '' }
    },
    saveReadability: value => {
      try { localStorage.setItem('misa.readability', value); return true }
      catch { return false }
    },
    catalog: () => { const data = catalog; catalog = undefined; return data },
    artwork: name => art.get(name) || new Uint8Array(0),
    send,
    openDisplay: () => window.open('/display', 'misa-display'),
  }
  const runtime = await import(mobileCpu ? '/misa-mobile.js' : '/misa.js')
  receive = runtime.receive
  await runtime.default()
  document.title = display ? 'Misa · Audience' : 'Misa'
  notice.textContent = ''
  connect()
}
start().catch(error => {
  console.error(error)
  if (!display) notice.textContent = 'Misa could not start. ' + error.message
})
