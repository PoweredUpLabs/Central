# Material Design notes (adapted)

> Adapted from upstream grounded-rules Material 3 notes. Only the **framework
> choice** (Material Design 3) and **4dp spacing** habit are treated as
> transferable. Palette ownership is Central’s.

## What applies in Central today

- Central-owned Slint chrome uses Material Design 3–style surfaces and roles via
  `apps/central-shell/ui/design-tokens.slint` (canvas / rail / card / accent tokens).
- Prefer tokens over hardcoded one-off colors in new Slint.
- Do not add MUI, shadcn, Material Web, or a parallel component kit beside Slint.
- **Accent:** user-selectable for settings/pages (`color-accent-primary` default).
- **Basic label palette:** ≥10 colors (`color-label-*` / `color-tag-*-bg/fg`) for
  property tags, cards, Kanban columns, and views.
- **Font family:** not locked. Leave to Figma UI MCP import; roadmap includes an
  in-app font loader / on-the-fly font changer.

## Upstream palette (not applied)

Grounded Rules historically locked a four-color seed palette. Central does **not**
adopt that as product branding. Use `design-tokens.slint` instead.
