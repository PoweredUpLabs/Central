# Debian / Ubuntu packaging

**Status:** Building. `scripts/release.sh deb <stamp>` (and the default Linux release flow)
produce `releases/<stamp>/debian/central-<stamp>-amd64.deb`.

## Rationale

Arch/Omarchy builds link against a newer **glibc** than Ubuntu 22.04 LTS ships. The
`.deb` is compiled inside **`ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f`**
(via `podman` or `docker`, or natively in that image in CI) so the binary runs on Debian/Ubuntu
with glibc 2.35.

**Container user:** rootful `docker` often leaves `target/deb-ubuntu2204/` and
`releases/<stamp>/debian/` owned by root on the bind mount. Prefer **podman** (rootless maps
your uid), or pass `docker run --user "$(id -u):$(id -g)"` when your setup supports it.

Cargo uses an isolated tree: `target/deb-ubuntu2204/` (never the host Arch `target/release/`).
Follow RAM limits in [`docs/testing/local-checks.md`](../../docs/testing/local-checks.md):
`CARGO_BUILD_JOBS=2` and `podman|docker run --memory=6g` for the container build.

## Package contents

| Path | Source |
| --- | --- |
| `/usr/bin/central` | `central-shell` release binary (stripped, ubuntu:22.04 build) |
| `/usr/share/applications/central.desktop` | `packaging/linux/central.desktop` |
| `/usr/share/icons/hicolor/scalable/apps/central.svg` | `packaging/linux/icons/central.svg` |
| `/usr/share/icons/hicolor/256x256/apps/central.png` | `packaging/linux/icons/central-256.png` |
| `/usr/share/doc/central-desktop/copyright` | `LICENSE` |

**Package name:** `central-desktop` (same product identity as the Arch pacman package).

## Template

`control.in` is copied into the `.deb` `DEBIAN/control` file at build time. Substitutions:

- `@DEB_VERSION@` — app SemVer from the workspace `Cargo.toml`
- `@FILE_STAMP@` — release batch stamp (e.g. `v26.12.31b1`)
- `@INSTALLED_SIZE@` — installed payload size in kB

**Maintainer:** `Powered Up Labs <powereduplabs@gmail.com>` (`control.in`).

Runtime **Depends** mirror the Arch `central-desktop-bin` runtime libraries (Wayland, EGL,
xkbcommon, glibc ≥ 2.35) plus Ubuntu packages matching `.github/workflows/linux-release.yml`.

`scripts/release.sh verify` inspects `.deb` files with **`dpkg-deb`** when present; install
`dpkg-dev` on the host running verify.

## Install

```bash
sudo dpkg -i central-vYY.MM.DDbX-amd64.deb
sudo apt-get install -f   # if apt reports missing dependencies
central --version
```

Arch / Omarchy remain the primary Linux path (`packaging/arch/`); this `.deb` is for
Debian and Ubuntu users on glibc-based systems.