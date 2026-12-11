# Design process

> How a Central screen goes from the governance docs, to Figma, to Slint, to a
> passing test, with one Dewey v4 ID following it the whole way.

## Source of truth, in order

1. **GitHub docs** win. `docs/ARCHITECTURE.md`, `docs/taxonomy/dewey-index.md`
   (Dewey v4, LOCKED), `docs/roadmap.md`, `docs/sprint-plan.md`,
   `docs/testing/test-tags.md` and `docs/versioning/*`.
2. **Figma** follows the docs. When Figma and GitHub disagree, fix Figma and
   log the difference in [`findings.md`](findings.md).
3. **Slint** follows the accepted Figma frame and carries the same Dewey ID in
   `accessible-label`.

Nobody invents a Dewey ID in Figma or Slint. A screen or control that needs an
ID it does not have is named `UNCODED · …` and goes to the open questions in
[`findings.md`](findings.md) until the registry gets a row.

## The Figma file

**Central — Screens & Workflows (Dewey v4)**
<https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu>

Laid out the way [`../../docs/versioning/versioning.md`](../../docs/versioning/versioning.md) §4 asks:

| Page | Holds |
|------|-------|
| 1 — Production | 39 GUI screens in 9 sections, plus a `10 · Workflows` section with 12 flow boards |
| 2 — Dev / Staging | Empty. Duplicate a screen or component here to try a change |
| 3 — Components | Icons, the UI kit (kit `0.1.0`) and the four shell parts |

Look and feel: Anytype's dark, quiet, object-first style. The two older Figma
files (`Central — v4 Dewey Wireframes` and `Central — Anytype / Sovereign OS
Design System`) are references for architecture and codes only, not for the
look.

## Files in this folder

| File | What it is |
|------|------------|
| [`design-gates.md`](design-gates.md) | The gates a change passes, from Dewey row to Slint test |
| [`labeling.md`](labeling.md) | How a Dewey ID is attached in Figma and in Slint |
| [`screen-inventory.md`](screen-inventory.md) | Every Figma screen and flow, with its ID and a link |
| [`token-mapping.md`](token-mapping.md) | Figma variables ↔ `CentralTokens` ↔ the planned `tokens.json` |
| [`findings.md`](findings.md) | Differences between GitHub and Figma, and open questions |
| `records/` | Locked design decisions (create with the first record) |
