# Omarchy release candidate notes (sprint 58)

Package name: `central-desktop`  
Binary / Wayland app id: `central`  
Branch / plan slug: `cursor/s58-omarchy-rc`

## What this RC covers

- Optional Omarchy theme following (off by default; Settings → Appearance).
- Non-blocking update notice (pacman or GitHub releases); upgrade via pacman/yay.
- Vault fixture under `testing/fixtures/vaults/<tag>/` opened with `check_integrity`.
- Performance budget tests for 10k objects, 10k-row paging, and 2k-block typing.
- Install doc aligned with these PKGBUILDs (`docs/install-omarchy.md`).

## Versioned package dirs

| Directory | Role |
| --- | --- |
| `central-desktop/` | Tagged source RC (`pkgver` mirrors `vYY.MM.DDbX` without the leading `v`) |
| `central-desktop-bin/` | Prebuilt tarball RC |
| `central-desktop-git/` | Builds `staging` for day-to-day Omarchy testing |

Bump `pkgver` / `sha256sums` together when cutting a stamped RC. Do not publish to
the AUR until Joshua supplies an account (decision D9).

## Install smoke

```bash
cd packaging/arch/central-desktop-git
makepkg -si
central --version
central --print-paths
namcap PKGBUILD
```
