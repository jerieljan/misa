# Readability in Misa

## Before Mass

Open a familiar song, select **Aa** beside the theme, and choose a preset. Start with the smallest or most distant screen the congregation needs to read. Check the preview, step through a verse and a refrain, and look at the result from the back pew. If the words look small, raise **Text**. If a page feels crowded, lower the right-hand line count. Click outside the popover or press Escape to close it.

| Preset | Aim for | Line limit | Text | Minimum |
| --- | ---: | ---: | ---: | ---: |
| Small TV | 3 | 4 | 13.5% | 11% |
| Large TV | 4 | 5 | 12.5% | 10% |
| Projector (default) | 4 | 6 | 11.5% | 9% |
| Large venue | 6 | 8 | 9% | 7% |

The percentages refer to slide height. A short line stays at the preferred size. Misa counts visible lyric lines after wrapping. Blank lines, titles and credits use space but do not count toward the limit. Olive, Ember, Vigil and Parol reserve space along one side, so long lines can wrap sooner. Adoration allows wider lines but reserves space above the text. Spring keeps quiet water bands along the bottom edge. Lent centers lyrics in a narrow column. Marian aligns them to the right. Missal starts at the top left inside a double frame. Gaudete has the least vertical space, so expect more page turns. A six-line stanza can become two three-line pages with a four-line limit.

**Scale non-song text** is off by default. Turn it on to apply the same size and line settings to ordinary prayers, readings and announcements. A single text box can then span several parts. In the Custom theme, designed slides keep their original page boundaries and fit the main text inside each region. Banners and footers keep their own sizes. Check warnings for text below the minimum or above the line limit. Switching presets keeps the toggle setting.

On lyric slides, the small song title stays at the bottom even when the number of lines changes. Misa reserves room for it before choosing page turns. Standalone title cards and fixed slides keep their own layouts.

Under **Lines**, the left number guides page balance. The right number sets the maximum for responsive pages. Both accept 1 to 8 lines. Drag the left handle to set **Min** and the right handle to set **Text**. Both range from 5% to 18% in half-point steps. The preview updates as you drag. The controls keep the target and limit in order. Adjust any value to customize the profile. The browser saves it for the current site. Desktop saves it in the user's Misa configuration directory. Rehearsal leaves these preferences alone.

Changing readability returns to the first part of the selected slide. Misa holds the audience page until you select the blue **Freeze** button, except when **Follow** is active. In that case changes go live immediately. All connected displays receive the same part and measured lines. An audience computer cannot independently advance or reflow it.

If Misa cannot meet both limits while keeping a composition intact, it warns the presenter. As a last resort it reduces text below the minimum to avoid losing words. Inspect the original and consider editing the arrangement before using it. Fixed slides retain their authored coordinates even when text exceeds the canvas.

## Check the library

From the project root, run the following after changing content, fonts, themes or layout rules. The first run builds the native release executable.

```sh
bun run certify
```

This rebuilds the Markdown library, measures every song version including hidden slides, and writes a review queue (`dist/READABILITY.md`) and per-page measurements (`dist/readability.json`). These local files describe the last run. Rebuild them before relying on a status. Use `bun run certify --check` to fail on automated problems or expired approvals. Pending reviews and editorial holds alone pass this command.

The audit checks each song slide with all four presets across the 14 standard Rune themes and every compiled library theme. It checks the measured bounds, visible line count, minimum size, empty pages, word order and completeness, inseparable boxes and omitted media. It flags responsive text more than 15% below target for consistency review. It sends each projected part through the same serialization and decoding code used by the browser and compares the resulting lines. It cannot measure viewing distance, room lighting, contrast on a particular panel or the musical timing of a turn. Custom profiles and the legacy React and portable viewers are outside this certification.

A theme set is measured with its song route. The report separately flags library text, accent and refrain colors below 4.5:1 against the base background. These warnings do not expire approvals or fail `--check`. Check glow, artwork and panel contrast in person.

| Status | Meaning |
| --- | --- |
| Needs review | At least one automated check failed. The queue identifies the affected logical slides. |
| Editorial follow-up | The version passed automation. A reviewer flagged a page turn, wording or an arrangement cue. Check the listed slides before approval. |
| Passes automated checks | All measured configurations pass. One or more approvals are pending or expired. |
| Certified | The current version passes, its editorial review is current, and every measured responsive layout has approval. |
| Fixed layout | Every slide is fixed. Bounds still matter, and responsive certification does not apply. |

## Review one version

1. Find the song version ID in the catalog. Compare the source with the intended arrangement. Check repeats, section order, translations, hidden cues and notes. Review each song version independently.
2. Run `bun run certify --inspect sample-at-this-table`, substituting the selected ID. The output groups matching measured layouts on each slide and lists the themes and presets that use them. A slash marks a line break and a double bar marks a page turn. Check each distinct turn against the sung phrases. Inspect cards, visual layouts and flagged pages in Misa.
3. Edit only the affected source. Preserve words, punctuation and mandatory slide breaks. Refer uncertain translations or timing to someone familiar with the arrangement.
4. When both reviews are complete, record who approved them. Replace both placeholders in the command below. Repeat `--approve` for multiple reviewed versions.

```sh
bun run certify --approve SONG-ID --reviewer "Reviewer name"
```

The combined command refuses versions with automated failures and wholly fixed decks. To sign off on the arrangement separately, use `--approve-editorial SONG-ID`. This clears any hold for that version from `library/readability-holds.json`. It also works for wholly fixed decks or versions with open automated issues.

Use `--approve-layout SONG-ID` to approve every responsive layout in a passing version, `--approve-layout SONG-ID:SLIDE` to approve all responsive layouts on one slide, or copy a full `SONG-ID:SLIDE:GEOMETRY` selector from `--inspect` to approve a single measured layout. Supply `--reviewer` with each command. A layout with an automated failure cannot be approved. Layout approval leaves editorial holds open. Keep the hold queue and `library/readability-approvals.json` with the reviewed library.

An editorial approval expires when the compiled deck changes. Layout approvals cover matching measured text, positions, page breaks and typography on the reviewed slide. A color change or a new theme that uses the same measured layout keeps that approval. A newly introduced layout is pending. If a previously reviewed configuration changes to an unapproved layout, the report identifies the affected slide and `--check` fails. Removing a configuration does not require a new review. The Markdown queue shows failures, holds and expiry reasons. Use the JSON audit or `--inspect` to see outstanding review coverage.

For a mixed deck, the report lists fixed slides separately. Review these visually, since the responsive line limit does not apply to them.

## Migrate older approvals

Keep a separate copy of the executable that produced the review before building a new Misa release. Run `bun run certify --data /path/to/library --migrate-approvals --legacy-bin /path/to/old-misa` with that trusted copy. The command runs the historical audit with the original-format themes only. It also checks for approvals recorded before any library themes were added.

An exact match of the historical engine, compiled deck, palette list and audit rows recovers the editorial review. The ledger retains the old fingerprint, reviewer and date. An unmatched approval remains unresolved. If the original executable is unavailable, review the current version explicitly.

Historical measurements omit positions and font identity. Review the current layouts with `--inspect` and record them with `--approve-layout`. You can do this before or after migration. Migration preserves any current layout decisions and never grants new ones. The current audit still measures every theme and preset.
