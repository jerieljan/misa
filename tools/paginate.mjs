/**
 * Split one authored slide at a time. fits(slide) measures the complete
 * candidate with the active theme, fonts and viewport, including its heading.
 * A presenter must handle needsReview before projecting an oversized page.
 */
export function paginate(slide, fits) {
  if (fits(slide)) return [slide]
  // Parallel boxes and visual compositions need their alignment preserved.
  if (slide.layout === 'keep-together' || slide.layout === 'fixed' || slide.boxes.length !== 1 || slide.media?.length) {
    return [{ ...slide, needsReview: true }]
  }
  const lines = slide.boxes[0]
  const pages = []
  const candidate = (start, end) => ({ ...slide, boxes: [lines.slice(start, end)] })
  let start = 0
  while (start < lines.length) {
    let end = start
    let stanza = start
    while (end < lines.length && fits(candidate(start, end + 1))) {
      if (!lines[end].trim() && end > start) stanza = end + 1
      end++
    }
    if (end === start) {
      // Do not silently drop a long line or split it in the middle of a word.
      return [{ ...slide, needsReview: true }]
    }
    if (end < lines.length && stanza > start) end = stanza
    const page = candidate(start, end)
    if (!page.boxes[0].some(line => line.trim())) {
      return [{ ...slide, needsReview: true }]
    }
    pages.push({ ...page, part: pages.length + 1 })
    start = end
  }
  return pages
}
