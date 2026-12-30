# Misa

Misa runs in a browser or as a [native desktop app](native/README.md). Both use Rune for the presenter and audience views. The browser version runs on one computer or across a local network.

Misa is designed around Roman Catholic workflows by default. Its presentation engine supports other communities through their own slide libraries.

Edit the shared Rune views in [native/src/view.rs](native/src/view.rs), the browser integration in [native/src/web.rs](native/src/web.rs) and [web/](web/), and the public [sample library](examples/sample-library/README.md). The [original React presenter](live/) and [portable offline viewer](viewer/) remain available.

[Documentation](docs/README.md) · [Adapt the authoring skill](docs/README.md#adapt-the-authoring-skill-for-your-community) · [Readability and certification](docs/READABILITY.md) · [Project foundations](docs/FOUNDATIONS.md) · [Authoring guide](docs/FORMAT.md) · [Sample library](examples/sample-library/README.md) · [Contributing](CONTRIBUTING.md)

Start with the foundations guide to learn how to keep variations independent, how the viewer handles slide breaks and what to check before retiring an original deck.

## Present from two computers

Install Node.js 24 or newer, Bun, uv and rustup on the presenter computer. The projector needs only a browser. From the project root, install the web build tools once. The wasm-bindgen CLI version must match [Cargo.lock](native/Cargo.lock).

```sh
cd native
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cd ..
```

Build Misa and start the server on a trusted private network.

```sh
bun install
bun run build
bun run lan
```

1. Open [the presenter](http://127.0.0.1:5173/) on that computer. Leave the terminal running.
2. On the projector computer, open the **LAN display** address printed in the terminal for your shared network. On the same computer as the server, open the local **Display** address (`http://127.0.0.1:5173/display`) or click the **Audience** preview so the browser keeps WebGPU acceleration. Double-click the display to toggle full screen. On compact screens, tap the **Audience** row. The count below **Audience** shows how many displays are connected.
3. Press **/** and type a title or a few words. Use ↑ and ↓ to choose a result and Enter to open it. Choose a source file in the library for songs with multiple versions. Click a thumbnail or section to jump to it. Outside the library, type a slide number and press **Enter** to jump. The number clears after two seconds without another digit or when you press **Esc**.
4. Choose **Start** (**F**) to go live. Arrow keys and Space change the projected slide. **Freeze** (**H**) keeps the current slide on screen while you browse. **Stop** (**B**) returns to black and ends Following.
5. By default, opening another presentation, switching versions, changing themes or returning to a service freezes the output. Select the blue **Freeze** button or press **F** to resume. Open a service before a song to save your place.
6. For immediate switches, choose **Follow** while live or frozen. From Frozen, this immediately shows the selected visible slide. Clicking a Library result or pressing Enter now sends it to the audience. Hovering and moving through results with the arrow keys stay private. Hidden slides also stay private. Choose **Follow** again to return to Live, or **Freeze** to hold the current slide.

### Navigate service collections

Click the title to switch between service collections in your library. Each keeps its place during the session. Expand a group in the outline and choose a section. **[** and **]** move between sections. Section jumps land on the first visible content slide. Arrow keys still include the black pauses.

Press **S** to search this collection by section or words on a slide. Press **/** from the presenter to search the whole library. **Show skipped** reveals alternatives for private review. A section jump while live works like a slide change. Freeze first to preview privately.

On slides with their own design, **✦ Custom** appears first in the theme picker. Choose it to use the presentation’s design. Misa switches to **Ink** on slides without a design and restores **Custom** on the next designed slide. Choosing a standard theme ends this automatic switching. Posters and black pauses stay the same in every theme. See [editing collections](docs/FORMAT.md#edit-a-collection) for weekly changes and local artwork.

### Presentation settings

Use the transition menu beside the theme picker to change how the audience sees the next slide. **Gradient wipe** is the default and reveals the new slide from top to bottom with a soft edge. **None** switches instantly. **Crossfade** blends slides together. **Magic Move** moves and resizes matching lines while fading other text in and out. Only **Magic Move** moves a song title from its title card to the verse. Readability adjustments still animate with any transition enabled. The selected transition also applies when you press **Start** from black or **Stop** to return to black.

Choose **Aa** next to the theme to set readability. Start with **Small TV**, **Large TV**, **Projector** (default) or **Large venue**. Adjust the preferred and maximum line counts, text size and minimum size. Misa saves the settings on this device. For mixed screens, choose settings that work on the hardest screen to read. Changing settings follows the same Freeze and Follow rules as switching themes.

To apply your readability settings to prayers, readings and other non-song text, turn on **Aa → Scale non-song text**. It starts off. The Custom theme fits text inside the original design, so long passages may still need smaller type.

The presenter starts with the **Ink** theme. Paper and Ink share line breaks and use Inter with bold refrains. Advent and Contrast center the words in Source Serif 4.

| Theme | Suggested use | Text layout |
| --- | --- | --- |
| Lent | Ash Wednesday, Lent, Holy Week and penitential services | A narrow column of ivory text between two crosses on violet |
| Marian | Immaculate Conception, Assumption and the Rosary | Right-aligned text beside a draped gold rosary on sapphire blue |
| Missal | Readings, Mass responses, Ordinary Time and solemnities | Top-left charcoal text and red rubrics inside a double frame on parchment |
| Gaudete | Third Sunday of Advent and fourth Sunday of Lent (Laetare) | Centered text above a band of rose and violet stained glass |
| Olive | Ordinary Time | Left-aligned serif text beside an olive branch on deep green |
| Adoration | Eucharistic adoration, Benediction and Corpus Christi | Centered serif text beneath a gold monstrance on ivory |
| Vigil | Easter Vigil and Easter season | Warm ivory text beside a Paschal candle on a dark background |
| Ember | Pentecost and feasts of martyrs | Centered serif text beside a red stained-glass flame |
| Parol | Christmas and New Year | Centered ivory text beside a gold and red star lantern |
| Spring | Baptisms and family Masses | Centered navy serif text above quiet baptismal water bands |

All 14 themes split long lyrics into parts. The small song title stays at the bottom as you move through the verses. Standalone title cards keep their larger type. Use the arrow keys to check each part. Inspect warnings for paired boxes, media or small text before going live. See [Readability](docs/READABILITY.md) for settings and the review process. Run `bun run certify` after library or layout changes to rebuild the song review queue in `dist/READABILITY.md`.

Anyone who can reach the LAN port can view the current slide. Presenter access is local unless you enable phone pairing. Use one presenter tab. The server remembers the last projected page in memory. A display that loses its connection holds its page and reconnects automatically. Restarting the server clears the output.

The browser downloads the WebAssembly module, scripts and fonts from the presenter computer. No internet connection is needed during Mass. The first load transfers about 11 MB for the compressed WebAssembly module. Open the display before the service.

### Browser rendering and LAN performance

[Rune’s web target](https://github.com/anomalyco/rune/blob/5f44235e35c2e9abc55c1099be4894a3e5b090bd/WEB.md) requires **WebGPU** for hardware-accelerated rendering. Because all modern browsers restrict WebGPU to secure contexts (`http://localhost`, `http://127.0.0.1`, or trusted `https://`), opening Misa over a plain LAN HTTP address such as `http://192.168.x.x:5173/display` disables WebGPU and falls back to single-threaded CPU software rendering. The same fallback happens in browsers or devices without a WebGPU adapter.

When Misa falls back to CPU rendering, it logs a `[Misa]` warning in the browser console, caps rendering resolution to limit per-frame pixel work, and optimizes same-background transitions. Performance is still lower than WebGPU, especially for cross-theme illustrated wipes and scrolling on low-power devices (such as phones or Raspberry Pis).

- **Same computer as the server:** Open `http://127.0.0.1:5173/display` instead of the LAN IP to keep full-resolution WebGPU rendering.
- **Dedicated LAN displays:** Test transitions on the actual projector hardware first. For full WebGPU over a LAN, serve Misa behind trusted HTTPS (for example, a local reverse proxy with a trusted certificate) or, on managed Chromium kiosk displays, allow the server origin with `--unsafely-treat-insecure-origin-as-secure`.
- **Fallback option:** Choose **None** as the transition if a low-power display device struggles with animated transitions.

The presenter fetches the private library from the local server. Only the public slide content, theme and transition travel to the audience. [Allo Variable](https://allo.joshpuckett.me/), Source Serif 4, Bitter, Lexend Deca and Inter ship with the browser build for consistent text layout. Desktop Misa bundles the same text faces and runs independently of the web session.

## Present from a phone

On a trusted Wi-Fi network, build Misa and run `bun run start -- --remote-presenter`. With `"remote_presenter": true` in your config, run `bun run start`. On the phone, scan the QR code next to the **Phone presenter** link for that network, or open the link directly. On the server computer, open [the audience display](http://127.0.0.1:5173/display). Tap **Start** on the phone to begin, then use the slide controls there.

By default, the server listens only on `127.0.0.1`. Set `"lan": true` in [the config](#use-a-separate-slide-library) to listen on all IPv4 interfaces (`0.0.0.0`) and allow network audience displays. Set `"remote_presenter": true` to enable phone pairing on each launch. That setting also enables LAN listening. The pairing link grants access to the controls and presenter notes until the server restarts. Keep it private. LAN mode uses unencrypted HTTP, so use it only on a network you trust.

## Use a separate slide library

Misa works with any slide library that follows [FORMAT.md](docs/FORMAT.md). To use your library every time, create `~/.config/misa/config.jsonc`. Misa uses `$XDG_CONFIG_HOME/misa/config.jsonc` if set to an absolute path, or `%APPDATA%\misa\config.jsonc` on Windows when available.

```jsonc
{
  // Folder containing presentations/ and optional library/ review files.
  "data": "/path/to/your-library",
  // Optional. Defaults to dist/ inside the library.
  "out": "/path/to/your-library/dist",
  // Optional. Misa also checks artwork/ and themes/service/ inside the library.
  "artwork": "/path/to/your-library/themes/service",
  // Optional. Sets the desktop app's starting theme.
  "desktop_theme": "ink",
  "lan": false,
  "remote_presenter": false
}
```

Misa reads relative paths from the folder containing the config file. Run `bun run dev` to build and start the browser presenter. It compiles the library and watches the presentation files for edits. After the first build, `bun run start` and `bun run lan` use the same config. Restart Misa after editing the config.

Command-line options take precedence over environment variables and config settings. Passing `--data` or setting `MISA_DATA` selects a different library and also resets the configured output and artwork paths for that launch. Use `--out` or `--artwork` to override those paths separately. Without a config or a library override, a standalone checkout uses the included [sample library](examples/sample-library/README.md).

```sh
bun run start -- --data /path/to/your-library
bun run lan -- --data /path/to/your-library
bun tools/build-viewer.mjs --data /path/to/your-library
node tools/certify.mjs --data /path/to/your-library
```

## Run locally

Use `bun run dev` to build and start Rune locally. After the first build, `bun run start` starts the existing bundle. Restart with `bun run dev` after Rust or browser code changes. For the original React interface, use `bun run dev:react` with Vite hot reload or `bun run build:react` followed by `bun run start:react`. All use [port 5173](http://127.0.0.1:5173/) by default. Set `PORT` to choose another port. Restart after changing [server.ts](server.ts).

All server modes compile Markdown on startup and watch for edits. A successful rebuild refreshes the library in preview mode and leaves the projected page unchanged. If a rebuild fails, the previous library stays available. Check the terminal for the file and error. Rebuild the offline copy separately before taking it to Mass.

## Portable offline viewer

Open `Viewer.html` in a browser to search and present the library offline. The file embeds all decks and presenter notes. Keep it on the presenter's computer.

Press `/` to search, then Enter to open the first match. Choose a version below the title where available. Press `F` to present, use the arrow keys to navigate, `B` to black out the screen and Escape to return. On a touch screen, tap the left quarter to go back, the upper-right corner to exit or elsewhere to advance. Open a service before switching to a song to get a return button in the library. Positions last until you reload.

The viewer uses manual advance and skips hidden slides during playback. The thumbnail strip lets you inspect hidden slides. The viewer shows extracted text and omits embedded media, original artwork and builds. Review slides with fit warnings before using them in Mass.

After cloning or editing Markdown, build the offline viewer and indexes from the project root with uv and Bun.

```sh
uv run tools/presentations.py build --source examples/sample-library/presentations --out examples/sample-library/dist
bun tools/build-viewer.mjs --data examples/sample-library
```

The bundler replaces `Viewer.html` in the library directory each time.

Git tracks the viewer source, themes, tools, format documentation and the public [sample library](examples/sample-library/README.md). Generated `dist/` folders and `Viewer.html` files stay local.

