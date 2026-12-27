# Misa

Misa is a native Rune presenter for a computer with an extended display. It reads the same compiled library as the browser presenter. The two apps run independently. Use the browser presenter for a remote projector over the parish network.

## Run from the project root

Install rustup and uv. Rune is pinned to a Git revision and rustup selects Rust 1.99.1 inside this directory. Allow time for the first build.

```sh
uv run tools/presentations.py build
cd native
cargo run --locked
```

Move **Misa · Audience** onto the projector and double-click it to toggle full screen. If you close the audience window, choose **Reopen audience** in the presenter. It restarts in black. Give the presenter window keyboard focus. The audience starts in black. Rebuild the library and restart Misa after editing Markdown. Set `MISA_LIBRARY` to the absolute directory containing catalog.json if you move the library.

| Action | Control |
| --- | --- |
| Search titles, filenames or text | / then type, ↑ ↓ to choose, Enter to preview, Esc to cancel |
| Change versions or switch themes | Use the header controls or choose a source file in the library |
| Show the preview | F |
| Hold the current output while browsing other slides | H |
| Advance or go back | Space, arrows, Page Up or Page Down, section names or thumbnails |
| Return to a saved service after a song | R |
| Cut to black and return to preview | B or Black screen. While typing in search, use the button. |

Navigation while live changes the audience window immediately. Opening a different deck, returning to a service or switching themes holds the current output until F. Hidden slides can be inspected but cannot go live. The timeline uses section metadata, common English and Filipino cues, then excerpts for long passages without named sections.

Paper is the default. Paper and Ink use the original Inter layout. Advent fits lyrics between the star and the hills. Contrast keeps the centered white-on-black layout. Use the arrows to move through parts of a split slide. Check small-text and omitted-media warnings before presenting. Imported graphics, videos and builds are not reproduced. Font availability affects layout. The Advent theme uses Georgia with Times New Roman, DejaVu Serif and Rune's default face as fallbacks.

## Drive Rune without opening windows

Run these commands from this directory after the debug build. Change the deck ID and original slide number to select a different starting point. The default is the Keynote Mass deck. Set `MISA_THEME` to `paper`, `ink`, `advent` or `contrast` to choose the initial theme.

```sh
export MISA_DECK=mass-key-ab734e1a MISA_SLIDE=3
app=target/debug/misa
$app --scene live --snap ../dist/presenter.png --tree ../dist/presenter.json --scale 1 --settle
$app --window audience --scene live --size 1920x1080 --scale 1 --snap ../dist/audience.png
$app --scene library --size 960x640 --snap ../dist/search.png
$app rehearse inspect f next / 'type=All My Days' enter f next r f b
$app rehearse f click=ink click=next f / click=blackout esc
$app rehearse f finish b > ../dist/service.jsonl
$app rehearse audit > ../dist/audit.jsonl
```

Rehearsal sends keys to a separate Rune runtime. Each output line records the preview and audience state. Use single characters, `type=...`, `next`, `prev`, `up`, `down`, `enter`, `esc`, `backspace`, `pgup`, `pgdn`, `click=<element key>` or `inspect`. Use the separate audience snapshot command to check the projected view. The `finish` action steps through all remaining visible slides. The `audit` action measures every slide in the library, including hidden ones. It flags body sizes below 40 pixels at 1600 × 900 and reports omitted media. Review the flagged slides visually. The measurements do not assess contrast or reading distance.

Rune also supports [timed input scripts](https://github.com/anomalyco/rune/blob/5f44235e35c2e9abc55c1099be4894a3e5b090bd/crates/rune/README.md#headless-input-scripts) via `--script`. Inspect the tree for button keys. Presenter screenshots and trees can contain private notes.
