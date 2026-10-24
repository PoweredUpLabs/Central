# Design gates (Round 1 / Round 2)

> Adapted from `SubTerraCo/grounded-rules` `CI_OPS_CONSTITUTION.md` §5 and
> the conflict-audit habit in `Docs/DESIGN_RECORDS/`.

## When required

`/NF` (new feature), `/NB` (bug group), and `/RD` (redesign) work that changes
cross-crate contracts, Space visibility, UCAN grants, Pack marketplace shape,
or NFC auth should run:

1. **Round 1 — Conflict audit**  
   List conflicts with root `ARCHITECTURE.md`, existing crates, and prior
   design records. Cite evidence (paths, tests, prior commits).

2. **Round 2 — Lock**  
   Record locked decisions in a short design note under
   `docs/design-process/records/` (create when the first record lands) or in the
   PR body for smaller items. Prefer AskQuestion for multi-option locks when
   available; otherwise list Need More Context / Open discussion / OTHER.

## Do not

- Invent Central product policy that Grounded Rules never stated and
  `ARCHITECTURE.md` does not already authorize.
- Force SubTerraCo Node/Tauri/PWA topology into this monorepo to “satisfy” an
  old design record — file it under Conflicts instead.
