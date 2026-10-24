# Material Design notes (adapted)

> Adapted from `SubTerraCo/grounded-rules` `.cursor/rules/material-3.mdc` and
> `Docs/DESIGN_RECORDS/GV-0003-material-3.md`. Only the **framework choice**
> (Material Design 3) and **4dp spacing** habit are treated as transferable.
> Palette ownership is **not** blindly copied.

## What applies in Central today

- Central-owned Slint chrome uses Material Design 3–style surfaces and roles via
  `apps/central-shell/ui/design-tokens.slint` (canvas / rail / card / accent tokens).
- Prefer tokens over hardcoded one-off colors in new Slint.
- Do not add MUI, shadcn, Material Web, or a parallel component kit beside Slint.

## Needs decision (not adapted as policy)

Grounded Rules locks a SubTerra four-color seed palette:

| Role (GR) | Hex |
|-----------|-----|
| Purple | `#400080` |
| Pink | `#ED1CAD` |
| Light blue | `#1CEDC5` |
| Teal | `#008080` |

Central’s live shell tokens currently center on Material 3 dark surfaces and
blue / emerald / gold / rose accents (see `design-tokens.slint`). Whether to
**replace**, **supplement**, or **keep Central’s palette** is listed in the
ingest report under **Needs decision** — do not invent a merge here.

Font families locked in Grounded Rules (Roboto / Roboto Flex, PI-004) are also
**not** applied until the user confirms they fit Central’s Slint / brand rules.
