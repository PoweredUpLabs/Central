# macOS releases

**Dewey:** platform `MAC` · proposed `ENG.OPS.060.103.MAC`

**Status:** Stub. Nothing builds for macOS yet.

## What goes here

macOS packaging files: the `Info.plist`, the app icon (`.icns`), entitlements,
and the script that wraps `central-shell` into `Central.app` and a `.dmg`.

## Release files (planned)

| File | What it is |
| --- | --- |
| `central-macos-vYY.MM.DDbX.dmg` | Disk image holding `Central.app` (universal: Apple silicon and Intel) |

Built files will land in `releases/<stamp>/macos/`. The file name is a proposal
until it is added to `docs/versioning/versioning.md`.

## Next steps

- Build `central-shell` for `aarch64-apple-darwin` and `x86_64-apple-darwin` and join them with `lipo`.
- Bundle with `cargo-bundle` or a small script, then make the `.dmg`.
- Signing and notarisation need an Apple Developer account.
- A macOS runner in GitHub Actions can build it once Actions is enabled.
