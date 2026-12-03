# Windows releases

**Dewey:** platform `WIN` · proposed `ENG.OPS.060.102.WIN`

**Status:** CI only. The Actions workflow builds a plain exe; there is no installer yet.

## What goes here

Windows packaging files: the installer definition (MSIX or an Inno Setup / WiX
script), the app manifest and icon (`.ico`), and signing notes.

## Release files

| File | What it is | Status |
| --- | --- | --- |
| `central-win11-vYY.MM.DDbX.exe` | Release build of `central-shell`, renamed (versioning.md) | Built by `.github/workflows/linux-release.yml` |
| Installer (`.msix` or `setup.exe`) | Start-menu install with icon and uninstall | Not started |

Built files land in `releases/<stamp>/windows/`.

## Next steps

- Pick the installer format (MSIX or Inno Setup).
- Add an `.ico` made from `packaging/linux/icons/central.svg`.
- Decide on code signing before the first public release.
