# Misa

[Misa, the native Rune presenter](native/README.md) runs the operator and audience windows on one computer. Use the browser setup below for two computers.

This repository contains the slide viewer and the parish presentation library. Edit the presenter in [live/](live/), the shared renderer and offline viewer in [viewer/](viewer/) and the slides in [presentations/](presentations/), which stores the standardized `presentation/1` Markdown files.

[Project foundations](FOUNDATIONS.md) · [Authoring guide](FORMAT.md) · [First import](IMPORT.md)

Start with the foundations guide to learn how to keep variations independent, how the viewer handles slide breaks and what to check before retiring an original deck.

## Present from two computers

Install Node.js 24 or newer, Bun and uv on the presenter computer. Run these commands from the project root on a trusted private network.

```sh
bun install
bun run build
bun run lan
```

1. Open [the presenter](http://127.0.0.1:5173/) on that computer. Leave the terminal running.
2. On the projector computer, open the **Display** address printed in the terminal for your shared network. Click the black screen once for full screen. On a single computer, use **Open display** and move that window to the projector.
3. Press **/** and type a title or a few words. Use ↑ and ↓ to choose a result and Enter to preview it. A number beside a title counts its versions. Choose a version below the title or click a thumbnail to check a verse.
4. Press **F** to go live. Arrow keys and Space change the projected slide. **B** blacks out the display and returns the controls to preview. Press **F** to show the selection again.
5. Opening another presentation, switching versions or changing themes keeps the last projected page on screen. Press **F** when ready. Open a service before a song to get a return button at the saved position.

Anyone who can reach the LAN port can view the current slide. The full library, notes and controls are available only on the server computer. Use one presenter tab. The server remembers the last projected page in memory. A display that loses its connection holds its page and reconnects automatically. Restarting the server clears the output.

## Run locally

Use `bun run dev` after installing dependencies to get Vite hot reload for the interface. For a local production run, use `bun run build` followed by `bun run start`. Both use [port 5173](http://127.0.0.1:5173/) by default. Set `PORT` to choose another port. Restart after changing [server.ts](server.ts).

All server modes compile Markdown on startup and watch for edits. A successful rebuild refreshes the library in preview mode and leaves the projected page unchanged. If a rebuild fails, the previous library stays available. Check the terminal for the file and error. Rebuild the offline copy separately before taking it to Mass.

## Portable offline viewer

Open [Viewer.html](Viewer.html) in a browser to search and present the library offline. The file embeds all decks and presenter notes. Keep it on the presenter's computer.

Press `/` to search, then Enter to open the first match. Choose a version below the title where available. Press `F` to present, use the arrow keys to navigate, `B` to black out the screen and Escape to return. On a touch screen, tap the left quarter to go back, the upper-right corner to exit or elsewhere to advance. Open a service before switching to a song to get a return button in the library. Positions last until you reload.

The viewer uses manual advance and skips hidden slides during playback. The thumbnail strip lets you inspect hidden slides. The viewer shows extracted text and omits embedded media, original artwork and builds. Review slides with fit warnings before using them in Mass.

After cloning or editing Markdown, build the offline viewer and indexes from the project root with uv and Bun.

```sh
uv run tools/presentations.py build
bun tools/build-viewer.mjs
```

The bundler replaces `Viewer.html` each time.

[Browse editable presentations](dist/INDEX.md) · [Review migration issues](library/REVIEW.md) · [Compare song versions](library/VARIANTS.md)

Edit the Markdown files in `presentations/`. The browse page updates when you build. Start with [All My Days](presentations/song/all-my-days/all-my-days-pptx-25bfef66.md) for named sections or [Mass](presentations/service/mass-key-ab734e1a.md) for a service.

Git tracks the editable Markdown, viewer source, themes, tools and the [migration records](IMPORT.md) in `library/`. The generated `dist/` folder and `Viewer.html` stay local.

The local `originals/` folder holds the PowerPoint and Keynote files, including the source decks from the first import. Git ignores this folder. Keep a separate backup of these files and their embedded media. A fresh clone can build the viewer from the tracked files.

## Archive history

This **Mass Powerpoint Slides** is the repository for all 
Powerpoint slides used in Mass starting *2020-01-19*

Historically, the files were kept in Google Drive (`me@jerieljan.com`)
and were even stored on this same OneDrive account in the distant past,
but all that has been reverted back to this account.

Reasons for doing so:

- OneDrive and Microsoft Office integration
- Files have been deduplicated and reorganized.
- Space is needed in the Google Drive for other documents.

