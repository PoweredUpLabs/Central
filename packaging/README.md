# Packaging and release folders

One folder per platform Central ships on. Each folder holds that platform's
packaging files (or a stub README until it has some), and every release keeps
its built files in a folder of the same name under `releases/<stamp>/`
(see [`docs/releases.md`](../docs/releases.md)).

| Folder | Platform | Dewey platform | Dewey code | Ships as | Status |
| --- | --- | --- | --- | --- | --- |
| [`arch/`](arch/) | Arch Linux / Omarchy | `LNX` | `DEV.OPS.020.203.BLD` | pacman package `central-desktop`, tarball, smoke-test binary | **Building** (`scripts/release.sh`) |
| [`debian/`](debian/) | Debian / Ubuntu | `LNX` | `DEV.OPS.020.203.BLD` | `central-<stamp>-amd64.deb` (`central-desktop`, ubuntu:22.04 glibc) | **Building** (`scripts/release.sh deb`) |
| [`windows/`](windows/) | Windows 11 | `WIN` | `DEV.OPS.100.101.BLD`, `DEV.OPS.100.102.BLD` | `Central-<stamp>-INSTALL-win11-x64.exe` (NSIS), `PORTABLE` zip, `SMOKE` exe | **Installer and zip built locally** (`scripts/release.sh windows`) |
| [`macos/`](macos/) | macOS | `MAC` | — (future) | `Central.app` in a `.dmg` | Stub |
| [`android/`](android/) | Android | `AND` | — (future) | `.apk` for testing, `.aab` for the Play Store | Stub |
| [`ios/`](ios/) | iOS / iPadOS | `IOS` | — (future) | `.ipa` through TestFlight | Stub |
| [`docker/`](docker/) | Docker / NAS | `SVR` | — (future) | `central-node` container image | Image builds from the root `Dockerfile`; not released yet |
| [`web/`](web/) | Web app | `WEB` | — (future) | Axum + Askama server, optional Slint Wasm islands | Stub |

[`linux/`](linux/) is not a release target. It holds the desktop file and icons
that every Linux package (Arch pacman and Debian `.deb`) copies in.

Release packaging codes live in layer `ENG`, module `OPS` (DevOps & Docs), with
platform `BLD` per `docs/taxonomy/dewey.md` §3.2 (`DEV.OPS.100.101.BLD`
for local Windows release builds, `DEV.OPS.100.102.BLD` for the NSIS installer,
`DEV.OPS.100.201.BLD` for production promotion, and `DEV.TST.050.101.BLD` for
the per-OS release smoke test).

## Adding a platform build

1. Put the packaging files in the platform's folder and update its README status.
2. Teach `scripts/release.sh` (or `.github/workflows/linux-release.yml`) to write
   the built files to `releases/<stamp>/<folder>/`.
3. Add the file names to `docs/releases.md` and `docs/versioning/versioning.md`.
