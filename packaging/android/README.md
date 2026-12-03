# Android releases

**Dewey:** platform `AND` · proposed `ENG.OPS.060.104.AND`

**Status:** Stub. Slint's Android backend is not wired into Central yet.

## What goes here

Android packaging files: the Gradle or `cargo-apk` / `xbuild` project, the
`AndroidManifest.xml`, launcher icons and the signing setup (keystore stays out
of git).

## Release files (planned)

| File | What it is |
| --- | --- |
| `central-android-vYY.MM.DDbX.apk` | Sideload build for testing |
| `central-android-vYY.MM.DDbX.aab` | App bundle for the Play Store |

Built files will land in `releases/<stamp>/android/`. File names are proposals
until they are added to `docs/versioning/versioning.md`.

## Next steps

- Enable Slint's `backend-android-activity` for a mobile build of the shell.
- Decide which screens the mobile layout keeps (Dewey `MOB` umbrella).
