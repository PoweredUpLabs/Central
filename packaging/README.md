# Packaging and release folders

One folder per platform Central ships on. Each folder holds that platform's
packaging files (or a stub README until it has some), and every release keeps
its built files in a folder of the same name under `releases/<stamp>/`
(see [`docs/releases.md`](../docs/releases.md)).

| Folder | Platform | Dewey platform | Proposed Dewey code | Ships as | Status |
| --- | --- | --- | --- | --- | --- |
| [`arch/`](arch/) | Arch Linux / Omarchy | `LNX` | `ENG.OPS.060.101.LNX` | pacman package `central-desktop`, tarball, smoke-test binary | **Building** (`scripts/release.sh`) |
| [`windows/`](windows/) | Windows 11 | `WIN` | `ENG.OPS.060.102.WIN` | `central-win11-vYY.MM.DDbX.exe`; installer later | **CI only** (Actions workflow) |
| [`macos/`](macos/) | macOS | `MAC` | `ENG.OPS.060.103.MAC` | `Central.app` in a `.dmg` | Stub |
| [`android/`](android/) | Android | `AND` | `ENG.OPS.060.104.AND` | `.apk` for testing, `.aab` for the Play Store | Stub |
| [`ios/`](ios/) | iOS / iPadOS | `IOS` | `ENG.OPS.060.105.IOS` | `.ipa` through TestFlight | Stub |
| [`docker/`](docker/) | Docker / NAS | `SVR` | `ENG.OPS.060.106.SVR` | `central-node` container image | Image builds from the root `Dockerfile`; not released yet |
| [`web/`](web/) | Web app | `WEB` | `ENG.OPS.060.107.WEB` | Axum + Askama server, optional Slint Wasm islands | Stub |

[`linux/`](linux/) is not a release target. It holds the desktop file and icons
that every Linux package (today the Arch one) copies in.

The Dewey codes are proposals under Dewey v4 (`docs/taxonomy/dewey-draft.md`):
layer `ENG`, module `OPS` (DevOps & Docs), a new section `060` for release
packaging, and the platform code from `docs/taxonomy/v4-platforms.yaml`. They are
not in `docs/roadmap.md` yet, so they stay 📋 until a review adds them with a test.

## Adding a platform build

1. Put the packaging files in the platform's folder and update its README status.
2. Teach `scripts/release.sh` (or `.github/workflows/linux-release.yml`) to write
   the built files to `releases/<stamp>/<folder>/`.
3. Add the file names to `docs/releases.md` and `docs/versioning/versioning.md`.
