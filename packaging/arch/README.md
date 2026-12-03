# Arch / Omarchy packages

**Dewey:** platform `LNX` · proposed `ENG.OPS.060.101.LNX`

**Status:** Building. `scripts/release.sh` makes the pacman package, tarball and smoke-test binary into `releases/<stamp>/arch/`.

Decision D9: pacman package `central-desktop`, installed binary and Wayland app id `central`.

| Directory | Package | Use |
| --- | --- | --- |
| `central-desktop/` | source build from a tagged release | `makepkg -si` after a `vYY.MM.DDbX` tag |
| `central-desktop-bin/` | prebuilt release tarball | install without compiling |
| `central-desktop-git/` | builds `staging` | day-to-day Omarchy testing |

Do not publish these to the AUR until Joshua supplies an AUR account (decision D9). Until then install locally with `makepkg -si`.

Built releases (pacman package, tarball, smoke-test binary) go into draft GitHub Releases via `scripts/release.sh`: see [`docs/releases.md`](../../docs/releases.md).

Release-candidate notes for the Omarchy cut: [`RELEASE_CANDIDATE.md`](RELEASE_CANDIDATE.md).

Install steps for Omarchy: [`docs/install-omarchy.md`](../../docs/install-omarchy.md).

The desktop file and icons the package installs come from [`../linux/`](../linux/).
