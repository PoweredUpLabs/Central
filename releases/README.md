# Local release batches

This directory holds **local** release output from `scripts/release.sh` (per batch stamp, e.g. `v26.12.11b1/` with `arch/` and `windows/` subfolders). Files here are build artifacts, not source.

- **Tracked in git:** this README and `.gitkeep` so the folder exists after clone.
- **Ignored:** binaries under `releases/` (`.exe`, `.zip`, `.msi`, etc. — see root `.gitignore`).
- **Publishing:** `scripts/release.sh windows` and `scripts/release.sh <stamp>`
  push a GitHub **draft** via `gh` when authenticated; `upload <stamp>` still
  works for split-host. See `docs/releases.md`.