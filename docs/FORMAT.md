# Presentation format v1

See [Project foundations](FOUNDATIONS.md) for the design decisions behind this format. The local browse page and JSON indexes become available after the first [build](../README.md).

[Sample library](../examples/sample-library/README.md) · [Set Out Another Chair](../examples/sample-library/presentations/song/at-this-table/at-this-table.md) · [Community Gathering](../examples/sample-library/presentations/service/mass/index.md) · [Greeting with two text boxes](../examples/sample-library/presentations/service/new-roman-missal/sections/greeting.md)

Edit Markdown in `presentations/`. A presentation can use a single file or an ordered collection of section files. Songs, prayers, announcements and whole services follow the same rules. The file's identity comes from its `id`, so moving or renaming it does not break references. Keep the ID when revising a presentation. Give each new variation a new ID.

From the repository root, run `uv run tools/presentations.py build --source examples/sample-library/presentations --out examples/sample-library/dist` after editing the examples. For another library, replace both occurrences of `examples/sample-library` with its path. The compiler reads only the Markdown tree. It recreates the catalog (`dist/catalog.json`), search index (`dist/search.json`), browse page (`dist/INDEX.md`) and one JSON file per presentation in `dist/decks/`. Use the catalog as the list of current decks. Old generated files may remain after a rename or deletion. Keep source changes in Markdown.

## Edit a collection

Start with [Community Gathering](../examples/sample-library/presentations/service/mass/index.md) or [Rehearsal Responses](../examples/sample-library/presentations/service/new-roman-missal/index.md). The YAML header in `index.md` defines one library entry. For each section the compiler reads `sections/<id>.md` from the same folder. Use the normal slide syntax in these files without a header or section headings. The order of entries controls playback. Adjacent sections with the same group share a collapsible heading.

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

To practice updating a program, edit the celebration, readings, response and intentions under **Gathering Program** in the [Community Gathering collection](../examples/sample-library/presentations/service/mass/index.md). Review the presenter notes. Change the quoted hex accent in the index to try a different color.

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

By default, sections play once in file order. Optional YAML such as `order: [Welcome, Response, Reading, Response]` can repeat whole sections locally. Match names exactly and include every section. A setup with no headings needs no order. [Set Out Another Chair](../examples/sample-library/presentations/song/at-this-table/at-this-table.md) shows how one refrain can appear three times while the first verse spans two slides.

## Group variations

Within a `kind`, set the same optional `group` value on related files. Each has its own words, ID, title, cues, metadata and order. A group only affects browsing. Each arrangement stands on its own. Keep versions with different verses, translations or performance order. For a styling change, edit the theme or existing file.

[Preferred songs](../examples/sample-library/presentations/song/preferred.json) maps a song group to the ID that should appear first when browsing or when search results tie. Update or remove that entry before retiring a preferred song. The build checks that the ID belongs to the group. Search can still select another arrangement if it matches more closely.

The [classic](../examples/sample-library/presentations/song/amazing-grace/amazing-grace-classic.md) and [short](../examples/sample-library/presentations/song/amazing-grace/amazing-grace-short.md) arrangements of Amazing Grace share `group: amazinggrace`. Initial groups come from normalized titles and need human review. Assign a different group if two unrelated compositions share a title. Keep the same group across folders when useful.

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

Media paths still point into the original archive identified by the import catalog (`library/catalog.json`). Retain original decks for these assets.

## Choose a layout

Rune treats ordinary song lyrics as responsive. For other slides, presenters can enable **Aa → Scale non-song text** to make ordinary body text responsive. The **Custom** theme fits this text inside the design’s original regions and keeps the slide together. Explicit layout modes take priority over the toggle and custom text designs. Set `defaults.layout` in the header or use a slide cue to override it.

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

The viewer applies the selected theme across the library. The compiler retains an optional `theme` suggestion for other clients. The current viewer uses the toolbar selection. The [example CSS](../themes/classic.css) targets a sized `.screen` containing a `.slide` with optional `.heading`, `.section` and one `.box` per text box. Set the box text with its lines joined by newlines.

The current presenter uses the [Rune layout engine](../native/src/layout.rs). The legacy React and portable viewers use their own theme measurements. They honor fixed and keep-together cues but do not have Rune’s readability presets. [The pagination helper](../tools/paginate.mjs) takes one compiled slide and a synchronous `fits(candidate)` function supplied by the player. It keeps a fitting slide together. For overflow it prefers a stanza break, then a line break. It preserves the logical slide number across parts. If a line cannot fit, or a complex layout would need splitting, it returns `needsReview` so the presenter can adjust the layout before projection. It never rewrites the source. The current viewer advances manually. If a future player supports automatic advance, apply it only after the final part.

## Search and rebuild

Search source with `rg -i 'tanging yaman' presentations/`. The generated index maps normalized words to IDs. Intersect the results for multiple words and use the catalog to find each file. The index covers titles, aliases, tags, headings, uses, section names and body text, including hidden slides. It excludes presenter notes. The compiled decks still contain notes, so keep them on the presenter side.

For migrated libraries, keep the original import records with the library. To repeat the conversion in a separate empty directory, run `uv run tools/presentations.py seed --source presentations-next`. Seeding compares the expanded text boxes and slide cues with the imported JSON before writing. It does not check visual appearance. It refuses to overwrite a populated source tree. Routine edits require only the build command.

## Library themes

Create one folder per theme beside the library’s `presentations/` folder, for example `themes/evening/theme.json`. The folder name gives the stable ID `library:evening`. Use up to 64 lowercase ASCII letters, digits, underscores or hyphens, starting with a letter or digit. Leave `themes/service/` for Custom artwork. Give each theme a distinct display name of up to 32 characters.

```json
{
  "name": "Evening",
  "background": "#102622",
  "text": "#fffaf0",
  "accent": "#f6cd83",
  "refrain": "#ffebbd",
  "layouts": {
    "celebration": "title",
    "readings": "list",
    "response": "response",
    "acclamation": "verse"
  }
}
```

The name and first three colors are required. Use six-digit hex colors. The refrain defaults to the text color. Omit `layouts` for a text-only theme. Songs and unmapped slides use centered Source Serif 4 on a softly shaded background. Rehearse long songs at the intended readability preset.

The optional map pairs existing slide designs with one of four templates. Templates apply only to automatic non-song slides with the expected number of boxes. Explicit layouts, posters and black pauses keep their normal behavior.

| Template | Source boxes in order | Appearance |
| --- | --- | --- |
| `title` | One title | Large text on the left, portrait on the right |
| `list` | List, caption | Left column with an optional heading and a portrait |
| `response` | Heading, response | Accent heading above large centered words |
| `verse` | Verse, heading | Accent heading above a longer passage |

For the first two templates, put a 16:9 `portrait.jpg` beside `theme.json`. Keep the left half dark enough for text. The compiler accepts JPEGs up to 8 MiB and 16 megapixels, with 16 MiB of packaged portraits per library. Missing or invalid images leave the shaded background. The compiler skips invalid manifests and symbolic links. Treat every theme name, design and portrait as public. The display receives the compiled styles and artwork, while notes stay in the presenter.

### Optional slide cues

Key each cue by the full theme ID inside the existing slide comment. For a title, `prefix` and `focus` must match the opening words in order. The remaining words stay below them. A `caption` can show a date. On a list, `prefix` supplies the heading.

```markdown
<!-- slide {"themes":{"library:evening":{"prefix":"Our","focus":"Community","caption":"Friday"}}} -->
Our Community Gathering
```

For a response or verse, set `lines` to an array of strings for alternate body breaks. Misa checks every word and punctuation mark against the source. A quick edit takes priority over the alternate breaks. Other themes use the original boxes.

Restart the server and reload both tabs after changing themes. For desktop, compile the library again and restart Misa. Choose **Evening** under **Library** (**Library · Evening** on compact screens). The [launch guide](../README.md#themes) covers switching and projection. No player rebuild is needed. The legacy React presenter and portable viewer use their own themes.

### Compose a theme or set

See [Choosing and building themes](THEMES.md) for a service and song walkthrough and a summary of supported features. Keep an existing four-template manifest as it is. Use `"format": "theme/2"` for new compositions, type choices and sets. Start by copying [Dusk](../examples/sample-library/themes/dusk/theme.json) into your library. The following example uses Ink's typography and places two speakers side by side.

```json
{
  "format": "theme/2",
  "name": "Violet",
  "extends": "ink",
  "background": "#281C34",
  "accent": "#F4C8FF",
  "layouts": {
    "dialogue": [
      { "rect": [80, 96, 636, 640], "size": 76, "align": "left", "label": true },
      { "rect": [800, 96, 720, 640], "size": 92, "weight": 620, "align": "left" }
    ]
  },
  "set": { "song": "paper", "announcement": "ink" }
}
```

Choose **Violet** under **Theme sets** (**Set · Violet** on compact screens) to use Violet on services, Paper on songs and Ink on announcements. A sung response inside a service stays in the service theme. Each key matches a deck's `kind`. Values are standard IDs such as `paper`, `ink`, `service` for Custom, or full library IDs such as `library:dusk`. A route uses only the target's appearance. Missing targets produce a build warning and use the set's appearance. Choosing another theme replaces the set. The operator's selection controls playback.

#### Create variations

- Omit `extends` and supply the same colors as the original format, or extend `paper` or `ink` for their Inter layout, solid base color and bold refrains. The built-in themes retain their gradients.
- To reuse a local theme, set `extends` to its full library ID. That parent may itself use Paper or Ink. A second library parent, a cycle or a missing base makes the variant invalid. The compiler resolves styles before playback. The child needs its own name. Routes and slide cues belong to the individual theme.
- Colors override one field at a time. Set `refrain` explicitly if it should change with `text`. Layouts merge by design. Use `null` to remove an inherited mapping. A child can supply its own `portrait.jpg` or reuse the parent's packaged image.
- Choose `solid` or `glow` for `surface`. The `font` choices are `inter`, `serif` (Source Serif 4), `bitter` and `lexend` (Lexend Deca). Fixed placements retain Inter. An optional `area` rectangle replaces the ordinary text area, including lyrics and cards. Allow at least 480 × 270 units. Check long lines and title placement on each preset.

#### Place text regions

Each entry in a design's array takes one source box in order. Set `rect` to four whole numbers giving left, top, width and height on the 1600 × 900 canvas. Regions must be at least 32 units on each side, must not overlap and must end by y = 840. The bottom strip holds the footer. Use 1–8 regions. Misa falls back to ordinary text if the box count differs or the slide has a separate heading. The same restrictions on slide types and explicit layouts apply as for the four templates above.

Set `size` to 24–220 units. Misa shrinks text to fit the region. Optional `weight` ranges from 200 to 900 and defaults to 480. Use `left`, `center` (default) or `right` for `align`. A short heading or speaker cue can use `label: true` to take the accent color and stay outside body scaling and line counts. Keep at least one body region. Rehearse labels and body text from the back of the room.

The compiler skips invalid manifests and reports the path. Unknown fields in version 2 are errors. Check the compiled `themes.json` for the expected IDs. Run the [song audit](READABILITY.md) and rehearse service slides separately. Check every language, the longest response, missing artwork, black pauses, a song and the return to the service.
