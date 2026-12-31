import { memo, useEffect, useLayoutEffect, useMemo, useCallback, useRef, useState } from 'react'
import {
  ArrowLeft,
  ArrowRight,
  BookOpen,
  ChevronLeft,
  ChevronRight,
  Church,
  FileText,
  Keyboard,
  LibraryBig,
  Monitor,
  MonitorUp,
  Moon,
  Music2,
  Palette,
  Play,
  Search,
  X,
  Undo2,
} from 'lucide-react'
import { renderer } from '../viewer/render.mjs'
import { indexLibrary, group, number, type Deck, type Page, type Frame } from './library'
import '../themes/classic.css'
import '../viewer/slides.css'
import '../themes/inter.css'
import './style.css'

const display = location.pathname.replace(/\/$/, '') === '/display'
const measure = document.getElementById('measure')!
const Screen = memo(function Screen({
  deck,
  page,
  theme,
}: {
  deck: Pick<Deck, 'kind' | 'title'>
  page: Page
  theme: string
}) {
  const ref = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    renderer(deck, theme, measure).paint(ref.current, page)
  }, [deck, page, theme])
  return (
    <div data-theme={theme}>
      <div ref={ref} className="screen" />
    </div>
  )
})

export default function App() {
  const [frame, setFrame] = useState<Frame | null>(null)
  const [status, setStatus] = useState({ revision: 0, displays: 0, failed: false })
  const [online, setOnline] = useState(false)
  const [unreachable, setUnreachable] = useState(false)
  const [library, setLibrary] = useState<ReturnType<typeof indexLibrary>>()
  const [error, setError] = useState('')
  useEffect(() => {
    const events = new EventSource(display ? '/api/display' : '/api/presenter')
    events.onmessage = (e) => {
      const next = JSON.parse(e.data)
      setFrame(next?.black ? null : next)
      setOnline(true)
    }
    events.onerror = () => {
      setOnline(false)
      setUnreachable(true)
    }
    events.addEventListener('status', (e) => setStatus(JSON.parse(e.data)))
    return () => events.close()
  }, [])
  useEffect(() => {
    if (!status.revision || !online) return
    const controller = new AbortController()
    fetch('/api/library', { signal: controller.signal })
      .then((r) => r.json())
      .then((data) => {
        setLibrary(indexLibrary(data))
        setError('')
      })
      .catch(() => {
        if (!controller.signal.aborted) setError('Could not load the library. Reload to retry.')
      })
    return () => controller.abort()
  }, [status.revision, online])
  if (display)
    return (
      <div
        className="display"
        onClick={() => document.documentElement.requestFullscreen?.().catch(() => {})}
      >
        {frame && <Screen deck={frame} {...frame} />}
      </div>
    )
  if (!library)
    return (
      <p className="loading">
        {error ||
          (!unreachable || online
            ? 'Opening library…'
            : 'Open the presenter on the server computer at 127.0.0.1.')}
      </p>
    )
  return (
    <Presenter
      library={library}
      frame={frame}
      displays={status.displays}
      online={online}
      warning={
        error ||
        (status.failed
          ? 'Edit could not be loaded. Using the previous library. Check the server log.'
          : '')
      }
    />
  )
}

const kinds: Record<string, string> = {
  song: 'Songs',
  service: 'Services',
  prayer: 'Prayers',
  event: 'Events',
  template: 'Templates',
  uncertain: 'Unclassified',
}
type Props = {
  library: ReturnType<typeof indexLibrary>
  frame: Frame | null
  online: boolean
  displays: number
  warning: string
}

const Results = memo(function Results({
  list,
  results,
  cursor,
  choose,
  selected,
  groups,
}: {
  list: React.RefObject<HTMLElement | null>
  results: ReturnType<Props['library']['search']>
  cursor: number
  choose: (index: number) => void
  selected: string
  groups: Map<string, Deck[]>
}) {
  return (
    <nav ref={list}>
      {results.map(({ deck: d, key, hit }, i) => {
        const Icon =
          d.kind === 'song'
            ? Music2
            : d.kind === 'service'
              ? Church
              : d.kind === 'prayer'
                ? BookOpen
                : FileText
        const count = groups.get(key)!.length
        return (
          <button
            key={key}
            title={d.title}
            aria-current={key === selected}
            className={cursor === i ? 'cursor' : ''}
            onClick={() => choose(i)}
          >
            <Icon />
            <span>
              {d.title}
              {hit && <small>{hit.snippet}</small>}
            </span>
            {count > 1 && <b title={count + ' versions'}>{count}</b>}
          </button>
        )
      })}
      {!results.length && <p>Try fewer words or choose another presentation type.</p>}
    </nav>
  )
})

function Presenter({ library, frame, online, displays, warning }: Props) {
  const [id, setId] = useState(frame?.id || 'all-my-days-pptx-25bfef66')
  const [theme, setTheme] = useState(frame?.theme || 'dawn')
  const [anchor, setAnchor] = useState(frame ? number(frame.page) : '')
  const [service, setService] = useState(frame?.kind === 'service' ? frame.id : '')
  const [query, setQuery] = useState('')
  const [kind, setKind] = useState('')
  const [browse, setBrowse] = useState(false)
  const [cursor, setCursor] = useState(-1)
  const [sendingError, setSendingError] = useState(false)
  const [following, setFollowing] = useState(false)
  const positions = useRef(new Map<string, string>())
  const search = useRef<HTMLInputElement>(null)
  const list = useRef<HTMLElement>(null)
  const strip = useRef<HTMLDivElement>(null)
  const help = useRef<HTMLDialogElement>(null)
  const queue = useRef(Promise.resolve())
  const deck = library.decks.find((d) => d.id === id) || library.decks[0]
  const resume = library.decks.find((d) => d.id === service && d !== deck)
  const versions = library.groups.get(group(deck))!
  const results = useMemo(() => library.search(query, kind), [library, query, kind])
  const pages: Page[] = useMemo(() => renderer(deck, theme, measure).pages(), [deck, theme])
  const page =
    pages.find((p) => number(p) === anchor) ||
    pages.find((p) => p.slide === parseInt(anchor)) ||
    pages.find((p) => !p.hidden) ||
    pages[0]
  const index = pages.indexOf(page)
  const prev = pages.slice(0, index).findLast((p) => !p.hidden)
  const next = pages.slice(index + 1).find((p) => !p.hidden)
  const active =
    following && frame?.id === deck.id && number(frame.page) === number(page) && theme === frame.theme

  useEffect(() => {
    strip.current?.children[index]?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [deck, index])
  useEffect(() => {
    list.current?.children[Math.max(0, cursor)]?.scrollIntoView({ block: 'nearest' })
  }, [cursor, query, kind])
  useEffect(() => {
    setFollowing(false)
  }, [library, online])
  const open = useCallback(
    (d: Deck, slide?: number) => {
      positions.current.set(deck.id, number(page))
      setId(d.id)
      setAnchor(slide ? String(slide) : positions.current.get(d.id) || '')
      if (d.kind === 'service') setService(d.id)
      setBrowse(false)
      setFollowing(false)
      setCursor(-1)
      ;(document.activeElement as HTMLElement)?.blur()
    },
    [deck, page],
  )
  const choose = useCallback(
    (i: number) => {
      const result = results[i]
      if (result) open(result.deck, result.hit?.page.slide)
    },
    [open, results],
  )
  function publish(p?: Page) {
    if (!online || p?.hidden) return
    const { id, title, kind } = deck
    const body = JSON.stringify(
      p
        ? {
            id,
            title,
            kind,
            theme,
            page: { ...p, notes: undefined, media: undefined, transition: undefined },
          }
        : null,
    )
    setFollowing(!!p)
    queue.current = queue.current
      .then(async () => {
        const response = await fetch('/api/frame', {
          method: 'PUT',
          headers: { 'Content-Type': 'application/json' },
          body,
          signal: AbortSignal.timeout(3000),
        })
        if (!response.ok) throw Error()
        setSendingError(false)
      })
      .catch(() => {
        setSendingError(true)
        setFollowing(false)
      })
  }
  function move(p?: Page) {
    if (!p) return
    setAnchor(number(p))
    if (following && !p.hidden) publish(p)
    else setFollowing(false)
  }
  function find() {
    setBrowse(true)
    setCursor(0)
    requestAnimationFrame(() => {
      search.current?.focus()
      search.current?.select()
    })
  }
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (e.ctrlKey || e.altKey || e.metaKey) return
      const target = e.target as HTMLElement
      if (e.key === 'Escape') {
        if (!browse && !target.closest('aside')) publish()
        if (help.current?.open) return
        setBrowse(false)
        target.blur()
        setCursor(-1)
        return
      }
      if (help.current?.open) return
      if (target === search.current) {
        if (e.key === 'Enter') choose(Math.max(0, cursor))
        else if (e.key === 'ArrowDown') setCursor(Math.min(results.length - 1, Math.max(0, cursor) + 1))
        else if (e.key === 'ArrowUp') setCursor(Math.max(0, cursor - 1))
        else return
      } else if (target.matches('select') && e.key !== '/') return
      else if (e.key === '/') find()
      else if (e.key === '?') help.current?.showModal()
      else if (e.key.toLowerCase() === 'b') publish()
      else if (e.key.toLowerCase() === 'f') publish(page)
      else if (
        ['ArrowRight', 'ArrowDown', 'PageDown', ' '].includes(e.key) &&
        !(e.key === ' ' && target.matches('button'))
      )
        move(next)
      else if (['ArrowLeft', 'ArrowUp', 'PageUp'].includes(e.key)) move(prev)
      else if (e.key === 'Home') move(pages.find((p) => !p.hidden))
      else if (e.key === 'End') move(pages.findLast((p) => !p.hidden))
      else return
      e.preventDefault()
    }
    document.addEventListener('keydown', key)
    return () => document.removeEventListener('keydown', key)
  })

  return (
    <div className="desk">
      <aside className={browse ? 'browse' : ''}>
        <header>
          <Church size={23} />
          <strong>Misa</strong>
          <button className="mobile" aria-label="Close library" onClick={() => setBrowse(false)}>
            <X />
          </button>
        </header>
        <label className="search">
          <Search />
          <input
            ref={search}
            type="search"
            placeholder="Search titles or lyrics"
            aria-label="Search titles or lyrics"
            value={query}
            onFocus={() => setCursor(0)}
            onChange={(e) => {
              setQuery(e.target.value)
              setCursor(0)
            }}
          />
          <kbd>/</kbd>
        </label>
        <div className="filters">
          <select
            aria-label="Presentation type"
            value={kind}
            onChange={(e) => {
              setKind(e.target.value)
              setCursor(-1)
            }}
          >
            <option value="">All presentations</option>
            {Object.entries(kinds).map(([k, v]) => (
              <option key={k} value={k}>
                {v}
              </option>
            ))}
          </select>
          <span>{results.length} titles</span>
        </div>
        {resume && (
          <button className="resume" onClick={() => open(resume)}>
            <Undo2 />
            Return to {resume.title}
          </button>
        )}
        <Results {...{ list, results, cursor, choose }} selected={group(deck)} groups={library.groups} />
      </aside>
      <main>
        <header>
          <button className="mobile" aria-label="Open library" onClick={find}>
            <LibraryBig />
          </button>
          <div className="identity">
            <h1 title={deck.title}>{deck.title}</h1>
            {versions.length > 1 ? (
              <select
                aria-label="Version"
                value={deck.id}
                onChange={(e) => open(versions.find((v) => v.id === e.target.value)!)}
              >
                {versions.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.source} · {v.slides.length} slides
                  </option>
                ))}
              </select>
            ) : (
              <small>{deck.source}</small>
            )}
          </div>
          <button
            className="help"
            title="Keyboard shortcuts (?)"
            aria-label="Keyboard shortcuts"
            onClick={() => help.current?.showModal()}
          >
            <Keyboard />
          </button>
          <label className="theme">
            <Palette />
            <select
              aria-label="Theme"
              value={theme}
              onChange={(e) => {
                setTheme(e.target.value)
                setFollowing(false)
                e.target.blur()
              }}
            >
              {['Dawn', 'Paper', 'Ink', 'Classic', 'Contrast'].map((t) => (
                <option key={t} value={t.toLowerCase()}>
                  {t}
                </option>
              ))}
            </select>
          </label>
          <a href="/display" target="_blank" rel="noreferrer">
            <MonitorUp />
            Open display
          </a>
        </header>
        {(warning || sendingError || !online) && (
          <div role="alert">
            {!online
              ? 'Disconnected. The display holds its last slide.'
              : sendingError
                ? 'Could not send slide. Try again.'
                : warning}
          </div>
        )}
        <div className="work">
          <section>
            <div className="bar">
              <strong>{active ? 'Live' : 'Preview'}</strong>
              <span>{page.hidden ? 'Hidden' : page.sectionName || page.section || page.use}</span>
            </div>
            <div className="stage">
              <Screen deck={deck} page={page} theme={theme} />
            </div>
            <div className="controls">
              <button aria-label="Previous slide" disabled={!prev} onClick={() => move(prev)}>
                <ChevronLeft />
              </button>
              <span>
                {number(page)} / {deck.slides.length}
              </span>
              <button aria-label="Next slide" disabled={!next} onClick={() => move(next)}>
                <ChevronRight />
              </button>
              <button
                className="primary"
                disabled={!online || page.hidden || !!active}
                onClick={() => publish(page)}
              >
                <Play />
                {active ? 'On screen' : 'Go live'}
                <kbd>F</kbd>
              </button>
            </div>
            {(page.needsReview || !!page.media?.length) && (
              <div role="alert">
                {page.needsReview ? 'Check slide fit. ' : ''}
                {page.media?.length ? 'Original media omitted.' : ''}
              </div>
            )}
          </section>
          <article>
            <div className="bar">
              <strong>
                <i className={frame ? 'lit' : ''} />
                Audience
              </strong>
              <span>{displays} connected</span>
            </div>
            {frame ? (
              <Screen deck={frame} {...frame} />
            ) : (
              <div className="blank">
                <Monitor />
                Black screen
              </div>
            )}
            {frame && (
              <div className="caption">
                {frame.title} · {number(frame.page)}
              </div>
            )}
            <button className="blackout" disabled={!online || !frame} onClick={() => publish()}>
              <Moon />
              Black screen<kbd>B</kbd>
            </button>
            <h2>Up next</h2>
            {next ? (
              <button className="upnext" onClick={() => move(next)}>
                <span>{next.sectionName || 'Slide ' + number(next)}</span>
                <span className="excerpt">
                  {next.boxes.flat().join(' ') || next.heading || 'Blank slide'}
                </span>
              </button>
            ) : (
              <small>End of presentation</small>
            )}
            {page.notes && (
              <>
                <h2>Presenter notes</h2>
                <p>{page.notes}</p>
              </>
            )}
          </article>
        </div>
        <footer ref={strip}>
          {pages.map((p, i) => (
            <button key={number(p)} aria-current={i === index} onClick={() => move(p)}>
              <Screen deck={deck} page={p} theme={theme} />
              <span>
                {number(p)} {p.hidden ? 'Hidden' : p.sectionName}
              </span>
            </button>
          ))}
        </footer>
      </main>
      <dialog ref={help}>
        <button aria-label="Close shortcuts" onClick={() => help.current?.close()}>
          <X />
        </button>
        <h2>Keyboard shortcuts</h2>
        <p>
          <kbd>/</kbd> Find a title or lyric
        </p>
        <p>
          <kbd>↑ ↓</kbd> Choose a result <kbd>Enter</kbd> Preview it
        </p>
        <p>
          <kbd>F</kbd> Send preview to audience
        </p>
        <p>
          <kbd>B</kbd> or <kbd>Esc</kbd> on the main screen to go to black
        </p>
        <p>
          <ArrowLeft />
          <ArrowRight /> Change slide · <kbd>Space</kbd> Advance
        </p>
        <p>
          <kbd>Home</kbd> First slide <kbd>End</kbd> Last slide
        </p>
        When live, changing slides updates the audience screen. Opening a deck or changing themes returns
        to preview.
      </dialog>
    </div>
  )
}
