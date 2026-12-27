# Mass presentations

This repository contains the slide viewer and the parish presentation library. Edit the viewer in [viewer/](viewer/) and the slides in [presentations/](presentations/), which stores the standardized `presentation/1` Markdown files.

[Project foundations](FOUNDATIONS.md) · [Authoring guide](FORMAT.md) · [First import](IMPORT.md)

Start with the foundations guide to learn how to keep variations independent, how the viewer handles slide breaks and what to check before retiring an original deck.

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

