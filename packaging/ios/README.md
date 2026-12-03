# iOS releases

**Dewey:** platform `IOS` · proposed `ENG.OPS.060.105.IOS`

**Status:** Stub. Nothing builds for iOS yet.

## What goes here

iOS packaging files: the Xcode project or generator config, `Info.plist`, app
icons, entitlements and provisioning notes (certificates stay out of git).

## Release files (planned)

| File | What it is |
| --- | --- |
| `central-ios-vYY.MM.DDbX.ipa` | Build uploaded to TestFlight |

Built files will land in `releases/<stamp>/ios/`. The file name is a proposal
until it is added to `docs/versioning/versioning.md`.

## Next steps

- Build for `aarch64-apple-ios` with Slint's iOS support.
- Needs a Mac (or a macOS Actions runner) and an Apple Developer account.
