# Contributing to Misa

## Project scope

Misa is Roman Catholic by default. Use Roman Catholic terminology and workflows when documenting the default experience. Keep the presentation engine agnostic by design so each community can supply its own texts, service order, songs, and artwork through a separate library.

Use original, neutral rehearsal text or Roman Catholic examples that meet the licensing rules below in the bundled sample. Keep tradition-specific material from other communities in their own libraries. For development and automated checks, explicitly select [the bundled sample](examples/sample-library/README.md) with `--data examples/sample-library` where supported. Use the deck titles, IDs, slide text, and order in that library when checking behavior. Neutral rehearsal slides demonstrate the software and do not define a liturgical order.

## What can go in Git

Use material you can contribute under the project's terms or material whose public-domain status you can verify. Add copyrighted third-party material only when its license permits public redistribution and is compatible with the project's license and how Misa uses the material. Prefer permissive open-source licenses such as MIT for code.

Record the source, license name, and any required attribution near the material. Include a copy of the license text when possible. If the license requires its text, copyright notices, or other notices to accompany the material, include them. For public-domain works, record the source of the exact edition, translation, or arrangement you used. If you cannot verify the rights for the version you want to add, leave it out of Git.

## Keep song and parish libraries separate

Store working song libraries and parish slide libraries outside the Misa checkout. A sibling directory or a separate private repository works well. This makes it harder to stage or publish the library by accident. Point Misa to it with `--data /path/to/your-library` or follow the [library configuration guide](README.md#use-a-separate-slide-library).

Keep original decks, local artwork, presenter notes from real services, and generated library output with that library. A generated `Viewer.html` contains the library's presenter notes and hidden slides. Before committing, review the staged files with `git diff --cached --name-only` and check the staged changes for any library content or generated output.
