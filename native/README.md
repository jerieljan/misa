# Misa

Misa is a native Rune presenter for a computer with an extended display. It reads the same compiled library as the browser presenter. The two apps run independently. Use the browser presenter for a remote projector over the parish network.

## Run from the project root

Install rustup and uv. Rune is pinned to a Git revision and rustup selects Rust 1.99.1 inside this directory. Allow time for the first build.

With a [local Misa config](../README.md#use-a-separate-slide-library), run the browser presenter once to compile the configured library. Then start the desktop app with `cargo run --locked` from `native/`. To compile the configured library without starting the browser server, pass its `presentations/` directory as `--source` and the configured output directory as `--out` to `uv run tools/presentations.py build`.

To run the desktop app with the sample library from the project root, use these commands.

```sh
uv run tools/presentations.py build --source examples/sample-library/presentations --out dist
cd native
MISA_LIBRARY=../dist cargo run --locked
```

Move **Misa · Audience** onto the projector and double-click it to toggle full screen. If you close the audience window, choose **Reopen audience** in the presenter. It restarts in black. Give the presenter window keyboard focus. The audience starts in black. Rebuild the library and restart the desktop app after editing Markdown. Set `MISA_LIBRARY` to a different directory containing `catalog.json` for a single launch. You can also set `MISA_ARTWORK` and `MISA_THEME` to override the configured artwork and starting theme.

| Action | Control |
| --- | --- |
| Search titles, filenames or text | / then type, ↑ ↓ to choose, Enter to open, Esc to cancel |
| Adjust readability | Choose **Aa** to set a preset, line counts and text sizes. Click outside the popover or press Escape to close it. |
| Change versions or switch themes | Use the header controls or choose a source file in the library |
| Show the preview | Start, or press Freeze again to resume. F works for both. |
| Keep presenting across song, version and theme changes | Choose Follow while live or frozen. Choose it again to return to Live. |
| Hold the current output while browsing other slides | Freeze or H, including while following |
| Advance or go back | Space, arrows, Page Up or Page Down, section names or thumbnails |
| Jump to a slide | Outside the library, type its number and press Enter. Press Esc to cancel or wait two seconds after the last digit. |
| Return to a saved service after a song | R |
| Return to black and preview | Stop, B or Esc on the main screen. This also ends Following. In the library, Esc closes the library and keeps the audience display as it is. |

The selected transition applies to slide changes, text resizing, Start from black and Stop to black. Choose **None** for instant changes. By default, opening a different deck or version, returning to a service or switching themes freezes the output until you select the blue **Freeze** button or press F. With **Follow** on, these changes go live immediately. Click a Library result or press Enter to open it. Hovering or highlighting a result never changes the audience window. Hidden slides stay private. While following, selecting the next visible slide updates the audience again. The timeline uses section metadata, common English and Filipino cues, then excerpts for long passages without named sections.

Choose **Custom** for a slide’s own design. Misa switches to Ink on ordinary slides and restores Custom on the next designed slide. Paper and Ink use Inter. Lent, Marian and Missal use Bitter for body text. Gaudete uses Lexend Deca. The remaining themes use Source Serif 4 for body text. All 14 standard themes support [responsive lyrics](../docs/READABILITY.md). Check warnings before presenting. Imported graphics, videos and builds are not reproduced.

## Drive Rune without opening windows

Run these commands from this directory after the debug build. Change the deck ID and original slide number to select a different starting point. By default Misa opens the first service collection in the library. Set `MISA_THEME` to `paper`, `ink`, `custom` (also accepts `service`), `advent`, `contrast`, `olive`, `adoration`, `vigil`, `ember`, `parol`, `spring`, `lent`, `marian`, `missal` or `gaudete` to choose the initial theme. For a [library theme](../docs/FORMAT.md#library-themes), use the folder ID with the `library:` prefix, for example `MISA_THEME=library:evening`. The compiled `themes.json` belongs beside `catalog.json`. A missing theme falls back to Ink. Older settings `vine`, `paschal` and `allo` still select Olive, Adoration and Spring. Run `misa rehearse engine-hash` to print the engine and font fingerprint used by `tools/certify.mjs`.

```sh
export MISA_DECK=mass-key-ab734e1a MISA_SLIDE=3
app=target/debug/misa
$app --scene live --snap ../dist/presenter.png --tree ../dist/presenter.json --scale 1 --settle
$app --window audience --scene live --size 1920x1080 --scale 1 --snap ../dist/audience.png
$app --scene library --size 960x640 --snap ../dist/search.png
$app rehearse inspect f next / 'type=All My Days' enter f next r f b
$app rehearse click=start click=follow / 'type=All My Days' enter next r click=follow click=freeze click=stop
$app rehearse f finish b > ../dist/service.jsonl
$app rehearse audit > ../dist/audit.jsonl
```

Rehearsal sends keys to a separate Rune runtime. Each output line records the preview and audience state. Use single characters, `type=...`, `next`, `prev`, `up`, `down`, `enter`, `esc`, `backspace`, `pgup`, `pgdn`, `click=<element key>`, `theme=custom`, `theme=library:evening` or `inspect`. Use the separate audience snapshot command to check the projected view. The `finish` action steps through all remaining visible slides. The `audit` action measures every slide in the library, including hidden ones. It flags body sizes below 40 pixels at 1600 × 900 and reports omitted media. Review the flagged slides visually. The measurements do not assess contrast or reading distance.

Rune also supports [timed input scripts](https://github.com/anomalyco/rune/blob/5f44235e35c2e9abc55c1099be4894a3e5b090bd/crates/rune/README.md#headless-input-scripts) via `--script`. Inspect the tree for button keys. Presenter screenshots and trees can contain private notes.

Use the `readability` scene to inspect the settings panel. Set `MISA_READABILITY` to a preset name or a JSON profile such as `{"preferred":2,"max":3,"size":135,"minimum":110}`. Font sizes are tenths of a percent of slide height. Rehearsal starts with Projector unless overridden. It does not change saved preferences.

```sh
target/debug/misa rehearse inspect f 'readability=Small TV' f next prev b
target/release/misa rehearse certify > ../dist/measurements.jsonl
```

Use [the certification command](../docs/READABILITY.md) from the project root to build the release executable and generate a grouped report. The original `audit` action still reports the minimum text size and total line count across all parts for each logical slide.
