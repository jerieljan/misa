# Misa sample library

Use these examples to rehearse switching between a gathering, recurring responses and separate songs. The service text and Set Out Another Chair were written for this sample. Amazing Grace and Holy, Holy, Holy use traditional public-domain lyrics.

## Try the two services

In the browser or desktop presenter, select **Custom** on a designed slide to see the service designs. Try this sequence in preview.

1. Open [Community Gathering](presentations/service/mass/index.md). Expand **Gathering Program** and select **Celebration**.
2. Click the presentation title and choose [Rehearsal Responses](presentations/service/new-roman-missal/index.md). Under **Opening**, advance from **Greeting** to **Check-in**.
3. Switch back to **Community Gathering** using the title. You should be on **Celebration**. Press `]` to move to **First Reading**.
4. Switch to **Rehearsal Responses** again. It should reopen at **Check-in**. Jump to **Group Practice → Group Refrain** to see a sung response that stays inside the service.
5. Press `/`, search for **Set Out Another Chair** and press Enter. Use **Return to service** to resume **Group Refrain**. Each service remembers its place during the session.

For a closer look at the hierarchy, open [Call and Response](presentations/service/new-roman-missal/sections/preface-dialogue.md). This one section contains three slides separated by `---`. Each slide uses `<!-- box -->` to separate the leader’s prompt from the group’s response. The collection sets the default design to `missal`, the section selects `dialogue`, and each slide supplies its footer.

## Try a theme set

Choose **Sunday** under **Theme sets** (**Set · Sunday** on compact screens) and open **Rehearsal Responses → Call and Response**. The prompt and response occupy separate columns. Switch to **Set Out Another Chair** and check that the song uses Paper. Press **R** to restore the same service slide in Sunday. Compare it with **Dusk** under **Library**. See the [walkthrough](../../docs/THEMES.md#try-a-service-and-a-song) for the expected assignments. [Sunday](themes/sunday/theme.json) inherits [Dusk’s layouts](themes/dusk/theme.json), changes the palette and assigns themes by deck kind. Choosing Paper or Ink directly turns off the set.

## Compare the songs

| Example | What to look for |
| --- | --- |
| [Holy, Holy, Holy](presentations/song/holy-holy-holy/holy-holy-holy.md) | The title and two verses play once in file order. |
| [Set Out Another Chair](presentations/song/at-this-table/at-this-table.md) | The first verse spans two slides. The `order` list plays the same refrain after each verse and once more at the end. This is a fixed repeat. Playback stops at the last slide. |
| [Amazing Grace, classic](presentations/song/amazing-grace/amazing-grace-classic.md) and [short](presentations/song/amazing-grace/amazing-grace-short.md) | Search for **Amazing Grace** and use the title menu to switch between four verses and two. The files share a group. [preferred.json](presentations/song/preferred.json) puts the classic version first. |


## Folder layout

- `presentations/` — Editable Markdown decks and collections (`presentation/1` and `collection/1`).
- `artwork/` — Optional JPEG backgrounds (`church.jpg`, `chapel.jpg`, `products.jpg`, `poster.jpg`) loaded at runtime. Missing files fall back to solid colors and text.
- `library/` — Optional readability review ledgers (`readability-approvals.json`, `readability-holds.json`) created when you certify songs.

## Run with Misa

From the Misa repository root:

```sh
# Start the browser presenter against this library
bun run start -- --data examples/sample-library

# Or share on a local network
bun run lan -- --data examples/sample-library

# Build the portable offline viewer
bun tools/build-viewer.mjs --data examples/sample-library

# Run readability checks on the sample songs
node tools/certify.mjs --data examples/sample-library
```

You can copy this directory into its own repository and point Misa at it with `--data /path/to/your-library` or `MISA_DATA=/path/to/your-library`.
