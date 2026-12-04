# Design gates

> Every UI change walks these gates in order. Each gate names what it needs
> and where the evidence lives. Adapted from the upstream grounded-rules
> design-gate and conflict-audit habits.

## Gate 0 — The Dewey row exists

- The feature has a row in `docs/taxonomy/dewey-draft.md` (and the roadmap or
  sprint plan, if it is scheduled).
- No row, no design. Add the row first, through the taxonomy process. A Figma
  frame or Slint control never mints its own ID.
- Work that needs an ID nobody has assigned yet is drawn as `UNCODED · <what it is>`
  and listed in [`findings.md`](findings.md) under open questions.

## Gate 1 — Conflict audit (Round 1)

Required for `/NF` (new feature), `/NB` (bug group) and `/RD` (redesign) work
that changes cross-crate contracts, Space visibility, UCAN grants, Pack
marketplace shape or NFC auth. Recommended for any new screen.

- List conflicts with `docs/ARCHITECTURE.md`, existing crates, prior design
  records and the current Figma Production frames.
- Cite evidence: paths, tests, prior commits, Figma node links.
- Where GitHub and Figma disagree, GitHub wins. Log the difference in
  [`findings.md`](findings.md).

## Gate 2 — Lock (Round 2)

- Record locked decisions in `Design/design-process/records/` (create the folder
  with the first record) or, for small items, in the PR body.
- Prefer AskQuestion for multi-option locks when available; otherwise list
  Need More Context / Open discussion / OTHER.

## Gate 3 — Figma Staging

- Duplicate the screen or component onto **page 2 Dev / Staging** of the
  [Figma file](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu) and
  change it there.
- Use kit components from page 3 and bind every color, gap, padding and radius
  to a `CentralTokens` variable ([`token-mapping.md`](token-mapping.md)).
- Label it the [`labeling.md`](labeling.md) way: Dewey ID as the layer name
  plus a `Dewey` annotation, never as visible text.

## Gate 4 — Promote to Production

When the change is accepted (`docs/versioning/versioning.md` §4):

1. Update the page 3 component, bump the UI kit semver and add a row to
   `docs/versioning/ui-kit-changelog.md`.
2. Replace the page 1 Production frame only if the layout changed.
3. Update [`screen-inventory.md`](screen-inventory.md) if a screen was added,
   renamed or re-coded.

## Gate 5 — Slint handoff

- Build the Slint part from the Production frame. Token names in Figma are
  the Slint property names, so `color/surface/color-bg-canvas` becomes
  `CentralTokens.color-bg-canvas`.
- Put the frame's or layer's Dewey ID in `accessible-label` on the interactive
  element (`docs/testing/test-tags.md`). Visible text stays human.
- The Figma kit and Slint kit stay on the same semver.

## Gate 6 — Test and review

- A Rust test finds the control by its `accessible-label` and passes.
- Review signs off. Only then does the Dewey row leave the roadmap. A kit bump
  alone never changes a Dewey status.

## Do not

- Invent Central product policy that Grounded Rules never stated and
  `docs/ARCHITECTURE.md` does not already authorize.
- Invent a Dewey ID, or use the old shorthand `LLL.MMM.PPP` or the superseded
  two-letter codes in new work.
- Put a Dewey ID in visible UI copy.
- Force Node/Tauri/PWA topology into this monorepo to "satisfy" an old upstream
  design record — file it under Conflicts instead.
