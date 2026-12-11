# Desktop shell window sizing (`SHL.HST.020.001.DSK`)

Central’s main window is [`CentralShell`](../../apps/central-shell/ui/shell.slint). It must stay
fully resizable on every desktop platform we ship: native edge/corner drags, maximize,
fullscreen (work area), and OS snap layouts, with continuous elastic reflow inside the shell.

## Shipping platforms

| Platform | Dewey | Notes |
| --- | --- | --- |
| Windows 11 | `SHL.HST.020.001.DSK` | winit / Slint Win32 backend |
| Arch Linux / Omarchy desktop | `SHL.HST.020.001.DSK` | Wayland or X11 via winit |
| Dev/staging Linux desktop | same | Same contract as shipping Linux |

## Contract

1. **Minimum size** — `min-width: 360px`, `min-height: 480px` on `CentralShell` in Slint.
2. **No maximum size** — do not set `preferred-width` / `preferred-height` on the `Window`; on
   Windows those values become winit **max inner size** and block maximize and drag-resize
   (`CNTRL-B-007`).
3. **Initial size** — `CentralTokens.shell-default-width` / `shell-default-height` (1680×920
   logical px today). The desktop binary applies this once at startup via
   [`apply_shell_initial_window_size`](../../apps/central-shell/src/shell_window.rs) **before**
   `show` / `run`.
4. **Elastic root** — the shell tree uses `width: 100%` / `height: 100%` at the root so content
   reflows while the native window changes size.
5. **Rust** — do not mark the winit window non-resizable or call `set_size` on user-driven
   resize paths; only set the initial size (and test harness sizes).

## Future platforms (stubs until the desktop shell ships there)

| Platform | When added |
| --- | --- |
| macOS (`MAC`) | Set initial size from the same tokens; respect native traffic lights and safe areas. |
| Android / iOS (`AND` / `IOS`) | Full-screen or safe-area insets; min size may differ; still no artificial max from Slint `preferred-*`. |
| Web (`WEB`) | Viewport-filling Slint Wasm island; browser controls outer dimensions. |

## Tests

- [`shl_hst_020_001`](../../apps/central-shell/tests/suite/shl_hst_020_001.rs) — mobile nav and
  desktop elastic growth past the default 1680×920 hint.
- [`shl_hst_070_003`](../../apps/central-shell/tests/suite/shl_hst_070_003.rs) — layout holds at
  tile sizes from min through ultra-wide.

## Manual check (CNTRL-B-007)

See issue #159 master manual plan: Windows 11 maximize, snap, border drag, ultra-wide; Linux WM
snap and no regression vs staging.