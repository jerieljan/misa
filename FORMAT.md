# Presentation format v1

See [Project foundations](FOUNDATIONS.md) for the design decisions behind this format. The local browse page and JSON indexes become available after the first [build](README.md).

[Browse editable files](dist/INDEX.md) · [All My Days](presentations/song/all-my-days/all-my-days-pptx-25bfef66.md) · [Community Gathering](presentations/service/mass/index.md) · [Mi Alma Canta](presentations/song/mi-alma-canta/mi-alma-canta-6-pptx-18fd5465.md)

Edit Markdown in `presentations/`. A presentation can use a single file or an ordered collection of section files. Songs, prayers, announcements and whole services follow the same rules. The file's identity comes from its `id`, so moving or renaming it does not break references. Keep the ID when revising a presentation. Give each new variation a new ID.

Run `uv run tools/presentations.py build` after editing (pass `--source <dir>/presentations --out <dir>/dist` for a standalone library). The compiler reads only the Markdown tree. It recreates the [catalog](dist/catalog.json), [search index](dist/search.json), [browse page](dist/INDEX.md) and one JSON file per presentation in `dist/decks/`. Use the catalog as the list of current decks. Old generated files may remain after a rename or deletion. Keep source changes in Markdown.

## Edit a collection

Start with [Community Gathering](presentations/service/mass/index.md) or [Rehearsal Responses](presentations/service/new-roman-missal/index.md). The YAML header in `index.md` defines one library entry. For each section the compiler reads `sections/<id>.md` from the same folder. Use the normal slide syntax in these files without a header or section headings. The order of entries controls playback. Adjacent sections with the same group share a collapsible heading.

```yaml
---
format: collection/1
id: parish-service
title: Parish service
kind: service
defaults:
  design: prayer
  accent: '#8433C9'
sections:
- id: welcome
  title: Welcome
  group: Opening
  design: welcome
---
```

Keep the collection and section IDs stable when renaming or reordering. Change the title or group for display. A section can override the default design and accent. A slide cue can override both again. A black pause uses `{"type":"no-text","design":"black"}` inside a slide cue. Mark each slide of a skipped alternative with `hidden: true`.

For a new Sunday, edit the five files under **Sunday Mass** in the [index](presentations/service/mass/index.md). Update the celebration name on both the celebration and readings slides. Check the setlist and reading references in the notes separately. Change the quoted hex accent in the index for the season.

| Design | Content in order |
| --- | --- |
| welcome, dialogue | Prompt and response in separate boxes |
| celebration, notice, prayer-title, prayer, missal | Main text, with an optional footer for the Missal |
| readings, acclamation | Main text then banner |
| response | Banner then main text |
| products | Title, invitation and purpose |
| poster | One box of fallback text |
| black | No text |

The native and web presenters load available local JPEGs at runtime from `<data>/artwork/` (or `<data>/themes/service/`). The files are `church.jpg`, `chapel.jpg`, `products.jpg` and `poster.jpg`. Missing files use text and solid backgrounds. Compiled binaries never embed local artwork.

## Write a presentation

Only the four header fields shown below are required. A blank line separates paragraphs on the same slide. The line with three dashes after the header starts a new slide.

```markdown
---
format: presentation/1
id: parish-welcome
title: Parish welcome
kind: announcement
---

Welcome to our parish.

Please silence your phone.

---

The collection for the food pantry
will take place after Mass.
```

The body uses a small Markdown dialect. A normal newline is an intentional line break. Leading and trailing blank lines around a box are ignored. The player should display body text literally, without interpreting it as HTML. Prefix a reserved line or a leading backslash with a backslash to display it literally.

## Name and repeat sections

Add a level-two heading such as `## Welcome` above the first slide of each section. The heading itself starts a slide. Omit the three-dash separator immediately before a heading. A section may span many slides. Use unique names with any wording. Names are navigation cues, displayed only if the theme or presenter chooses to show them.

By default, sections play once in file order. Optional YAML such as `order: [Welcome, Response, Reading, Response]` can repeat whole sections locally. Match names exactly and include every section. A setup with no headings needs no order. [All My Days](presentations/song/all-my-days/all-my-days-pptx-25bfef66.md) shows how one refrain can appear three times while each verse spans two slides.

## Group variations

Within a `kind`, set the same optional `group` value on related files. Each has its own words, ID, title, cues, metadata and order. A group only affects browsing. Each arrangement stands on its own. Keep versions with different verses, translations or performance order. For a styling change, edit the theme or existing file.

[Preferred songs](presentations/song/preferred.json) maps a song group to the ID that should appear first when browsing or when search results tie. Update or remove that entry before retiring a preferred song. The build checks that the ID belongs to the group. Search can still select another arrangement if it matches more closely.

For example, [the Keynote version](presentations/song/tanging-yaman/tanging-yaman-key-3adf690f.md) and [a PowerPoint version](presentations/song/tanging-yaman/tanging-yaman-3-pptx-4524772b.md) of Tanging Yaman both specify `group: tangingyaman`. Initial groups come from normalized titles and need human review. Assign a different group if two unrelated compositions share a title. Keep the same group across folders when useful.

Use `aliases` and `tags` as lists of strings, and `language`, `use` and `theme` as optional text. Quote YAML strings that resemble dates, numbers or booleans. IDs use lowercase ASCII letters, digits, hyphens and underscores, starting with a letter or digit.

## Add cues only when needed

The header can supply common slide settings within this file.

```yaml
defaults:
  heading: Parish announcements
  transition: {effect: fade, durationMs: 350}
```

At the beginning of a slide, use one optional single-line comment. Its mapping replaces individual default fields. A null value clears a field. Keep presenter notes private during projection.

```markdown
<!-- slide {"notes": "Wait for the reader.", "heading": null} -->
First text box
<!-- box -->
Second text box
```

Use `hidden: true` to skip a step in normal playback. Use a cue such as `<!-- slide {"type": "no-text"} -->` for an intentional blank. Other imported types include `card` and `visual`. The optional `section` cue retains an original visible label independently of the navigation name. Existing `customShows` refer to one-based slide positions after order expansion and before pagination. Check them when reordering slides.

Media paths still point into the original archive identified by the [import catalog](library/catalog.json). Retain original decks for these assets. The [import guide](IMPORT.md) describes transition options, limitations and provenance.

## Choose a layout

Rune treats ordinary song lyrics as responsive. For other slides, presenters can enable **Aa → Scale non-song text** to make ordinary body text responsive. The **Service** theme fits this text inside the design’s original regions and keeps the slide together. Explicit layout modes take priority over the toggle and custom text designs. Set `defaults.layout` in the header or use a slide cue to override it.

| Layout | Use |
| --- | --- |
| `responsive` | Allow page turns inside a single text box. Separate sung phrases with newlines. Leave a blank line between stanzas. Misa may wrap a phrase and prefers page turns between phrases. |
| `keep-together` | Keep the entire slide on screen. Misa can shrink text and warns when a limit cannot be met. Multiple boxes and media already stay together. |
| `fixed` | Keep authored sizes, positions and line breaks. Only the finished canvas scales to the screen. |

For example, place two independent text boxes on a fixed slide.

```markdown
<!-- slide {"layout":"fixed","placements":[{"x":100,"y":180,"size":88},{"x":100,"y":520,"size":56}]} -->
Parish assembly
<!-- box -->
Please gather in the hall.
```

Coordinates start at the top left of a 1600 × 900 canvas. Each placement gives the left edge, top and type size in whole canvas units. Supply one per box, in order, or omit the list to stack 72-unit text from the top margin. An explicit heading and footer use their own positions. Check for overlaps and clipping. The theme still supplies the background and colors. Original PowerPoint artwork and animations are outside this format.

The three-dash separator always requires a page turn. A named section starts a new slide. Neither can be removed by increasing the line limit. See [the review workflow](READABILITY.md) before approving changes to a song.

## Apply a theme and fit the screen

The viewer applies the selected theme across the library. The compiler retains an optional `theme` suggestion for other clients. The current viewer uses the toolbar selection. The [example CSS](themes/classic.css) targets a sized `.screen` containing a `.slide` with optional `.heading`, `.section` and one `.box` per text box. Set the box text with its lines joined by newlines.

The current presenter uses the [Rune layout engine](native/src/layout.rs). The legacy React and portable viewers use their own theme measurements. They honor fixed and keep-together cues but do not have Rune’s readability presets. [The pagination helper](tools/paginate.mjs) takes one compiled slide and a synchronous `fits(candidate)` function supplied by the player. It keeps a fitting slide together. For overflow it prefers a stanza break, then a line break. It preserves the logical slide number across parts. If a line cannot fit, or a complex layout would need splitting, it returns `needsReview` so the presenter can adjust the layout before projection. It never rewrites the source. The current viewer advances manually. If a future player supports automatic advance, apply it only after the final part.

## Search and rebuild

Search source with `rg -i 'tanging yaman' presentations/`. The generated index maps normalized words to IDs. Intersect the results for multiple words and use the catalog to find each file. The index covers titles, aliases, tags, headings, uses, section names and body text, including hidden slides. It excludes presenter notes. The compiled decks still contain notes, so keep them on the presenter side.

The original [import](IMPORT.md) is the migration record. To repeat the conversion in a separate empty directory, run `uv run tools/presentations.py seed --source presentations-next`. Seeding compares the expanded text boxes and slide cues with the imported JSON before writing. It does not check visual appearance. It refuses to overwrite a populated source tree. Routine edits require only the build command.
