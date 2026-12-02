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
this repository until Joshua publishes them.

## Where data lives

| Kind | Path |
| --- | --- |
| Vault | `$XDG_DATA_HOME/central/vault` (default `~/.local/share/central/vault`) |
| Config | `$XDG_CONFIG_HOME/central` (default `~/.config/central`) |
| State / crash reports | `$XDG_STATE_HOME/central` (default `~/.local/state/central`) |
| Cache | `$XDG_CACHE_HOME/central` (default `~/.cache/central`) |

Override the vault with `CENTRAL_DATA_DIR=/path` or `central --data-dir /path`.
Inspect the resolved paths with `central --print-paths`.

**Do not keep the vault in a cloud-synced folder** (Dropbox, Google Drive, iCloud,
Syncthing of the vault directory, and similar). Concurrent writers and file
lockers corrupt SQLite WAL and Automerge history. Sync through Central itself
once that path lands; until then keep the vault on local disk only.

## Remove

```bash
sudo pacman -Rns central-desktop-git   # or central-desktop / central-desktop-bin
# Optional: delete local data after uninstall
rm -rf ~/.local/share/central ~/.config/central ~/.local/state/central ~/.cache/central
```

## Hyprland window rule

```ini
# Match the Wayland app id / StartupWMClass from central.desktop
windowrulev2 = float, class:^(central)$
# or keep it tiled (Omarchy default) and only tag it:
windowrulev2 = opacity 1.0 override, class:^(central)$
```

Confirm with `hyprctl clients` after launch: `class: central` and `xwayland: 0`.

## Parity acceptance

After install, walk the Omarchy smoke checklist in
[`docs/testing/parity-acceptance.md`](testing/parity-acceptance.md) (create
vault, space, type, page, query layouts, sync, restore, local API, search,
import/export, crash reopen).
