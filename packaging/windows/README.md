# Windows releases

**Dewey:** `SHL.HST.030.001.WIN`, `SHL.HST.030.002.WIN`, `ENG.OPS.100.101.BLD`, `ENG.OPS.100.102.BLD`

**Status:** installer and zip built locally via `scripts/release.sh windows <stamp>`.

## What goes here

- `central.ico` — multi-size icon (16 to 256 px) made from `packaging/linux/icons/central.svg`, embedded in `Central.exe` and used by the installer and uninstaller.
- `central.rc` — Win32 icon and `VERSIONINFO` resource compiled by `apps/central-shell/build.rs` via `embed-resource` when the target OS is Windows.
- `central.nsi` — per-user NSIS installer script (`RequestExecutionLevel user`, installs to `%LOCALAPPDATA%\Programs\Central`, Start menu entry, optional desktop shortcut off by default, `HKCU` uninstall entry with app version; uninstall leaves `%APPDATA%\Central` and `%LOCALAPPDATA%\Central` untouched).
- `README.txt.in` — template stamped with app version and batch into `README.txt` for both the installer and the portable zip (includes SmartScreen steps and vault paths).

## Release files

Built files land in `releases/<stamp>/windows/`:

| File | What it is |
| --- | --- |
| `Central-<stamp>-INSTALL-win11-x64.exe` | **INSTALL** — per-user NSIS installer (main download; Start menu, optional desktop shortcut, Apps & features uninstall) |
| `Central-<stamp>-PORTABLE-win11-x64.zip` | **PORTABLE** — zip containing `Central/Central.exe`, `Central/LICENSE`, `Central/README.txt` |
| `Central-<stamp>-SMOKE-win11-x64.exe` | **SMOKE** — standalone `Central.exe` for `scripts/release.sh verify` and quick checks |

With `--with-ai` (once the AI feature is enabled), `scripts/release.sh` also emits `-ai` PORTABLE and SMOKE files (no `-ai` installer).

`Central.exe` is built for `x86_64-pc-windows-msvc` with a statically linked C runtime (`.cargo/config.toml`: `+crt-static`), so it requires no Visual C++ Redistributable and no WebView2.

## Host requirements

### Native build on Windows 11 (reference path)

Run `scripts/release.sh windows <stamp>` from **Git Bash**:

- Visual Studio 2022 Build Tools with the **Desktop development with C++** workload (MSVC linker and Windows SDK).
- `rustup` (uses the toolchain pinned in `rust-toolchain.toml` with target `x86_64-pc-windows-msvc`).
- Git for Windows (provides Git Bash) and `gh` (GitHub CLI, authenticated with
  `gh auth login`). `scripts/release.sh windows <stamp>` uploads to a **draft**
  GitHub Release after a successful build unless you pass `--dry-run` or
  `--no-upload`.
- NSIS (`makensis`) and 7-Zip (`7z`, used by `verify`):
  ```powershell
  winget install NSIS.NSIS 7zip.7zip
  ```
- `bsdtar` is already built into Windows 10/11 as `C:\Windows\System32\tar.exe`.
- CMake / NASM only if an enabled optional C dependency (such as `aws-lc-sys`) requires them.

### Cross-compile from Linux (Arch / Omarchy)

Run `scripts/release.sh <stamp>` or `scripts/release.sh windows <stamp>`:

- `cargo install cargo-xwin --locked`
- `rustup target add x86_64-pc-windows-msvc`
- `sudo pacman -S clang lld llvm nsis 7zip` (plus `libarchive` for `bsdtar`, already on Arch)
- On first run, `cargo-xwin` downloads the Microsoft CRT and Windows SDK under Microsoft's license (the script never auto-accepts it).

## Follow-ups

- Code signing (Authenticode) to remove the SmartScreen warning on first run.
- Single-instance lock on Windows (tracked in #159).
