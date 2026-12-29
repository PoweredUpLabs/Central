# Findings: GitHub ↔ Figma

> What the 2026-12-03 design pass found. GitHub wins every difference; Figma
> was changed to match where it could be. Items under "Open questions" need a
> decision before they can be drawn or coded.

## Differences between GitHub and Figma (or inside GitHub)

1. **`tokens.json` does not exist.** `docs/ARCHITECTURE.md` (Public web section)
   says the canonical tokens live in `tokens.json` (W3C DTCG) and a `build.rs`
   step emits `design-tokens.slint` and `tokens.css`. Neither the file nor the
   codegen step is in the repo. Figma copies `design-tokens.slint` for now
   ([`token-mapping.md`](token-mapping.md)).
2. **`design-tokens.slint` names a Figma file as its source of truth.** Its
   header points to `TM96mhCuhdP5nIbdWvMNKg` (the Anytype / Sovereign OS design
   system). That contradicts `docs/ARCHITECTURE.md`, and Powerline has said that
   file is a reference for architecture only, not for the look. The header
   should point to `tokens.json` once it exists.
3. **The old wireframe file uses a short code form.** Frames in
   `Central — v4 Dewey Wireframes` are named like `SHL.TOP.DSK`
   (`LLL.MMM.PPP`). `dewey.md` requires all five parts. The new file uses
   full IDs only.
4. **IDs can't be visible text in product UI.** `docs/testing/test-tags.md`
   keeps Dewey IDs out of visible copy, so in Figma they are layer names and
   `Dewey` annotations, never text on the screen. Only the Workflows boards,
   which are team documentation, show IDs as text ([`labeling.md`](labeling.md)).
5. **Flows location (superseded 2026-12-26).** The 2026-12-03 pass put workflows on
   old page 1 Production. Active builds now use **`--- Screens`** (`154:45763`);
   flow boards stay with their related screens. **`References`** (`154:27755`, under
   **`--- Powerline's World`**) is archive-only. Deleted Figma pages: Staging (`1:2`),
   Production (`55:9349`), `· Dev` (`158:17242`).
6. **27 IDs in use are missing from the LOCKED registry.** These appear in
   `docs/roadmap.md`, `docs/sprint-plan.md` and the Slint / Rust code, but not
   in `docs/taxonomy/dewey.md`:
   `CVS.BLK.130.101`, `150.101`, `160.101`, `400.201`, `410.001`;
   `CVS.QRY.250.101`, `250.103`, `260.201`, `260.202`, `270.101`, `270.202`;
   `CVS.SCM.210.203`, `230.101`, `400.101`, `400.102`, `410.101`, `410.201`, `410.202`;
   `CVS.SHR.220.201`, `410.401`; `SHL.DOK.240.101`, `410.203`;
   `SHL.ENT.040.203`; `SHL.SET.220.202`, `230.201`, `240.101`; `CVS.QRY.210.101.DSK` (was `SHL.SPC.260.101`)
   (all `.DSK`). Figma uses them because the repo does; the registry should get
   rows for them.
7. **The two-letter registries are superseded.** `area-codes.yaml`,
   `app-registry.yaml`, `platform-codes.yaml` and `dewey.md` in
   `docs/taxonomy/` describe the older `CT.PP.AA…` scheme. Nothing in Figma
   uses them.
8. **The templates still use the old scheme.**
   `docs/templates/feature-registry.md` lists IDs like `CT.DT.UI.001.001`, and
   `docs/templates/new-feature-skill.md` tells people to reserve
   `CT.PP.AA.SSS.FFF`. Both should move to Dewey v4.
9. **The old wireframes' `Icon/settings` is a tune (sliders) glyph.** The new
   file uses a gear for Settings and keeps `icon/tune` for filters.
10. **The purple tag reads as pink.** `color-tag-purple-fg` is `#E22EA6`
    (magenta), next to `color-tag-pink-fg`. Worth a look when the label
    palette is reviewed.
11. **Font family is a stand-in.** `docs/ARCHITECTURE.md` says the font is not
    locked. Figma uses Inter and Roboto Mono until it is.

## Open questions

1. **Settings has no frame or entry code.** Answered 2026-12-03: Powerline
   left the code to Claude. Vault screens use `SHL.SET.010`–`060`, the
   Settings window is `SHL.SET.070` with one `FFF` per page, and the lock
   dialogs are `SHL.SET.410` (see `dewey.md` and section 11 of
   `screen-inventory.md`). Still open: the password lock has no feature row.
   The vault key length is settled: 12 words (Powerline, 2026-12-03).
2. **Empty states have no IDs.** The v4 SSS 900 band has no rows yet, so empty
   states (for example "No joined hubs" in the rail) are uncoded.
3. **Mobile beyond the bottom bar.** Only `SHL.ENT.020.001.MOB` exists. The
   mobile header and content area are drawn but uncoded.
4. **Not drawn yet:** the Matrix view, mind-map view and range timeline, and
   the PLG setup screens. Say which codes they should use, or add rows, and
   they can be drawn.
5. **Central agent's color.** `color-accent-agent-ai` (`#A855F7`) exists in Slint.
   The screens use `color-accent-secondary` for Central agent's spark icon. Should
   everything Central agent-related switch to `color-accent-agent-ai`?
6. **Topbar regions.** The Set-view screens tag their "New" button with
   `SHL.TOP.130.201.DSK`, the same ID as the topbar's New button. Is that one
   control, or does the Set view need its own ID?
