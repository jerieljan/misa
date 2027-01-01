# Choosing and building themes

A **theme** gives a deck its appearance. A **set** lets you choose different themes for different kinds of decks in one step. The operator can switch sets without editing any presentation.

## Try a service and a song

Open **Rehearsal Responses** in the [sample library](../examples/sample-library/README.md). Choose **Sunday** under **Theme sets**. On a narrow screen, choose **Set · Sunday**.

| What you open | What you see | Why |
| --- | --- | --- |
| Rehearsal Responses → Call and Response | Sunday, with the prompt beside the response | The service uses the set’s own appearance. It inherits the two-column layout from Dusk. |
| Group Refrain in the same service | Sunday | The refrain is part of the service deck. |
| Set Out Another Chair from the library | Paper | The song is a separate deck with `kind: song`. |
| Return to service with **R** | Sunday, back at Group Refrain | The presenter restores the service and resolves the set again. |
| Community Notices | Ink | The set assigns Ink to announcement decks. |

On a wide screen, move the pointer over a name or press **↑** or **↓** to preview the current slide. The check mark identifies the operator’s selection. The highlighted row below the preview shows which rule applies to this deck. Click a name or press **Enter** to choose it. **Esc** closes the preview without changing the presentation. **Follow** sends an applied change to the audience immediately.

On compact screens the menu stays short. When the set selects a different theme, the button shows the set above the active theme. The button describes the presenter’s preview. Check the audience pane to see what is actually on screen during Freeze.

## Combine existing themes

Suppose you already have a library theme called Midnight. For Midnight at Mass, Paper for songs and Ink everywhere else, save this as `themes/parish/theme.json` beside the library’s `presentations/` directory.

```json
{
  "format": "theme/2",
  "name": "Parish",
  "extends": "ink",
  "set": {
    "service": "library:midnight",
    "song": "paper"
  }
}
```

Here, `extends` supplies the set’s own appearance. A deck without an assignment uses that appearance. Extending Ink gives the set a solid black background and Ink’s text layout. To use the exact built-in Ink gradient for announcements, add `"announcement": "ink"` inside `set`.

The `service` key on the left means a service deck. The value `"service"` on the right selects **Custom**, which uses authored slide designs and falls back to Ink. A missing theme produces a compiler warning and the set uses its own appearance for that deck kind.

The sample [Sunday manifest](../examples/sample-library/themes/sunday/theme.json) takes another approach. It extends [Dusk](../examples/sample-library/themes/dusk/theme.json), changes two colors and leaves services unassigned. Choose this pattern for a seasonal variation that reuses layouts. Use a direct assignment when you want the original theme’s slide cues as well as its appearance.

## What version 2 can do

| Goal | Available today | Limit |
| --- | --- | --- |
| Keep English and Filipino Mass decks visually consistent | Assign one theme to `service`. Check each translation separately. | Sets match the deck’s `kind`. Language, deck ID, section, date and individual slides cannot select a theme. |
| Give a response or reading a different composition | Map its design to a template or 1–8 non-overlapping text regions. Place each source box separately. | Regions work on automatic non-song slides. They cannot split one box into several regions. A separate heading or mismatched box count restores ordinary layout. |
| Change the song layout | Choose a bundled font and a text rectangle. The presenter fits phrases using the readability preset. | Song lyrics cannot use the service templates or custom regions. Fixed placements retain Inter. |
| Reuse a visual identity | Extend Paper, Ink or one local parent. Override colors, font, surface, text area or individual designs. | A library parent may extend Paper or Ink. Multiple library ancestors, inherited routes and inherited slide cues are unsupported. |
| Add artwork or a special title | Use the title or list template with `portrait.jpg`. Add a slide cue keyed by the effective theme ID. | Arbitrary image layers, video, animation, custom font files and scripts are unsupported. Transitions belong to the operator. |
| Keep a poster or black pause intact | Misa preserves these slides across themes. | A library layout cannot replace `poster`, `black` or `products`. |

For exact fields, rectangle limits, image sizes and examples, see the [theme format](FORMAT.md#library-themes). The desktop and Rune browser presenters share this format. The legacy React presenter and portable viewer have separate theme systems.

## Check a change before Mass

1. Rebuild and reload using the [launch instructions](../README.md#themes). Check compiler warnings for an ignored manifest, missing target or portrait.
2. Preview the longest reading and response in each language. Check the actual typeface, page turn, footer and contrast over artwork.
3. Open a standalone song, return to the service and check the audience pane. Try a black pause and a slide without a matching design.
4. Run the [song audit](READABILITY.md). Color changes preserve matching layout approvals. A new layout needs a review even if the words have already been approved.
