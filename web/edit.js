// Overrides belong to one presenter tab. Never send drafts or notes to the display.
const dialog = document.querySelector('#edit')
const fields = dialog.querySelector('fieldset')
const restore = dialog.querySelector('#restore')
const overrides = new Map()
let decks, current

export function load(data) {
  decks = new Map(JSON.parse(data).map(deck => [deck.id, deck]))
  let dropped = false
  for (const [key, change] of overrides) {
    const slide = decks.get(change.id)?.slides[change.page]
    if (JSON.stringify(slide) !== change.original) {
      overrides.delete(key)
      dropped = true
    } else applyBoxes(slide, change.boxes)
  }
  if (dialog.open) {
    dialog.querySelector('output').textContent = 'Library changed. Copy your draft and reopen this slide.'
    dialog.querySelector('#apply').disabled = restore.disabled = true
  }
  return { data: overrides.size ? JSON.stringify([...decks.values()]) : data, dropped }
}

function applyBoxes(slide, boxes) {
  slide.boxes = boxes
  // An operator can intentionally change only the line breaks.
  for (const cue of Object.values(slide.themes ?? {})) {
    if (cue && typeof cue === 'object') delete cue.lines
  }
}

export function edited(id, page) {
  return overrides.has(id + ':' + page)
}

export function setLiveEdit(live) {
  dialog.querySelector('#apply').textContent = live ? 'Apply live' : 'Apply to preview'
  restore.textContent = live ? 'Restore original live' : 'Restore original'
  dialog.querySelector('p').textContent = live
    ? 'Follow is on. Applying or restoring text updates the audience immediately. The edit lasts until you reload this tab.'
    : 'Changes stay in this tab until reload. Review the preview before going live.'
}

export function quickEdit(id, page, publish) {
  const deck = decks?.get(id)
  const slide = deck?.slides[page]
  if (!slide?.boxes.length || dialog.open) return
  const key = id + ':' + page
  const original = overrides.get(key)?.original ?? JSON.stringify(slide)
  current = { deck, slide, page, key, original, publish }
  dialog.querySelector('h2').textContent = (slide.sectionName || deck.title) + ' · Slide ' + slide.slide
  fields.replaceChildren()
  slide.boxes.forEach((lines, i) => {
    const label = document.createElement('label')
    label.textContent = slide.boxes.length === 1 ? 'Slide text' : 'Text box ' + (i + 1)
    const input = document.createElement('textarea')
    input.value = lines.join('\n')
    input.rows = Math.min(10, Math.max(3, lines.length + 1))
    input.required = true
    input.oninput = () => input.setCustomValidity('')
    label.append(input)
    fields.append(label)
  })
  restore.hidden = !overrides.has(key)
  dialog.querySelector('#apply').disabled = restore.disabled = false
  dialog.querySelector('output').textContent = ''
  dialog.showModal()
  fields.elements[0].focus()
}

dialog.querySelector('form').onsubmit = event => {
  event.preventDefault()
  if (dialog.querySelector('#apply').disabled) return
  const { deck, slide, page, key, original, publish } = current
  const boxes = []
  for (const input of fields.elements) {
    if (!input.value.trim()) {
      input.setCustomValidity('Enter text for this box.')
      input.reportValidity()
      return
    }
    const lines = input.value.split('\n')
    const hasText = line => line.trim()
    boxes.push(lines.slice(lines.findIndex(hasText), lines.findLastIndex(hasText) + 1))
  }
  const source = JSON.parse(original)
  if (JSON.stringify(boxes) === JSON.stringify(source.boxes)) {
    deck.slides[page] = source
    overrides.delete(key)
  } else {
    applyBoxes(slide, boxes)
    overrides.set(key, { id: deck.id, page, original, boxes })
  }
  dialog.close()
  publish(deck)
}
restore.onclick = () => {
  const { deck, original, key, page, publish } = current
  deck.slides[page] = JSON.parse(original)
  overrides.delete(key)
  dialog.close()
  publish(deck)
}
dialog.querySelector('#cancel').onclick = () => dialog.close()
dialog.onclose = () => { current = undefined }

// Rune listens on the window. Keep typing and Escape inside the modal.
for (const name of ['keydown', 'keyup', 'keypress', 'paste', 'copy', 'cut']) {
  dialog.addEventListener(name, event => event.stopPropagation())
}
dialog.addEventListener('keydown', event => {
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter' && !event.isComposing) {
    event.preventDefault()
    if (!event.repeat && !dialog.querySelector('#apply').disabled)
      dialog.querySelector('form').requestSubmit()
  }
})

export function sourceKey(id, page) {
  const deck = decks?.get(id)
  if (!deck?.slides[page]) return null
  return deck.format === 'collection/1' ? id + '/' + deck.slides[page].sectionId : id
}
