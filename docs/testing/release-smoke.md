# Release smoke test

**Dewey:** `ENG.QAH.050.101.BLD`

Run this checklist on real machines against files downloaded from a candidate
draft release before promoting it to production (`scripts/release.sh promote`).
Always use a **fresh data folder**, never your real vault.

Automated checks run first via `scripts/release.sh verify <stamp>`.

## Windows 11

Run in Windows Sandbox (if the edition has it) or a Windows user account without
Visual Studio installed.

- [ ] 1. Download `Central-<stamp>-INSTALL-win11-x64.exe`, `Central-<stamp>-PORTABLE-win11-x64.zip` and `SHA256SUMS` from the draft; `Get-FileHash` matches `SHA256SUMS` for both.
- [ ] 2. Run the installer. SmartScreen shows (unsigned): click **More info**, then **Run anyway**. No admin (UAC) prompt. Tick **Desktop shortcut** and finish; files land in `%LOCALAPPDATA%\Programs\Central`.
- [ ] 3. Start Central from the Start menu. The Central window opens within 5 s, with the Central icon in the taskbar, no console window and no WebView2 prompt. The desktop shortcut opens it too.
- [ ] 4. In PowerShell, `& "$env:LOCALAPPDATA\Programs\Central\Central.exe" --version` prints `central <app version> (batch <stamp>)`; `--print-paths` shows `%APPDATA%\Central` and `%LOCALAPPDATA%\Central\...`.
- [ ] 5. Create a vault; the 12-word phrase shows once.
- [ ] 6. `Ctrl+N` makes a Note; give it a title and body text.
- [ ] 7. Make a Task, set Status, tick Done (Status becomes Done).
- [ ] 8. Add an object property to Note, link the note to the task; the chip opens the task and the task shows the backlink.
- [ ] 9. Make a Query over Note and Task, filter by Status; editing a task updates the list.
- [ ] 10. Close and reopen from the Start menu (restart): everything from steps 5 to 9 is still there.
- [ ] 11. End the process in Task Manager (kill), reopen: the vault opens with the last edit intact.
- [ ] 12. Start a second Central while one is open: it exits cleanly, and the first window and vault are intact.
- [ ] 13. An import or export opens the native file dialog.
- [ ] 14. At 150% display scaling, text is sharp.
- [ ] 15. If the window is blank or closes at once, retry with `$env:SLINT_BACKEND="winit-software"` and record which backend worked.
- [ ] 16. Unzip the PORTABLE zip; `.\Central.exe --version` prints the same line as step 4. Delete the unzipped folder.
- [ ] 17. Open **Settings > Apps > Installed apps** (Apps & features): Central is listed with the app version. Uninstall it: the Start menu entry, the desktop shortcut and `%LOCALAPPDATA%\Programs\Central` are gone; `%APPDATA%\Central` (the vault) and `%LOCALAPPDATA%\Central` are left untouched.

## Linux (Omarchy, Hyprland on Wayland)

- [ ] 1. `gh release download <stamp> -p 'Central-*-INSTALL-pacman.pkg.tar.zst' -p SHA256SUMS`; `sha256sum -c --ignore-missing SHA256SUMS`.
- [ ] 2. `sudo pacman -U Central-<stamp>-INSTALL-pacman.pkg.tar.zst`; `central --version` and `central --print-paths` print the right version, batch stamp and XDG paths.
- [ ] 3. Start Central from the launcher: window title `Central`, Wayland app id `central` (`hyprctl clients`).
- [ ] 4. Run `central --data-dir "$(mktemp -d)"`, then verify the core flows: create a vault, make a Note, make a Task, add an object property linking Note to Task, make a Query over Note and Task, close and reopen (restart), and kill with `kill -9` then reopen.
- [ ] 5. A second launch focuses the first window (single instance).
- [ ] 6. Extract the PORTABLE tarball and run `central --version`; it prints the same version and batch stamp.
- [ ] 7. `sudo pacman -R central-desktop`; the vault folder is untouched.
- [ ] 8. Optional, for the full Anytype-parity acceptance path: [`parity-acceptance.md`](parity-acceptance.md).
