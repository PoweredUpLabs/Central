# Visual regression vs Figma (ENG.QAH.060 / CNTRL-T-030)

Headless Slint software-renderer screenshots at fixed window sizes. Tests live in `apps/central-shell/tests/eng.rs` (one case per process).

## Run

```bash
SLINT_EMIT_DEBUG_INFO=1 cargo test -p central-shell --test eng
```

Strict Figma 1px layout (`ENG.QAH.060.201`) is **off** until screens match reference frames:

```bash
CENTRAL_VISUAL_LAYOUT_CHECK=1 cargo test -p central-shell --test eng -- eng_qah_060_201
```

## Update approved PNGs

```bash
SLINT_CREATE_SCREENSHOTS=1 cargo test -p central-shell --test eng
# or
CENTRAL_VISUAL_UPDATE=1 cargo test -p central-shell --test eng
```

Fixtures: `testing/fixtures/visual/app/`. A failing pixel test writes a `.diff.png` beside the reference.

## Figma export

```bash
export FIGMA_ACCESS_TOKEN=…
scripts/export-figma-visual-fixtures.sh
```

Configure frame node ids in `testing/fixtures/visual/figma-frames.json`.

## Profiles (locked 2026-12-27)

| Profile | Window size |
|---------|-------------|
| Desktop | 2560×1440 |
| Ultrawide | 3440×1440 |
| Phone | 390×844 logical narrow desktop |

UI font: bundled **Roboto**; code font: **JetBrains Mono NF**.