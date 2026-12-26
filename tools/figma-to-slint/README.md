# Figma to Slint

Turns one Figma frame into Slint, with exact sizes, colours, fonts, pictures and icons.
No plugin has to be opened in Figma, and nothing has to be installed: it needs only Node and the Figma connector.
The conversion is Slint's own, from its [Figma to Slint plugin](https://docs.slint.dev/latest/docs/slint/guide/tooling/figma-inspector/), pinned to one commit (see `LICENSE`).

## Steps

1. **Capture.** Put the frame's node id in the first line of `capture.js`. Send the file as `code` in one `use_figma` call on the Figma file. It only reads.
2. **Save** the answer, unchanged, as `<screen>.capture.json` outside the repo.
3. **Convert:**

   ```
   node tools/figma-to-slint/figma-to-slint.mjs <screen>.capture.json <output folder>
   ```

   The folder gets `main.slint` and `assets/`. Don't commit it.
4. **Adapt** it into the screen's own `.slint` file:
   - Copy sizes, spacing, fonts and texts from `main.slint`. Don't guess them from a picture.
   - Replace each colour with its `CentralTokens` name, and repeated parts with the shared ones in `ui/components/`.
   - Replace fixed positions with layouts that hold at the smallest window, 360 × 480.
   - Add what a picture can't hold: callbacks, hover, focus, errors and the approved Dewey code.
5. **Compare.** Draw the page at the frame's size, put it beside the Figma picture and fix what differs. Add both pictures to the pull request.

## Good to know

- `STROKES_IN_LAYOUT_APPROXIMATED`, `FONT_VARIATIONS_APPROXIMATED` and, on text, `NODE_PLACEHOLDER` are normal warnings. The text is still written.
- A font that isn't in `apps/central-shell/assets/fonts/` is quietly replaced by another one, so the page won't match.
- One call can return only so much. For a big screen, capture its sections one at a time.
- Without the connector, Powerline can run Slint's [plugin](https://www.figma.com/community/plugin/1474418299182276871/figma-to-slint) in Figma: select the frame, then **Export ZIP**.

## Updating the converter

`figma-to-slint.ts` is our small wrapper. Put it beside `src/` from Slint's `tools/figma-inspector`, then bundle it with esbuild (`--bundle --minify --format=esm --platform=node`). Update the commit in `LICENSE`.
