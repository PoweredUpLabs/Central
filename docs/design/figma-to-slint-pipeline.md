# Figma → Slint GUI pipeline (coding agents)

> **Read this before any Figma MCP or Slint UI work.** Central does not implement
> screens by translating Figma’s default MCP output into `.slint` by hand.

This doc is the actionable companion to the governance chain in
[`Design/design-process/README.md`](../../Design/design-process/README.md),
[`docs/rules/design-system.md`](../rules/design-system.md), and
[`Design/design-process/token-mapping.md`](../../Design/design-process/token-mapping.md).

## Figma files (keys you will use)

| File | Key | Holds |
|------|-----|--------|
| **Central — Team Library** | [`NBPi6LZ9HKe2En69WBqo7N`](https://www.figma.com/design/NBPi6LZ9HKe2En69WBqo7N) | Atoms, variants, `CentralTokens` variables, Dewey index |
| **Central — Screens & Workflows** | [`6VXAVTK9pJc1hTw0nyKvhu`](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu) | **`--- Screens`** (`154:45763`) empty header only; **Drafts** (`4434:4`) for in-review wireframes; numbered pages `1 ∙ Vault Entry` `154:45767`, `2 ∙ Home Page` `264:41266`, `3 ∙ Object & Block Editor` `1100:15042`, `4 ∙ Views` `1112:15041`, `5 ∙ Agents` (approved builds); **`--- Apps`** (`234:17620`) → **Agent Hub** `234:17237`; **`--- Powerline's World`** (`167:17237`) → **References** `154:27755` (archive; `[Replaced]` drafts). **Deleted:** `2 · Staging` `1:2`, `1 · Production` `55:9349`, `· Dev` `158:17242` |

Slint lives under `apps/central-shell/ui/`. Tokens live in one place:
`apps/central-shell/ui/design-tokens.slint` (`CentralTokens`).

---

## Why Figma MCP alone produces bad Slint

Figma’s MCP **`get_design_context`** (and similar design-to-code tools) returns
**web/React reference** output—typically JSX and utility-class styling—not Slint.
If an agent copies that structure into `.slint` without a Slint-native baseline,
you get:

- Wrong layout model (flexbox/CSS ≠ Slint constraints and `layout` properties)
- Hardcoded colors and radii instead of `CentralTokens`
- Generic rectangles instead of Team Library components
- Missing Dewey `accessible-label` codes
- No pixel check against the approved frame

**Do not** treat MCP reference code as the implementation. Use the **three-stage
pipeline** below.

Figma MCP is still valuable in **Stage 2** for reading frames, inspecting structure,
and driving Code Connect—after Stage 1 has real Slint atoms and tokens.

---

## The three-stage pipeline

```text
Stage 1 — tools/figma-to-slint     Real .slint from a frame or component
Stage 2 — Figma MCP + Code Connect   Screens composed from mapped components
Stage 3 — Slint MCP / AI plugin      Headless render vs Figma; catch drift
```

### What is already active in Central vs one-time setup

| Piece | Status on `staging` today | Notes |
|-------|---------------------------|--------|
| `CentralTokens` in `design-tokens.slint` | **Active** | SoT for colors, spacing, radii, layout sizes |
| Figma `CentralTokens` variables (Dark) | **Active** (mirror) | See [`token-mapping.md`](../../Design/design-process/token-mapping.md) |
| Team Library Dewey-coded components in Figma | **Active** | Publish rules: [`AGENTS.md`](../../AGENTS.md) §6–§7 |
| Partial Slint UI + shared entry components | **Active** | e.g. `ui/components/*`; many atoms still missing |
| Design gates, labeling, token mapping docs | **Active** | [`design-gates.md`](../../Design/design-process/design-gates.md) |
| Figma MCP automation rules (batch, confirm) | **Active** | [`AGENTS.md`](../../AGENTS.md) §7 |
| **Stage 1:** bulk export via official Figma → Slint plugin | **Optional** | Only for exporting the whole library with its variables; needs desktop Figma |
| **Stage 1:** all `SHL.ENT.011.*` atoms as `.slint` in `ui/components/` | **In progress** | Do not invent atoms if Figma export pending |
| **Stage 2:** Figma Code Connect ↔ `.slint` mappings | **One-time setup + updates per component** | Team Library file |
| **Stage 3:** Slint MCP (`SLINT_BACKEND=headless`) in agent env | **One-time setup** | See [Slint MCP blog](https://slint.dev/blog/slint-and-AI-MCP) |
| **Stage 3:** Slint AI Plugin in editor | **Optional** | [Slint AI plugin](https://slint.dev/blog/slint-ai-plugin) |
| `tools/figma-to-slint` | **Active** | Agents convert one frame or component; nothing to install |

**Standing rule:** Token and color changes that affect the whole app **wait for Figma
Team Library completion** before syncing into `design-tokens.slint`, unless Powerline
approves a targeted exception. Prefer Figma variables → export → merge into
`CentralTokens` over editing hex values in Slint alone.

---

## Stage 1 — Real Slint from Figma

### One frame or component (agents, the normal way)

[`tools/figma-to-slint`](../../tools/figma-to-slint/README.md) runs the same converter as the
official plugin, without opening Figma.

1. **Session.** Call `create_session` with the file key and reuse its id on every call. In a
   Figma link, `node-id=207-18815` means `207:18815`.
2. **Look.** Call `get_screenshot` on the node. This is the picture to match.
3. **Capture and convert.** One read-only `use_figma` call, then one Node command. The README
   has the steps.
4. **Adapt.** Colours, sizes and type become `CentralTokens`. Use the shared parts in
   `apps/central-shell/ui/components/` before making a new one. If a token differs from the
   Figma variable, say so in the issue; don't write the colour into the screen.
5. **Finish.** Add callbacks, hover, keyboard focus, errors and the approved Dewey code.
6. **Compare** at the frame's size and at 360 × 480 (Stage 3).

### The whole library (official plugin)

**Tool:** [Figma Inspector / Figma → Slint](https://docs.slint.dev/latest/docs/slint/guide/tooling/figma-inspector/)
(runs **inside Figma** on the desktop app).

**Who runs it:** A human (Powerline or designer) or an agent with desktop Figma access.
The plugin does **not** go through Figma MCP.

### Export actions

1. Open the **Team Library** file (`NBPi6LZ9HKe2En69WBqo7N`).
2. Enable **Use Figma Variables** in the plugin.
3. Export either:
   - **Export ZIP** — full component set, token files, assets; or
   - **Copy Slint** — single selection.

### What you should get

| Output | Purpose |
|--------|---------|
| `design-tokens.slint` and/or per-collection `.slint` files | Maps Figma Variable collections/modes to Slint globals |
| `main.slint` + `assets/` + `fonts/README.txt` | Unified library components and variants |

### Agent rules for Stage 1

1. **Never invent atomic components** (buttons, fields, menu rows, dividers) from
   scratch when the Team Library already defines them—or when an export should
   happen first.
2. **Never hardcode palette colors** for chrome that should use variables; wire
   through `CentralTokens` (names must match
   [`token-mapping.md`](../../Design/design-process/token-mapping.md)).
3. Merge exported tokens into **`apps/central-shell/ui/design-tokens.slint`** only
   after checking Figma is authoritative for that change.
4. Place exported atoms under **`apps/central-shell/ui/components/`** (or the path
   the issue names), adapt imports to Central’s module layout, then delete
   duplicate one-off primitives.
5. Carry Dewey codes on interactive elements as **`accessible-label`**, not visible
   text ([`labeling.md`](../../Design/design-process/labeling.md)).

---

## Stage 2 — Figma MCP + Code Connect (screens from mapped atoms)

Once atomic `.slint` components exist, **map** Team Library components to their
Slint files with **Figma Code Connect** in `NBPi6LZ9HKe2En69WBqo7N`.

### Implementing a screen

Target frame: **Screens & Workflows** (`6VXAVTK9pJc1hTw0nyKvhu`). Draft new
screens on **Drafts** (`4434:4`) for Powerline's review. Once approved, place the
canonical frame on the numbered page that matches its Dewey layer (`1 ∙ Vault
Entry` `154:45767`, `2 ∙ Home Page` `264:41266`, `3 ∙ Object & Block Editor`
`1100:15042`, `4 ∙ Views` `1112:15041`, `5 ∙ Agents`); mark the draft **`[Replaced]`**
and move it to **`References`** (`154:27755`) — do not delete. Keep **`--- Screens`**
(`154:45763`) and every other **`---`** header page empty. Add the approved frame
in the same PR as the GUI code ([`design-gates.md`](../../Design/design-process/design-gates.md)
Gate 3). Do **not** build from **`References`** except as archive.

**Workflow:**

1. **Read** the target frame with Figma MCP (`get_design_context`, `get_screenshot`,
   metadata)—for structure and spacing intent, **not** for pasted React.
2. **Resolve** each Team Library instance to an existing `.slint` component via
   Code Connect (or `git grep` the Dewey code / component name under `ui/`).
3. **Compose** the screen from those components and `CentralTokens` only—no ad-hoc
   colored `Rectangle`s for things that are library atoms.
4. **Apply** Central field rules from [`AGENTS.md`](../../AGENTS.md) §7:
   - **Input fields:** placeholder-only (no visible label row); fixed 20px error line
     below; shared Empty/Filled component.
   - **Icon spacing in fields:** ≥12px between icon and text, between adjacent icons,
     and between icon and field edge.
5. **Preserve** Dewey `accessible-label` on every interactive control; sub-actions
   share the code and differ by `accessible-value`.
6. Follow **[Figma automation: batch tool calls](../../AGENTS.md#figma-automation-batch-tool-calls)**
   for any MCP **writes** to Figma (Queue → Wait → Confirm).

### Code Connect maintenance

When you add or rename a `.slint` component that mirrors a Team Library master,
add or update the Code Connect mapping in the same PR when possible, so the next
agent’s MCP session resolves the right file.

---

## Stage 3 — Headless visual verification (Slint MCP & AI plugin)

Before opening a PR, **prove** the Slint matches the Figma frame.

### Slint MCP (agents)

- Set **`SLINT_BACKEND=headless`** for automated render without a display.
- Use Slint MCP to:
  - Load the component or screen under test
  - Inspect the **live element tree** (names, geometry, visibility)
  - **Interact** with controls (focus, click, text input) where the harness allows
  - Capture **headless screenshots** for side-by-side review with Figma
    (`get_screenshot` on the same node)

Reference: [Slint and AI MCP](https://slint.dev/blog/slint-and-AI-MCP).

### Slint AI Plugin (humans / optional)

Useful for iterative edit-and-preview in the IDE; same visual bar as Stage 3.
Reference: [Slint AI plugin](https://slint.dev/blog/slint-ai-plugin).

### What to compare

| Check | Figma source | Slint source |
|-------|----------------|---------------|
| Overall size / padding | Frame + constraints | Element tree bounds |
| Typography scale | Text styles bound to variables | `CentralTokens` font tokens |
| Colors | Variables → `CentralTokens.*` | No stray `#RRGGBB` on chrome |
| Component choice | Library instances | Mapped `.slint` types |
| Dewey | Layer name / annotation | `accessible-label` |

Attach **Figma screenshot + Slint headless screenshot** to the PR when the issue
asks for visual proof (see e.g. GUI atom issues in Pass 2).

---

## Agent checklist (any Figma / Slint GUI task)

### Before coding

- [ ] Read this pipeline, [`design-system.md`](../rules/design-system.md), and the
      issue’s Figma node link.
- [ ] Confirm the Dewey row exists in `docs/taxonomy/dewey.md` (never mint IDs in Slint).
- [ ] Check for an open PR that already touches the same `.slint` or component.
- [ ] Decide: **atom** (Stage 1 export) vs **screen** (Stage 2 composition).
- [ ] If the atom is not in `ui/components/`, convert it from its Team Library node (Stage 1); do not guess.

### During implementation

- [ ] Stage 1: Used `tools/figma-to-slint`, a plugin export or an existing atom; tokens only via `CentralTokens`.
- [ ] Stage 2: MCP used for **inspection**; layout built from mapped components.
- [ ] Input fields and icon spacing follow [`AGENTS.md`](../../AGENTS.md) §7.
- [ ] Every interactive element has correct `accessible-label` (and `accessible-value` if needed).
- [ ] No `std-widgets`, Material, or parallel UI kits.
- [ ] Tests: extend the **one** test per Dewey ID ([`test-tags.md`](../testing/test-tags.md)).

### Before opening the PR

- [ ] Stage 3: Headless Slint screenshot (or `central-shell` test with `SLINT_EMIT_DEBUG_INFO=1`)
      compared to Figma; drift explained or fixed.
- [ ] `cargo fmt --all --check` (and crate tests the issue lists).
- [ ] PR body names Dewey codes touched; GUI codes add staging frame per design gates.
- [ ] CHANGELOG `[Unreleased]` entry if required by [`AGENTS.md`](../../AGENTS.md) §5.

---

## Related docs

| Topic | Doc |
|-------|-----|
| Design gates (Figma ↔ PR same frame) | [`Design/design-process/design-gates.md`](../../Design/design-process/design-gates.md) |
| Figma variables ↔ `CentralTokens` | [`Design/design-process/token-mapping.md`](../../Design/design-process/token-mapping.md) |
| Dewey in Figma and Slint | [`Design/design-process/labeling.md`](../../Design/design-process/labeling.md) |
| Short developer summary | [`docs/developers/README.md`](../developers/README.md) §6 (points here) |
| Figma MCP rate limits / batching | [`AGENTS.md`](../../AGENTS.md) §7 |