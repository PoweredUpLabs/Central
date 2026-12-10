# Token mapping

> Figma variables ↔ Slint `CentralTokens` ↔ the planned `tokens.json`.

## Rule

A Figma variable's last path segment **is** the Slint property name.

| Figma variable | Slint | Planned `tokens.json` (W3C DTCG) |
|---|---|---|
| `color/surface/color-bg-canvas` | `CentralTokens.color-bg-canvas` | `color.surface.color-bg-canvas` |
| `spacing/spacing-md` | `CentralTokens.spacing-md` | `spacing.spacing-md` |
| `font/font-body-sm` | `CentralTokens.font-body-sm` | `font.font-body-sm` |

Each Figma variable also carries a WEB code-syntax of `CentralTokens.<name>`,
so Dev Mode shows the Slint name directly.

## What is in Figma

One collection, **CentralTokens**, one mode, **Dark**. Values were copied
from `apps/central-shell/ui/design-tokens.slint` on 2026-12-03.

| Group | Figma path | Count | Slint names |
|---|---|---|---|
| Surfaces | `color/surface/` | 7 | `color-bg-canvas`, `-rail-outer`, `-rail-inner`, `-surface-card`, `-surface-elevated`, `-surface-active`, `-row-zebra` |
| Text | `color/text/` | 3 | `color-text-primary`, `-secondary`, `-muted` |
| Borders | `color/border/` | 3 | `color-border-subtle`, `-strong`, `-focus` |
| Semantic | `color/semantic/` | 10 | `color-accent-primary`, `-secondary`, `-success`, `-warning`, `-pepper-ai`, `color-privacy-private-vault`, `-shared-ucan`, `color-status-conflict-amber`, `-balanced-green`, `-danger-revoke` |
| Labels | `color/label/` | 12 | `color-label-{red, orange, amber, yellow, lime, green, teal, cyan, blue, indigo, violet, pink}` |
| Tags | `color/tag/` | 26 | `color-tag-<color>-bg` / `-fg` for the 12 label colors plus `purple` |
| Spacing | `spacing/` | 7 | `spacing-2xs` … `spacing-2xl` |
| Radius | `radius/` | 6 | `radius-xs` … `radius-xl`, `radius-full` |
| Layout | `layout/` | 5 | `layout-channels-rail-width` (200), `-slim-width` (64), `-space-sidebar-width` (200), `-inspector-drawer-width` (420), `-topbar-height` (44) |
| Font sizes | `font/` | 8 | `font-hero-title`, `-h1`, `-h2`, `-h3`, `-body-md`, `-body-sm`, `-caption`, `-mono` |

That is all 87 token properties in `design-tokens.slint`. The 17 icon
properties in the same file (`extension`, `person`, `search`, …) are not
tokens. They are drawn as `icon/<name>` components on page 3.

## Text styles

`Central/hero-title`, `h1`, `h2`, `h3`, `body-md`, `body-md-medium`, `body-sm`,
`body-sm-medium`, `caption` (Inter) and `Central/mono` (Roboto Mono). Each
style's size is bound to its `font/` variable. `docs/ARCHITECTURE.md` says the
font family is not locked yet, so Inter is a stand-in.

## Accent at runtime

`color-accent-primary` is `in-out` in Slint so Settings can restyle the shell
(`SHL.SET.210.201.DSK`). Figma shows the default blue. A future Figma mode
per accent is possible but not set up.

## When tokens change

Until `tokens.json` exists, `design-tokens.slint` is the value source. Change
it there, then update the Figma variable with the same name, and bump the UI
kit patch version (`docs/versioning/versioning.md` §3). Once `tokens.json`
lands, it becomes the source and both Slint and Figma follow it.
