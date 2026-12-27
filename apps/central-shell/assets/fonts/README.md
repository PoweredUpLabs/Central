# Vendored UI fonts (`central-shell`)

## Roboto (variable) — default UI

Primary shell UI face (`CentralFonts.ui-family`). See the Roboto section below.

## JetBrains Mono Nerd Font (Regular)

| File | Source |
|------|--------|
| `JetBrainsMonoNerdFont-Regular.ttf` | [Nerd Fonts v3.3.0](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.3.0) — `JetBrainsMono.zip` |

The upstream JetBrains Mono typeface is licensed under the **SIL Open Font License 1.1**. Nerd Fonts adds glyph patches under the same OFL terms for the combined font. See:

- https://github.com/ryanoasis/nerd-fonts/blob/master/LICENSE
- https://scripts.sil.org/OFL

**Attribution:** JetBrains Mono © JetBrains; Nerd Fonts © Ryan McIntyre and contributors.

Slint embeds this file via `import "../assets/fonts/JetBrainsMonoNerdFont-Regular.ttf"` in `ui/central-fonts.slint` (Slint 1.18). UI icons are separate SVGs under `ui/icons/` (Material Symbols Outlined; see `ui/icons/README.md`).

## Inter (variable)

| File | Source |
|------|--------|
| `Inter-VariableFont.ttf` | The copy that ships with Slint 1.18.1 (`i-slint-common`, `sharedfontique/`); upstream is [rsms/inter](https://github.com/rsms/inter) |

Used at weight 600 for the "central" wordmark on the vault entry screens, as in Figma.

**Licence:** SIL Open Font License 1.1. **Attribution:** Copyright 2020 The Inter Project Authors.

## Roboto (variable)

| File | Source |
|------|--------|
| `Roboto-VariableFont.ttf` | [google/fonts, `ofl/roboto`](https://github.com/google/fonts/tree/main/ofl/roboto), `Roboto[wdth,wght].ttf`, downloaded 2026-12-26. SHA-256 `d7598e12c5dbef095ff8272cfc55da0250bd07fbdecbac8a530b9b277872a134` |

Used for titles, text and buttons on the vault entry screens, as in Figma.

**Licence:** SIL Open Font License 1.1. **Attribution:** Copyright 2011 The Roboto Project Authors.
