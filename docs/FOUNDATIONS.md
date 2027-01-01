# Project foundations

The goal is to keep parish presentations readable, searchable and editable even if the software used to project them changes. A presenter should be able to find a song by a few words, choose the right version and return to the same point in Mass.

**Edit [presentations/](../examples/sample-library/presentations/) for content.** See the [format guide](FORMAT.md) for syntax and the [README](../README.md) for playback.

## Decisions behind the format

| Decision | Reason and consequence |
| --- | --- |
| Use one general-purpose format | A prayer, hymn, announcement and full service can all use named sections, text boxes and slide cues. A simple presentation needs no musical vocabulary. |
| Store Markdown with a YAML header | People and agents can read the words, search files and review changes in Git without running the viewer. The compiler turns this limited dialect into JSON for software. |
| Give each presentation a stable ID | Keep the ID when fixing text, changing the title or moving a file. A new variation gets its own ID. Imported IDs reflect old filenames for traceability. New IDs can be short and descriptive. |
| Keep variations independent | Keep different arrangements self-contained. Retire copies that only change styling or minor wording so each arrangement needs one editorial review. |
| Use named sections for local repetition | A section can span several slides and appear more than once in the same file. Names are free text. The player never has to guess where a chorus belongs. |
| Preserve authored breaks and allow extra pages | The author controls timing. The player can split an oversized slide to fit the screen. A theme change should never rewrite the source. |
| Keep appearance in shared themes | A single style change can affect hundreds of presentations. Preserve meaningful text breaks and labels in the content. Keep fonts, colors and backgrounds in the viewer. |
| Support offline use | The build produces one HTML file that runs locally. Opening it during a service requires no server, account or network connection. |

### Collections and future setlists

A collection owns its section files and compiles into one presentation. Use the collection ID and a local section ID to refer to a specific part. Titles, group labels and slide numbers can change. The browser uses the section ID and the slide offset within it to restore a position after a library edit.

A future On Deck setlist can store an ordered list of presentation IDs with optional section IDs. This keeps song versions explicit, allows repeated entries and lets search work independently of the running order. Saving and loading setlists across restarts remains future work.

### Decide whether to edit, repeat or create a variation

- **Correcting a typo in the same arrangement** — Edit the existing file. Git keeps the earlier wording.
- **Repeating a refrain within a song** — Reference its name again in the file's `order`. [Set Out Another Chair](../examples/sample-library/presentations/song/at-this-table/at-this-table.md) uses one refrain three times.
- **Keeping a shorter version alongside the full one** — Give it a separate file and ID, including its own text and order. Set the same `kind` and `group` on both. The viewer offers a version selector. Neither file inherits anything from the other.
- **Using one song at different points in Mass** — Open the same deck when needed. A different use alone does not require another copy. A reusable service plan with song assignments remains a future option.
- **Showing a translation alongside the original** — Keep the two boxes on the same slide, as in [the two-box greeting example](../examples/sample-library/presentations/service/new-roman-missal/sections/greeting.md). A translation performed separately can have its own deck.

A group is a browsing aid. Similar titles, similar words and a shared liturgical purpose are clues for review. None establishes that two files are interchangeable. For equivalent songs prefer the Keynote original, then the highest numbered copy, then the most recently modified source. Check the visible sequence and the hidden lyrics before deciding. See the replacement register (`library/SONG-CLEANUP.md`) and [preferred arrangements](../examples/sample-library/presentations/song/preferred.json). This cleanup applies only to songs.

## How the files fit together

Library paths below are relative to the selected library. The import records and original decks apply only to migrated libraries. The app source lives in the Misa repository.

| Location | Role | Git |
| --- | --- | --- |
| `originals/` | Local PowerPoint and Keynote files for checking text, artwork, builds and slide order | Ignored |
| `library/` | First import, source snapshots, comparison groups and review reports | Tracked |
| [presentations/](../examples/sample-library/presentations/) | Authoritative, independently editable Markdown files | Tracked |
| [tools/](../tools/), [themes/](../themes/), [viewer/](../viewer/) and [live/](../live/) | Importers, compiler, pagination, styles and browser interface | Tracked |
| `dist/` | Current catalog, compiled decks, word index and browse page | Ignored |
| `Viewer.html` | Portable copy of the viewer and all compiled presentations | Ignored |

The initial migration went from original decks through `library/` to Markdown. Routine builds start at Markdown. Running the original import or seeding again is unnecessary for normal edits.

1. [The compiler](../tools/presentations.py) reads every Markdown file under `presentations/`, validates IDs and section order, applies local defaults and expands repeats. It writes one JSON file per deck. Use `dist/catalog.json` to identify current decks because old output files can remain on disk.
2. [The bundler](../tools/build-viewer.mjs) reads that catalog and the compiled decks. It also reads `library/catalog.json` for original filename labels. New decks fall back to their Markdown paths. The public sample works without an import catalog.
3. [The viewer](../viewer/app.js) searches its embedded data, including source labels and words on hidden slides. It builds its own search terms in memory. The separate `dist/search.json` word index is available for other clients.

The HTML file contains every deck, including hidden slides and presenter notes. Full-screen playback hides the controls and notes from the audience. Anyone with the file can still read its contents. Treat it as a presenter copy.

## Playback and layout

The most recently opened `service` is the return destination. For example, open [Rehearsal Responses](../examples/sample-library/presentations/service/new-roman-missal/index.md), advance to **Check-in** and open a song. Choose **Return to service** in the library to resume. Opening another service changes the destination. Reloading clears saved positions.

Three numbers can describe different things during migration.

- **Original slide** identifies a position in the imported snapshot. Use this when comparing with PowerPoint or Keynote.
- **Logical slide** identifies a position after the compiler expands the authored order. Editing or rearranging sections can change this number.
- **Displayed page** identifies the portion that fits on screen. For example, 7.1 and 7.2 both belong to logical slide 7. These parts depend on the theme and readability settings.

The [Rune layout engine](../native/src/layout.rs) measures a 1600 × 900 canvas. A theme supplies typography, colors and usable space. A [readability profile](READABILITY.md) supplies the preferred and maximum number of lyric lines and the preferred and minimum text sizes. The author supplies phrase, stanza and mandatory slide breaks. Misa measures the wrapped lines and chooses page turns across the whole logical slide. It keeps translations together and warns when the composition cannot meet a limit.

The presenter and audience share a page sequence. The browser presenter sends the selected part with its measured lines and positions through the [server](../server.ts). Audience clients receive only public slide data. A preview change can leave a different profile live on screen. Desktop uses the same layout engine with a separate local session. Both skip hidden slides during normal navigation.

The original React presenter and portable viewer share [browser layout code](../viewer/render.mjs). Their theme choices and pagination can differ. The compiler preserves some transition and custom show data. Original builds, embedded media, automatic timing and alternate show playback remain outside the current players.

Run `bun run certify` after changing the library or rendering rules. The report distinguishes automated fit from recorded editorial approval. See the [review guide](READABILITY.md). Check the actual venue separately.

## Retiring the original decks

The first import covered **603 files and 6,334 slides**. These are historical counts. The active library can shrink as duplicates and one-offs are retired. A successful build confirms the files can be read. It cannot establish that a slide with missing artwork or a different verse order is ready to replace its original.

Use the review queue (`library/REVIEW.md`) and version comparisons (`library/VARIANTS.md`) when deciding what to keep.

1. Match the original filename to its ID in the import catalog (`library/catalog.json`). Compare the corresponding Markdown, snapshot and original deck where available.
2. Check wording, section order, repeats, translations, skipped slides, cues, credits and notes. Inspect image-only slides and references to media inside the original archive.
3. Record whether the original has a verified replacement, duplicates a retained version, is an unwanted one-off or still needs work. For a retained replacement, include its ID in the cleanup record or commit message.
4. Rebuild and inspect the affected presentation in the viewer. Preserve any still-needed assets separately before removing the source archive.

Original presentations are outside Git. Deleting one cannot be undone with Git. Keep a separate backup during migration. A Markdown file can be complete for text playback while its original is still the only copy of a needed image.

## Evolving the project

Keep the reasoning for durable decisions here, exact syntax in [FORMAT.md](FORMAT.md) and extraction details in the source library’s import records. For an incompatible change to `presentation/1`, define a new format version and a migration path. Check the result against a plain deck, a repeated section, a bilingual slide, two independent variations and a service with hidden slides and presenter notes.

## Theme design

Communities own their words, artwork and visual choices. The same collection can serve multiple seasons. A slide design describes its purpose and box order. A library theme assigns those boxes to measured regions and chooses type and paint. Event-specific cues stay with the slide. Keep Paper and Ink available even when the library has no working themes.

Prefer adding reusable capabilities to the public [theme format](FORMAT.md#compose-a-theme-or-set) when building a new preset. Keep theme files declarative and resolve inheritance during compilation. A set belongs to the operator. Resolve it once for the selected deck kind and send the resulting theme and measured page to the audience. Never transmit private notes, source paths or the rest of the deck.

Review the text and each distinct measured layout separately. A seasonal palette should trigger a contrast check without invalidating an unchanged page turn. Rehearse service layouts in the venue because the automated audit covers songs.

The current renderer caches still backgrounds and can sleep between changes. Future motion support should preserve manual timing, provide an operator-controlled static fallback, keep text legible throughout and stop on blackout. Measure idle and transition costs on CPU and GPU before enabling continuous animation. Moving backgrounds and a visual editor remain future work.
