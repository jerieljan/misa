# Misa

Misa presents parish services and songs on a separate audience display. Keep presenter notes private and preserve the operator’s place when switching between a service and a song.

## Working in this repository

- Follow the [contributor guide](CONTRIBUTING.md) for licensing, sample content, and library separation. Use Roman Catholic terminology for the default workflow and keep the engine independent of any tradition's texts and service order.
- Follow the [setup guide](README.md) for the browser build and the [desktop guide](native/README.md) for Rust prerequisites. Use Bun for JavaScript dependencies and uv for Python tools.
- Use the [sample library](examples/sample-library/README.md) for development. Pass `--data examples/sample-library` explicitly so local configuration cannot redirect a build to a parish library.
- Keep parish material, local artwork, generated output and portable viewers out of Git. A portable viewer contains presenter notes and hidden slides.

## How it works

- Edit Markdown under the library’s `presentations/` directory. Keep deck and collection section IDs stable. The compiler in [tools/presentations.py](tools/presentations.py) expands section repeats into logical slides.
- A logical slide can fill several displayed pages. Preserve mandatory slide breaks and keep the presenter and audience on the same page. Shared layout and views live in [native/src/](native/src/).
- The browser uses [native/src/web.rs](native/src/web.rs), [web/](web/) and [server.ts](server.ts). The legacy React presenter and portable viewer live in [live/](live/) and [viewer/](viewer/).

## Verifying changes

- Run `mise run check` for the TypeScript check. Run `bun run build` for the browser build.
- After changing sample content or rendering, run `bun run certify --data examples/sample-library --check`. This checks song layouts. Use the sample rehearsal to check service navigation separately.
- Keep launch instructions in the root README and durable design decisions, format rules and review procedures in [docs/](docs/README.md). Keep component-specific commands beside the desktop app and sample library.
