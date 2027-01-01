# <img src="web/favicon.svg" width="40" height="40" alt=""> Misa

Misa is church presentation software for songs and mass slides, but with modern expectations and the web in mind.

## Why Misa exists

Misa exists to solve problems that conventional presentation software simply doesn't aim to solve: handling several hundreds of songs and a focus on presentation control.

During mass, you _need_ to be quick at getting the songs you need. Song lineups change depending on the choir and the occasion, and often it's hard to find a song from a few lyrics. It's also necessary to switch between the main mass lineup and gracefully transitioning between them all. This kind of problem is especially annoying when you have to resize text larger for a different screen since it usually leads to manually editing dozens of slides. Not all parishes are made equal too, Some have repurposed monitors, TV screens, projectors and large format displays or even an OBS stream and it's a struggle to ensure readability.

I built Misa because all of these problems have been solved ages by the modern web. We have stylesheets, animation frameworks and the richness of web technologies that basically solve all of these concerns that presentation software simply never realized as problems. And hey, with the use of AI you can achieve more than what's out there.

Its design is intentionally inspired exactly by that: I wanted to use a cutting edge framework like Rune, have our own schema and format to build slides the way it's meant to fulfill this kind of use case, and of course, use whatever the modern web has to offer, with the system running its own server and doing things with browsers as long as it's connected via the network.

## How it works

The project expect _you to maintain a library of songs and texts in Markdown files_. It's recommended to check the examples and [Project foundations](docs/FOUNDATIONS.md). It describes the mechanics of the system and to see how variations stay independent, how Misa handles slide breaks, and what to check before retiring an original deck. The system works with them, compiles it so the renderer can do its work.

You can make use of AI to help you along and you can make changes as you see fit via a text editor or through an agent.

When you run Misa, you are presented with two views, the _presenter_ and the _display_. The _presenter_ is your control center for viewing and reviewing and switching between songs and slides, and adjusting visuals like styles, transitions and font sizes. The _display_ is the presentation matter itself, intended to be shown full-screen on another display.

Misa uses [Rune](https://github.com/anomalyco/rune) to render each slide for the provided themes and screen readability settings. Unlike regular presentation software, Misa also handles text wrapping across slides and long texts are split into parts automatically.

Note: Misa was built with Roman Catholic mass in mind. Besides the name and the themes that come with the project, the software should be usable even for non-religious purposes. It's on you to provide a library of songs and materials.

## Core Features

Misa features the following:

- **Presenter and Display:** The presenter and display combo is similar to what Keynote and PowerPoint does for presenter views, but offers a bit more than those. For Misa in particular, these can be run on the same computer or across your local network, or even on a phone. A typical setup is two Chrome browser windows, the presenter on your main display and the audience display on your extended monitor.

The presenter operates like a control panel. It sends commands to all displays, and you have the controls to play, stop, freeze and follow what's on the presenter to allow you to rapidly switch between decks and songs.

- **Native App:** If you don't want to use the browser, the native [Rune desktop app](native/README.md) can also be used instead for a computer connected directly to an extended display. It reads the same compiled library as the browser version.

The native app generally performs better, since WebGPU is usually restricted between devices unless your local network is on HTTPS.

- **Themes** Choose a standard theme, use Custom for authored service layouts, or [add themes to your library](docs/FORMAT.md#library-themes).

- **Text Scaling** Most presentation software is generally tied down to the slides that were defined for the text. Misa does it differently by allowing text to reflow across slides depending on the screen size, lines or your preferred text scaling. This is intended for ensuring song stanzas and passages being shown in sets, rather than getting clipped off at awkward spots.

Check the following documents for more information:

- [Documentation](docs/README.md)
- [Project foundations](docs/FOUNDATIONS.md)
- [Authoring guide](docs/FORMAT.md)
- [Adapt the authoring skill](docs/README.md#adapt-the-authoring-skill-for-your-community)
- [Readability and certification](docs/READABILITY.md)
- [Sample library](examples/sample-library/README.md)
- [Contributing](CONTRIBUTING.md)

## AI Disclosure

This project is _mostly AI assisted in its implementation_, but with a human strongly steering its vision, judgment, design and flow.
The project follows the ethos of the [**No AI Slop Manifesto**](https://www.slopmanifesto.com/). AI _is used_, but I take care of how much of it is applied.

If this bothers you, simply choose not to use this software.

_The sections below forth are partially AI-generated, but with my review._

## Getting started

### Prerequisites and first build

Install _Node.js 24 or newer, Bun, uv, and rustup_ on the presenter computer. A separate projector computer needs only a browser in the same network.

From the project root, install the web build tools once. The `wasm-bindgen-cli` version must match [native/Cargo.lock](native/Cargo.lock).

```sh
cd native
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cd ..
```

Install dependencies, build Misa, and start the server on a trusted private network:

```sh
bun install
bun run build
bun run lan
```

### Present from one or two computers

1. Open [the presenter](http://127.0.0.1:5173/) on the presenter computer and leave the terminal running.
2. Connect the audience display:
   - **Second computer:** Open the **LAN display** address printed in the terminal for your shared network.
   - **Same computer:** Open `http://127.0.0.1:5173/display` or click the **Audience** preview so the browser keeps WebGPU acceleration.
   - Double-click the display to toggle full screen. On compact screens, tap the **Audience** row. The count below **Audience** shows how many displays are connected.
3. Search and open slides: Press **/** and type a title or a few words. Use ↑ and ↓ to pick a result and press **Enter** to open it. For songs with multiple versions, choose a source file in the library. Click a thumbnail or section to jump to it. Outside the library, type a slide number and press **Enter** to jump (the number clears after two seconds or when you press **Esc**).
4. Control playback: Choose **Start** (**F**) to go live. Use the arrow keys or **Space** to change slides. Press **Freeze** (**H**) to hold the current slide on screen while you browse privately. On the main screen, choose **Stop** or press **B** or **Esc** to return to black and turn off Follow mode. In the library, **Esc** returns to the main screen and keeps the audience display as it is.
5. Switch safely between decks: By default, opening another presentation, switching versions, changing themes, or returning to a service freezes the audience output. Select the blue **Freeze** button or press **F** to show the new slide. Open a service before switching to a song so Misa saves your place.
6. Switch immediately with Follow mode: Choose **Follow** while live or frozen to send changes straight to the audience. From Frozen, this immediately shows the selected visible slide. Clicking a library result or pressing **Enter** then updates the audience right away. Hovering, moving through search results with the arrow keys, and viewing hidden slides all stay private. Choose **Follow** again to return to Live, or **Freeze** to hold the current slide.

### Navigate service collections

Click the title to switch between service collections in your library. Each collection remembers its place during the session. Expand a group in the outline and pick a section, or press **[** and **]** to move between sections. Section jumps land on the first visible content slide, while arrow keys still step through black pauses.

Press **S** to search the current collection by section or slide text. Press **/** from the presenter to search the whole library. Turn on **Show skipped** to inspect alternative slides privately. Jumping to a section while live updates the audience just like a slide change, so freeze first if you want to preview privately.

On slides that include their own design, **Custom** is available in the theme picker. Selecting it uses the presentation's design. Misa falls back to **Ink** on slides without a custom design and switches back to **Custom** on the next designed slide. Picking any standard theme turns off this automatic switching. Posters and black pauses stay the same in every theme. See [editing collections](docs/FORMAT.md#edit-a-collection) for weekly changes and local artwork.

### Correct a slide during Mass

Press **H** before navigating to a different reading if you want to work privately. In Live or Frozen mode, both edit actions hold the projected page. Check the preview and press **F** to show the correction.

**Follow stays on during edits.** Typing in Quick edit stays private. **Apply live** and **Restore original live** update the audience immediately. Saving Markdown also updates the current visible page after a successful rebuild, including saves by another app or an agent. Freeze first if your editor autosaves unfinished text. Hidden slides remain private.

- **Quick edit** (**E**) changes the selected slide's text boxes in this browser tab. Press **⌘Enter** or **Ctrl+Enter** to activate **Apply to preview** or **Apply live**. Preview starts at the first page. Follow keeps the current page if it still exists. A gold dot on the pencil marks a temporary edit. Open it again and choose **Restore original** to undo it. **Esc** dismisses an unfinished edit. Reloading the tab clears all overrides. Other presenters keep their own copies.
- **Edit source** (outward arrow, **⌘E** or **Ctrl+E**, where the browser allows it) opens the section's Markdown file or the standalone deck in the computer's default Markdown app. Open Misa through localhost or 127.0.0.1 on the server computer to use it. Save the file to refresh all presenters. If a rebuild fails, fix the reported error and save again. Quick edits survive a rebuild only when the original slide still matches at the same position.

### Present from a phone

On a trusted Wi-Fi network, build Misa and start the server with phone pairing enabled:

```sh
bun run start -- --remote-presenter
```

If you set `"remote_presenter": true` in your [config file](#use-a-separate-slide-library), run `bun run start` instead.

1. On your phone, scan the QR code next to the **Phone presenter** link printed in the terminal, or open the link directly.
2. On the server computer, open [the audience display](http://127.0.0.1:5173/display).
3. Tap **Start** on the phone to begin, then use the slide controls there.

Keep the pairing link private. Anyone with the link gets access to playback controls and presenter notes until the server restarts.

### Transitions, readability, and themes

#### Transitions

Use the transition menu beside the theme picker to control how slides change:

- **Gradient wipe** (default): Reveals the next slide from top to bottom with a soft edge.
- **None:** Switches immediately.
- **Crossfade:** Blends slides together.
- **Magic Move:** Moves and resizes matching lines while fading other text in and out. This is the only transition that animates a song title from its title card onto the verse.

The selected transition also applies to readability adjustments, **Start** from black, and **Stop** to black.

#### Readability

Choose **Aa** next to the theme picker to adjust text sizing. Start with a preset (**Small TV**, **Large TV**, **Projector** as default, or **Large venue**), then fine-tune preferred and maximum line counts, text size, and minimum size. Misa saves these settings on the current device. When presenting to mixed screens, choose settings that work on the hardest screen to read. Readability changes follow the same Freeze and Follow rules as theme changes.

To apply these settings to prayers, readings, and other non-song text, turn on **Aa → Scale non-song text** (off by default). The **Custom** theme fits text inside the original slide design, so long passages may still shrink to fit.

#### Themes

The presenter starts with **Ink**. **Paper** and **Ink** share line breaks and use Inter with bold refrains. **Advent** and **Contrast** center text in Source Serif 4. Ten additional themes add illustrated liturgical layouts:

| Theme     | Suggested use                                              | Text layout                                                               |
| --------- | ---------------------------------------------------------- | ------------------------------------------------------------------------- |
| Lent      | Ash Wednesday, Lent, Holy Week and penitential services    | A narrow column of ivory text between two crosses on violet               |
| Marian    | Immaculate Conception, Assumption and the Rosary           | Right-aligned text beside a draped gold rosary on sapphire blue           |
| Missal    | Readings, Mass responses, Ordinary Time and solemnities    | Top-left charcoal text and red rubrics inside a double frame on parchment |
| Gaudete   | Third Sunday of Advent and fourth Sunday of Lent (Laetare) | Centered text above a band of rose and violet stained glass               |
| Olive     | Ordinary Time                                              | Left-aligned serif text beside an olive branch on deep green              |
| Adoration | Eucharistic adoration, Benediction and Corpus Christi      | Centered serif text beneath a gold monstrance on ivory                    |
| Vigil     | Easter Vigil and Easter season                             | Warm ivory text beside a Paschal candle on a dark background              |
| Ember     | Pentecost and feasts of martyrs                            | Centered serif text beside a red stained-glass flame                      |
| Parol     | Christmas and New Year                                     | Centered ivory text beside a gold and red star lantern                    |
| Spring    | Baptisms and family Masses                                 | Centered navy serif text above quiet baptismal water bands                |

All 14 standard themes split long lyrics into pages. The small song title stays at the bottom across verses, while standalone title cards keep their larger type. Step through parts with the arrow keys and check warnings for paired boxes, omitted media, or small text before going live. See [Readability and certification](docs/READABILITY.md) for the full review workflow, and run `bun run certify` after library or layout changes to rebuild the song review queue in `dist/READABILITY.md`.

On a wide presenter, open the theme picker and hover over a name or use **↑** and **↓** to preview the current slide privately. Click a name or press **Enter** to apply it. Press **Esc** to cancel. On smaller screens, choose directly from the compact menu.

Choose **Sunday** under **Theme sets** (shown as **Set · Sunday** in the compact menu) to use Sunday for services, Paper for songs and Ink for announcements in the sample library. A sung response inside a service keeps the service theme. Choose a single theme to stop automatic switching. If the audience is frozen, press **F** when ready. See [Choosing and building themes](docs/THEMES.md) for examples and version 2 limits.

To preview after adding or changing a theme, restart `bun run start -- --data /path/to/your-library` and reload both browser tabs. The server compiles the library at startup. You can keep using the same Misa build. For desktop, recompile the library and restart [the app](native/README.md).

## Use a separate slide library

Misa works with any slide library that follows [FORMAT.md](docs/FORMAT.md). Without a config file or command-line override, a standalone checkout uses the bundled [sample library](examples/sample-library/README.md).

To use your own library by default, create `~/.config/misa/config.jsonc` (or `$XDG_CONFIG_HOME/misa/config.jsonc` if set to an absolute path, or `%APPDATA%\misa\config.jsonc` on Windows):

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
  "remote_presenter": false,
}
```

Misa resolves relative paths from the folder containing the config file. Restart Misa after editing the config.

- By default, the server listens only on `127.0.0.1`.
- Setting `"lan": true` listens on all IPv4 interfaces (`0.0.0.0`) so network displays can connect.
- Setting `"remote_presenter": true` enables phone pairing on each launch and also enables LAN listening.

Command-line options take precedence over environment variables and config settings. Passing `--data` or setting `MISA_DATA` selects another library and resets the configured output and artwork paths for that launch. Use `--out` or `--artwork` to override those paths separately:

```sh
bun run start -- --data /path/to/your-library
bun run lan -- --data /path/to/your-library
bun tools/build-viewer.mjs --data /path/to/your-library
node tools/certify.mjs --data /path/to/your-library
```

## Portable offline viewer

Open `Viewer.html` in any browser to search and present a library offline. Because the file embeds every deck, hidden slide, and presenter note, keep it on the presenter computer.

- **Search and open:** Press **/** to search, then press **Enter** to open the first match. Choose a version below the title when multiple versions exist.
- **Navigate:** Press **F** to present, use the arrow keys to move between slides, **B** to black out the screen, and **Esc** to exit. On a touch screen, tap the left quarter to go back, the upper-right corner to exit, or anywhere else to advance.
- **Return to service:** Open a service before switching to a song to get a return button in the library. Saved positions last until you reload.

The offline viewer uses manual advance and skips hidden slides during playback, though you can inspect hidden slides in the thumbnail strip. It displays extracted text and omits embedded media, original artwork, and builds. Review any slides with fit warnings before presenting them.

After cloning or editing Markdown, rebuild the compiled library and `Viewer.html` from the project root with uv and Bun:

```sh
uv run tools/presentations.py build --source examples/sample-library/presentations --out examples/sample-library/dist
bun tools/build-viewer.mjs --data examples/sample-library
```

The bundler replaces `Viewer.html` in the library directory each time. Git tracks the viewer source, themes, tools, format documentation, and the public [sample library](examples/sample-library/README.md). Generated `dist/` folders and `Viewer.html` files stay local.

## Local development

Use `bun run dev` to compile your configured library, watch presentation files for edits, and build and start the Rune browser presenter locally. After the first build, `bun run start` and `bun run lan` reuse the existing bundle with the same config. Restart with `bun run dev` after Rust or browser code changes.

All server modes compile Markdown on startup and watch for edits. A successful rebuild refreshes the browser presenter. Only Follow sends changes to the audience automatically. If a rebuild fails, the previous library stays available and the terminal prints the file and error. Rebuild the offline viewer separately before taking it to a service.

- **Ports and server:** All modes listen on [port 5173](http://127.0.0.1:5173/) by default. Set `PORT` to use another port, and restart after editing [server.ts](server.ts).
- **Code entry points:** Edit the shared Rune views in [native/src/view.rs](native/src/view.rs), the browser integration in [native/src/web.rs](native/src/web.rs) and [web/](web/), and the public [sample library](examples/sample-library/README.md).
- **Legacy React presenter:** The [original React presenter](live/) and [portable offline viewer](viewer/) remain available. Use `bun run dev:react` for Vite hot reload, or `bun run build:react` followed by `bun run start:react`.

## Browser rendering, networking, and LAN performance

### Offline operation and network security

The browser downloads the WebAssembly module, scripts, and fonts from the presenter computer. No internet connection is needed during Mass. The first load transfers about 11 MB for the compressed WebAssembly module, so open the audience display before the service starts.

- The presenter fetches the private library from the local server. Only the public slide content, theme, and transition are sent to audience displays.
- Anyone who can reach the LAN port can view the current slide. Presenter access stays local unless you enable phone pairing.
- LAN mode uses unencrypted HTTP, so use it only on a network you trust.
- Use one presenter tab. The server keeps the last projected page in memory. A display that loses its connection holds the current page and reconnects automatically, while restarting the server clears the output.

### WebGPU and CPU fallback

[Rune's web target](https://github.com/anomalyco/rune/blob/5f44235e35c2e9abc55c1099be4894a3e5b090bd/WEB.md) requires **WebGPU** for hardware-accelerated rendering. Because modern browsers restrict WebGPU to secure contexts (`http://localhost`, `http://127.0.0.1`, or trusted `https://`), opening Misa over a plain LAN HTTP address like `http://192.168.x.x:5173/display` disables WebGPU and falls back to single-threaded CPU software rendering. The same fallback happens on browsers or devices without a WebGPU adapter.

When CPU rendering is active, Misa logs a `[Misa]` warning in the browser console, caps rendering resolution to limit per-frame pixel work, and optimizes same-background transitions. Performance is still lower than WebGPU, especially for cross-theme illustrated wipes and scrolling on low-power devices such as phones or Raspberry Pis.

- **Same computer as the server:** Open `http://127.0.0.1:5173/display` instead of the LAN IP to keep full-resolution WebGPU rendering.
- **Dedicated LAN displays:** Test transitions on the actual projector hardware first. For full WebGPU over a LAN, serve Misa behind trusted HTTPS (such as a local reverse proxy with a trusted certificate) or, on managed Chromium kiosk displays, allow the server origin with `--unsafely-treat-insecure-origin-as-secure`.
- **Low-power fallback:** Set the transition to **None** if a display struggles with animated transitions.

### Bundled fonts

[Allo Variable](https://allo.joshpuckett.me/), Source Serif 4, Bitter, Lexend Deca, and Inter ship with the browser build for consistent text layout. The desktop app bundles the same fonts and runs independently of the browser session.
