# Sample Misa Library

This self-contained library uses public-domain hymns and generic service text so you can test or start a new Misa library without parish-specific files.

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
