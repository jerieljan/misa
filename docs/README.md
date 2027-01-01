# Misa documentation

Start with the [sample rehearsal](../examples/sample-library/README.md) to switch between Community Gathering, Rehearsal Responses and a song. The sample library is self-contained.

| Task | Guide |
| --- | --- |
| Run the browser presenter and connect a display | [Project README](../README.md) |
| Build the desktop app or rehearse without a live display | [Desktop guide](../native/README.md) |
| Write slides, repeat a refrain or group service sections | [Presentation format](FORMAT.md) |
| Combine themes for services and songs or check version 2 limits | [Choosing and building themes](THEMES.md) |
| Adjust text for a venue or check a library | [Readability and certification](READABILITY.md) |
| Understand how authored slides become displayed pages | [Project foundations](FOUNDATIONS.md) |

Run commands from the repository root unless a guide specifies another directory. Paths such as `presentations/`, `library/` and `dist/decks/` belong to the selected slide library. Use `--data examples/sample-library` with the presenter or certification command to work with the examples.

## Adapt the authoring skill for your community

The [Compose Misa Slides skill](../.agents/skills/compose-misa-slides/SKILL.md) helps an agent build or review a library. It also works as a checklist for people writing slides by hand.

From the Misa repository root, set `LIBRARY` to your library’s absolute path. Copy the skill once. The last command skips an existing copy so you keep your local changes.

```sh
LIBRARY="/path/to/your-library"
mkdir -p "$LIBRARY/.agents/skills"
test -e "$LIBRARY/.agents/skills/compose-misa-slides" || cp -R .agents/skills/compose-misa-slides "$LIBRARY/.agents/skills/"
```

Edit `references/community.md` inside your copied skill (see the [template](../.agents/skills/compose-misa-slides/references/community.md)). Record your sources, local names, order of service and review process. When remixing for your community, you can also rename the copied folder and update `name:` in its `SKILL.md`, or place the folder in your agent’s skills directory if it differs from `.agents/skills/`. Open the library as your workspace and try a request like this one with your own material.

> Use the compose-misa-slides skill to turn the attached gathering outline into a library. Keep the songs separate, put the two languages on the same slide, and flag missing translations. Build the library and show me the playback order.
