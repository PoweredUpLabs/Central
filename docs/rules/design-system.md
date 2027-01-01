# Central design system

Central builds its own component library in Figma and Slint. Shell UI SVGs use
**Material Symbols Outlined** (icon font glyphs, Apache-2.0). **Revoked
2026-12-12 by Joshua Paroline:** those symbols are allowed. That is separate from
**Material 3 / Material You** (MUI, Material Web, Slint `material-*` styles): Central
does not adopt M3 as a component kit.

## Where things come from

- **Figma is the design source.** Components, icons and tokens are designed in
  Central's own Figma design system file. Figma MCP automation rules:
  [agent guide §7 — Figma automation: batch tool calls](agent-guide.md#figma-automation-batch-tool-calls).
- **Slint is the implementation.** Each Figma component becomes a Slint
  component in `apps/central-shell/ui`, styled only through `CentralTokens`
  (`apps/central-shell/ui/design-tokens.slint`). Agents: use the
  [Figma → Slint pipeline](../design/figma-to-slint-pipeline.md); do not paste
  Figma MCP React/Tailwind reference into `.slint`.
- **The WebAssembly web app reuses the same Slint components.** Desktop and web
  share one component library and one token set, so there is no second kit.

## What applies in Central today

- Central-owned Slint chrome uses Central surfaces and roles via
  `apps/central-shell/ui/design-tokens.slint` (canvas / rail / card / accent tokens).
- Prefer tokens over hardcoded one-off colors in new Slint.
- Do not add MUI, shadcn, Material Web, Slint `std-widgets`, or any other
  parallel component kit beside Central's own components.
- **Spacing:** 4px grid (`spacing-2xs` … `spacing-2xl`).
- **Accent:** user-selectable for settings/pages (`color-accent-primary` default).
- **Basic label palette:** ≥10 colors (`color-label-*` / `color-tag-*-bg/fg`) for
  property tags, cards, Kanban columns, and views.
- **Font family:** not locked. Leave to Figma UI MCP import; roadmap includes an
  in-app font loader / on-the-fly font changer.
- **Icons:** Shell UI SVGs live in `apps/central-shell/ui/icons` (Material
  Symbols Outlined; see that folder's README). Figma `icon/<name>` components
  remain the long-term design source when exported.

## Upstream palette (not applied)

Grounded Rules historically locked a four-color seed palette. Central does **not**
adopt that as product branding. Use `design-tokens.slint` instead.
