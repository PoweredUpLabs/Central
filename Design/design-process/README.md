# Design process

> How a Central screen goes from the governance docs, to Figma, to Slint, to a
> passing test, with one Dewey v4 ID following it the whole way.

## Source of truth, in order

1. **GitHub docs** win. `docs/ARCHITECTURE.md`, `docs/taxonomy/dewey.md`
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

Laid out the way [`../../docs/versioning/versioning.md`](../../docs/versioning/versioning.md) §4 asks (restructured 2026-12-26):

| Page | Node | Holds |
|------|------|-------|
| **`--- Screens`** | `154:45763` | **Canonical active screen & wireframe builds** — one frame or layer per GUI code; add yours in the same PR as the code |
| `1 ∙ Vault Entry` | `154:45767` | Vault login, setup, unlock, settings vault flows |
| `2 ∙ Home Page` | `264:41266` | Dashboards, Command Center, space home |
| `3 ∙ Object & Block Editor` | `1100:15042` | Object editor, block chrome, right side rail screens |
| `4 ∙ Views` | `1112:15041` | Table, Kanban, gallery, graph, and other view sets |
| **`--- Apps`** | `234:17620` | In-app product surfaces |
| `Agent Hub` | `234:17237` | Agent Hub (`AGT.*`) screens |
| **`--- Powerline's World`** | `167:17237` | Owner reference section |
| **`References`** | `154:27755` | **Archive only** (formerly `3 · Development`; merged Production frames) — do not build new screens |
| *Deleted* **`2 · Staging`** | `1:2` | Gone from file |
| *Deleted* **`1 · Production`** / Archive · 1 · Production (merged) | `55:9349` | Gone from file |
| *Deleted* **`· Dev`** | `158:17242` | Gone from file |

Reusable GUI atoms and shell parts come from the **Central — Team Library** file
(<https://www.figma.com/design/NBPi6LZ9HKe2En69WBqo7N>), the source of truth
for components. Screens use library instances and do not define their own.
[`design-gates.md`](design-gates.md) Gates 3 and 4 give the same-PR rule on
**`--- Screens`** and the **`References`** archive boundary.

Look and feel: Anytype's dark, quiet, object-first style. The two older Figma
files (`Central — v4 Dewey Wireframes` and `Central — Anytype / Sovereign OS
Design System`) are references for architecture and codes only, not for the
look.

## Files in this folder

| File | What it is |
|------|------------|
| [`docs/design/figma-to-slint-pipeline.md`](../../docs/design/figma-to-slint-pipeline.md) | **Agent pipeline:** Figma → Slint plugin, MCP + Code Connect, headless verify |
| [`design-gates.md`](design-gates.md) | The gates a change passes, from Dewey row to Slint test |
| [`labeling.md`](labeling.md) | How a Dewey ID is attached in Figma and in Slint |
| [`screen-inventory.md`](screen-inventory.md) | Every Figma screen and flow, with its ID and a link |
| [`token-mapping.md`](token-mapping.md) | Figma variables ↔ `CentralTokens` ↔ the planned `tokens.json` |
| [`findings.md`](findings.md) | Differences between GitHub and Figma, and open questions |
| `records/` | Locked design decisions (create with the first record) |
