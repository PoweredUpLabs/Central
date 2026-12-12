# Central design system

Central builds its own component library and icon set in Figma and Slint.
**Revoked 2026-12-12 by Joshua Paroline:** Material Design / Material Symbols
are allowed in the UI (shell icons use Material Symbols Outlined). Central still
does not adopt Material 3 / Material You as a full third-party component kit.

## Where things come from

- **Figma is the design source.** Components, icons and tokens are designed in
  Central's own Figma design system file. Figma MCP automation rules:
  [`AGENTS.md` §7 — Figma automation: batch tool calls](../../AGENTS.md#figma-automation-batch-tool-calls).
- **Slint is the implementation.** Each Figma component becomes a Slint
  component in `apps/central-shell/ui`, styled only through `CentralTokens`
  (`apps/central-shell/ui/design-tokens.slint`).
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
