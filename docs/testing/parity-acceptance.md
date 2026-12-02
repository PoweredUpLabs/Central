# Parity acceptance — Omarchy smoke path

Sprint 59 acceptance checklist for Central on Omarchy (Arch x86_64, Hyprland /
Wayland). Run after installing `central-desktop` from `packaging/arch/`. Mark
each step with the worker notes; use **NOT VERIFIED** when Hyprland or a second
device was unavailable on the agent host.

| # | Step | Status |
|---|---|---|
| 1 | Install package (`makepkg -si` from `packaging/arch/central-desktop-git` or release PKGBUILD) | NOT VERIFIED on real Hyprland (agent host) |
| 2 | Launch `central`; window title is Central; Wayland app id `central` | NOT VERIFIED on real Hyprland |
| 3 | Create vault (12-word phrase shown once) | NOT VERIFIED |
| 4 | Create a Space | NOT VERIFIED |
| 5 | Create a custom type with properties | NOT VERIFIED |
| 6 | Create a page with nested blocks and marks | NOT VERIFIED |
| 7 | Create a query with at least two layouts | NOT VERIFIED |
| 8 | Sync with a second device or self-hosted node | NOT VERIFIED |
| 9 | Restore from recovery phrase on a clean data dir | NOT VERIFIED |
| 10 | Enable local API, complete pairing challenge | NOT VERIFIED |
| 11 | Search (Ctrl+K) finds a title and a body hit | NOT VERIFIED |
| 12 | Import Markdown/CSV and export Markdown or bundle | NOT VERIFIED |
| 13 | `kill -9` the process and reopen the same vault | NOT VERIFIED |

Automated coverage for the same capabilities lives in the workspace Rust suite
(`cargo test --workspace`). This document is the human Omarchy path required by
`SHL.HST.097.202.LNX`.
