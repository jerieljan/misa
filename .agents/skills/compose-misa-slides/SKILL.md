---
name: compose-misa-slides
description: Start, edit, or review a Misa Markdown slide library. Use for turning a community’s texts and running order into slides, arranging songs, organizing service collections, and checking format and playback.
---

# Compose Misa slides

## Identify the library and source material

Read [community conventions](references/community.md) and the target library’s instructions. Follow the community’s wording, languages, order and names for participants. Preserve text and cues outside the requested changes. Flag missing passages, conflicting versions and uncertain references for the reviewer. Keep unresolved questions out of projected text.

Identify two paths from the task or project configuration. `LIBRARY` is the chosen directory containing `presentations/` or the destination for a new library. `MISA` is the engine checkout containing `tools/presentations.py`. Resolve any recorded paths to absolute paths for the shell variables below. In the Misa repository, use `examples/sample-library` for practice. Keep community content in its own library.

Read `docs/FORMAT.md` in the engine checkout for the current syntax, supported designs and box order. Check `tools/presentations.py` for compiler behavior. If the engine is unavailable, use the v1 patterns below for a draft and identify which checks remain. Ask for the checkout path if needed to complete validation.

## Choose the smallest useful structure

For a new library, create `presentations/` and add the first requested deck. Keep guides and source notes outside that tree. The compiler treats Markdown there as slide content. Use `examples/sample-library/presentations/` in Misa for working examples.

- **One sequence** — Use a single `presentation/1` file for a song, reading, prayer or notice. A linear sequence needs no `order`. For repeats, give each section a unique `## Name` and list every name in `order`, repeating names where needed. Once using headings, name the first section too.
- **Song versions** — Match text, language and sequence before editing. Keep the ID for a revision. Give distinct arrangements independent files and IDs, sharing a `group` for browsing. Check `presentations/song/preferred.json` if a preferred version changes.
- **Grouped navigation** — Use `collection/1` when the operator needs an outline. Each entry owns one file; delete `sections/<id>.md` when removing a section so the compiler does not read it as a standalone deck. Adjacent sections with the same `group` share a heading. Preserve section IDs when renaming or reordering. Only `design` and `accent` can override slide defaults at section level.
- **Reusable material** — Keep independently selectable songs or recurring collections separate. Switch between them in the presenter. A collection cannot include another deck by ID.

Use stable, library-wide deck IDs and unique IDs within each collection. Start IDs with a lowercase ASCII letter or digit. Use those characters, hyphens and underscores throughout. Keep community-facing titles in the original language.

## Write the slides

A minimal standalone file at `presentations/announcement/welcome.md` could read as follows.

```markdown
---
format: presentation/1
id: welcome
title: Welcome
kind: announcement
---

Welcome, everyone.
```

For a collection, put only the YAML header in `presentations/service/gathering/index.md`.

```yaml
---
format: collection/1
id: gathering
title: Gathering
kind: service
sections:
  - id: greeting
    title: Greeting
    group: Opening
    design: dialogue
---
```

Write `sections/greeting.md` beside that index without a header or section headings. The `dialogue` design takes two boxes in speaking order.

```markdown
<!-- slide {"notes":"Wait for the group to settle."} -->
Welcome, friends.
<!-- box -->
Thank you for welcoming us.
```

Use these words only as examples. Keep phrases on separate lines and leave a blank line between stanzas. A body line containing only `---` forces a slide turn. A section heading also starts a slide, so omit the separator before it.

Put one optional `<!-- slide {...} -->` cue at the start of a slide. Use `notes` for the operator, `hidden: true` for each skipped alternative and `{"type":"no-text","design":"black"}` for a black pause. Preserve intentional breaks. Ordinary lyrics are responsive. Check fixed layouts and multiple boxes for clipping.

## Choose and rehearse a theme

Read the library's `themes/*/theme.json` manifests and `docs/FORMAT.md` under `MISA`. Keep event wording and dates with the slide. Use a slide's `themes` map keyed by the full ID, for example `library:evening`. Check title prefixes and focus words against the opening text. Alternate response or verse lines must preserve every word and punctuation mark. Keep instructions in private notes. Check the result with Paper and Ink as well as the intended theme.

For a new visual variation, consider a version 2 theme that extends an existing design. Match text regions to source boxes in order. Keep artwork approved for public projection. The title and list templates use a local 16:9 `portrait.jpg` beside the manifest. Check the fallback without the image and verify contrast over the actual artwork. Keep private originals out of the package.

The operator chooses a theme or set in the presenter. A deck's theme suggestion does not activate it. Check the set's routing by deck kind, including the return from a song. After a manifest change, restart the server and reload both tabs or rebuild the library and restart the desktop app.

## Check the result

With `MISA` and `LIBRARY` set to the confirmed paths, build the selected library. For a read-only review, replace `"$LIBRARY/dist"` in both commands with the same temporary output directory.

```sh
: "${MISA:?Set the Misa checkout path}" "${LIBRARY:?Set the target library path}"
uv run "$MISA/tools/presentations.py" build --source "$LIBRARY/presentations" --out "$LIBRARY/dist"
```

Use the output’s `catalog.json` to locate the current compiled decks. Old files can remain after a rename. Compare the expanded sequence, repeats, box order and hidden alternatives with the supplied running order. Report any missing or extra content.

Check compiler warnings and confirm the expected IDs in the output’s `themes.json`. For theme or song changes, follow `docs/READABILITY.md` in Misa. Set `SONG_ID` to the changed arrangement ID, repeat `--inspect` for multiple songs, or omit `--inspect "$SONG_ID"` to check every song in the library. This command rebuilds the library and writes a report.

```sh
: "${MISA:?Set the Misa checkout path}" "${LIBRARY:?Set the target library path}" "${SONG_ID:?Set the song arrangement ID}"
node "$MISA/tools/certify.mjs" --data "$LIBRARY" --out "$LIBRARY/dist" --inspect "$SONG_ID" --check
```

Use the presenter instructions in Misa’s `README.md` to rehearse with `--data "$LIBRARY"`. Check neighboring slides, page turns, service jumps and the audience view. Verify notes stay private. The portable viewer contains notes and hidden slides, so keep it with the operator. Record editorial and layout approvals only after an attributed review of each. A passing audit alone grants neither. Summarize changes, checks run and any remaining content or display questions.
