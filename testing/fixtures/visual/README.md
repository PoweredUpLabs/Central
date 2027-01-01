# Visual regression fixtures (CNTRL-T-030 / DEV.TST.060)

Offline inputs for headless Slint screenshot tests in `central-shell`.

| Path | Role |
|------|------|
| `app/<screen>/<profile>.png` | Approved app renders (pixel regression `060.202`) |
| `figma/<screen>/<profile>.png` | Figma frame exports at scale 1 (desktop/ultrawide) or scale 3 (phone) |
| `figma/<screen>/<profile>.boxes.json` | Dewey-coded layer boxes for strict layout check `060.201` |
| `figma-frames.json` | Node ids and sizes for `scripts/export-figma-visual-fixtures.sh` |

Refresh Figma assets:

```bash
export FIGMA_ACCESS_TOKEN=…   # never commit
scripts/export-figma-visual-fixtures.sh
```

Refresh approved app PNGs after an intentional UI change:

```bash
SLINT_CREATE_SCREENSHOTS=1 cargo test -p central-shell --test eng
```

Reference profiles (locked 2026-12-27): desktop `2560×1440`, ultrawide `3440×1440`, phone `390×844` logical narrow window.