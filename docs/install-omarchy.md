# Install Central on Omarchy (Arch Linux)

Central's first Linux target is **Omarchy** (Arch x86_64, Hyprland on Wayland).
The pacman package is `central-desktop`; the launcher command and Wayland app id
are both `central` (decision D9).

## Build and install from staging

```bash
sudo pacman -S --needed base-devel rust git pkgconf \
  fontconfig freetype2 libxkbcommon wayland libglvnd \
  hicolor-icon-theme xdg-desktop-portal
cd packaging/arch/central-desktop-git
makepkg -si
```

To install a tagged release from source instead:

```bash
cd packaging/arch/central-desktop
makepkg -si
```

Or install the prebuilt release tarball (after a GitHub release exists):

```bash
cd packaging/arch/central-desktop-bin
makepkg -si
```

These `PKGBUILD`s are **not** published to the AUR yet. Use `makepkg -si` from
this repository until Joshua publishes them. Once an AUR package exists you may
also install with `yay -S central-desktop` (or `central-desktop-git`).

## Where data lives (XDG)

| Kind | Path |
| --- | --- |
| Vault | `$XDG_DATA_HOME/central/vault` (default `~/.local/share/central/vault`) |
| Config | `$XDG_CONFIG_HOME/central` (default `~/.config/central`) |
| State / crash reports / update notice | `$XDG_STATE_HOME/central` (default `~/.local/state/central`) |
| Cache | `$XDG_CACHE_HOME/central` (default `~/.cache/central`) |

Override the vault with `CENTRAL_DATA_DIR=/path` or `central --data-dir /path`.
Inspect the resolved paths with `central --print-paths`.

**Do not keep the vault in a cloud-synced folder** (Dropbox, Google Drive, iCloud,
Syncthing of the vault directory, and similar). Concurrent writers and file
lockers corrupt SQLite WAL and Automerge history. Sync through Central itself
once that path lands; until then keep the vault on local disk only. This
cloud-sync warning is mandatory for Omarchy installs.

## Appearance: Omarchy theme following

Theme following is **off by default** (decision D12). Turn it on in **Settings →
Appearance** (the Omarchy theme-follow toggle). When enabled, Central reads
`~/.config/omarchy/current/theme/colors.toml` (`mode`, `accent`, `background`,
`foreground`) and maps those colours onto Central token hooks. An invalid or
missing file falls back to Central's dark defaults. Preference is stored under
`~/.config/central/appearance.toml`, never inside the vault.

## Upgrade

Central shows a non-blocking notice when a newer `central-desktop` package (via
pacman) or GitHub release is available. Pacman/yay performs the upgrade; Central
does not write upgrade files into the vault. Data survives through migrations
(S1/S2).

```bash
# git / staging package
cd packaging/arch/central-desktop-git && makepkg -si

# or, once published
sudo pacman -Syu central-desktop
# yay -Syu central-desktop
```

## Hyprland window rule

```ini
# Match the Wayland app id / StartupWMClass from central.desktop
windowrulev2 = float, class:^(central)$
# or keep it tiled (Omarchy default) and only tag it:
windowrulev2 = opacity 1.0 override, class:^(central)$
```

Confirm with `hyprctl clients` after launch: `class: central` and `xwayland: 0`.

## namcap expectations

After `makepkg`, run `namcap` on the package and the PKGBUILD:

```bash
namcap packaging/arch/central-desktop/PKGBUILD
namcap central-desktop-*.pkg.tar.zst
```

Expect:

- depends that cover Wayland / EGL / fontconfig / xdg-desktop-portal (see PKGBUILD)
- no unexpected ELF `NEEDED` gaps for the shipped `central` binary
- licence file installed under `/usr/share/licenses/central-desktop/`

ELF may omit `libwayland` / `libxkbcommon` from `NEEDED` because winit/glutin
dlopen them; they remain listed in `depends` on purpose.

## Parity acceptance

After install, walk the Omarchy smoke checklist in
[`docs/testing/parity-acceptance.md`](testing/parity-acceptance.md) (create
vault, space, type, page, query layouts, sync, restore, local API, search,
import/export, crash reopen).

## Remove

```bash
sudo pacman -Rns central-desktop-git   # or central-desktop / central-desktop-bin
# Optional: delete local data after uninstall
rm -rf ~/.local/share/central ~/.config/central ~/.local/state/central ~/.cache/central
```
