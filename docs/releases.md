# Central releases

Every Central build you want to test lives in one place: the repository's
**GitHub Releases** page (`PoweredUpLabs/Central` → Releases). Each release is
named by its release / batch stamp from [`versioning/versioning.md`](versioning/versioning.md),
for example `v26.12.03b1`.

Releases start as **draft prereleases**. A draft is only visible to people with
write access and has no git tag yet. Pressing **Publish** on a draft creates the
tag `vYY.MM.DDbX` on the commit the draft points at. Publishing is always a
person's choice; the script and the workflow never do it.

## What a release holds

Releases are grouped by platform. Each platform has a packaging folder in the
repository ([`packaging/README.md`](../packaging/README.md)) and a folder of the
same name in the local build output:

```text
releases/vYY.MM.DDbX/
├── arch/      Arch / Omarchy (pacman package, portable tarball, smoke binary)
├── debian/    Debian / Ubuntu (.deb, built on ubuntu:22.04 for glibc 2.35)
├── windows/   Windows 11 (NSIS installer, portable zip, smoke exe)
├── macos/     not built yet
├── android/   not built yet
├── ios/       not built yet
├── docker/    not built yet
├── web/       not built yet
├── COMMIT     commit the build came from
├── NOTES.md   release notes
└── SHA256SUMS checksums for every uploaded file
```

A platform folder without a build holds `NOT_BUILT.txt` pointing at its
packaging README. GitHub Releases keep a flat list of files, so the folders only
exist locally; the release notes list the files under the same platforms.

| File (local `arch/` and GitHub draft assets) | Use |
| --- | --- |
| **`Central-vYY.MM.DDbX-INSTALL-pacman.pkg.tar.zst`** | **Central** — pacman package `central-desktop` (normal install) |
| **`Central-vYY.MM.DDbX-PORTABLE-tarball.tar.gz`** | Same build — portable tarball |
| **`Central-vYY.MM.DDbX-SMOKE-binary`** | Same build — `central` binary only, no install |

| File (local `debian/` and GitHub draft assets) | Use |
| --- | --- |
| **`central-vYY.MM.DDbX-amd64.deb`** | **Central** — Debian/Ubuntu package `central-desktop` (normal install on glibc distros; compiled on ubuntu:22.04) |

Legacy names (`central-v…pkg.tar.zst`, `central-…-linux.tar.gz`, `central-linux-v…`) are no longer written. After `scripts/release.sh` runs, read `releases/<stamp>/arch/WHAT-YOU-ARE-INSTALLING.txt` for product name, **app version**, batch stamp, and pacman package name.

| Platform | File | Use |
| --- | --- | --- |
| Windows 11 | **`Central-vYY.MM.DDbX-INSTALL-win11-x64.exe`** | **INSTALL** — per-user NSIS installer (main download; Start menu, optional desktop shortcut, Apps & features uninstall; leaves vault untouched) |
| Windows 11 | **`Central-vYY.MM.DDbX-PORTABLE-win11-x64.zip`** | **PORTABLE** zip (`Central/Central.exe`, `LICENSE`, `README.txt`) |
| Windows 11 | **`Central-vYY.MM.DDbX-SMOKE-win11-x64.exe`** | **SMOKE** exe — standalone `Central.exe` for `verify` and quick checks |
| macOS, Android, iOS, Docker, web | none yet | See each platform's README under `packaging/` |
| All | `SHA256SUMS` | Checksums for every file on the release |

With `--with-ai`, `scripts/release.sh` also produces `-ai` PORTABLE and SMOKE files for Linux and Windows (no `-ai` pacman package and no `-ai` Windows installer).

The release notes name the exact commit it was built from.

## Cut a release

Pick the stamp first: new calendar day starts at `b1`, each implementation
session is one batch, and a published stamp is never rebuilt.

**On a single Linux host (Deandra, Arch / Omarchy)**, from a clean checkout of
the commit you want, pushed to GitHub:

```bash
scripts/release.sh v26.12.11b1
```

It builds `central-shell` for Linux, packages the pacman archive and the Debian/Ubuntu
`.deb` (via ubuntu:22.04 when the host is Arch), cross-compiles
and packages the Windows 11 installer, zip and smoke exe (via `cargo-xwin` and
`makensis`), runs `scripts/release.sh verify`, writes everything to
`releases/v26.12.11b1/<platform>/` (ignored by git), and creates the draft
prerelease with `gh`. Options:

- `--no-windows` skips the Windows step (use this for the split-host flow below).
- `--no-pkg` skips the pacman package on a machine without `makepkg`.
- `--no-deb` skips the `.deb` step (needs `podman` or `docker` on Arch to build in ubuntu:22.04).
- `--with-ai` also builds `-ai` PORTABLE and SMOKE files for Linux and Windows.
- `--force` replaces the files on an existing **draft** with this build (never a published one).
- `--dry-run` builds, packages and runs `verify`, uploading nothing.
- `--no-upload` builds and verifies locally but does not create or update the GitHub draft.

Draft upload needs the [GitHub CLI](https://cli.github.com/) (`gh`) on your PATH and an
account that can write releases on this repository:

```bash
gh auth login
gh auth status
```

If `gh` is missing or `gh auth status` fails, the script finishes the build and prints a
short message instead of failing. Pass `--no-upload` when you want that skip on purpose.

**Split-host flow (Linux + native Windows 11):**

1. On the Linux host (Deandra), cut the Linux draft:
   ```bash
   scripts/release.sh v26.12.11b1 --no-windows
   ```
2. On the Windows 11 host (in Git Bash, checked out at the exact same commit):
   ```bash
   scripts/release.sh windows v26.12.11b1
   scripts/release.sh verify  v26.12.11b1
   ```
   After `windows`, the script uploads the Windows artifacts to the existing Linux
   draft when `gh auth status` succeeds (same rules as above). Use `--no-upload` on
   `windows` if you need the old manual flow, then run `scripts/release.sh upload
   v26.12.11b1` yourself after `verify`. `upload` refuses if the draft's target
   commit does not equal local `HEAD`; otherwise it merges the Windows files and
   rewrites `SHA256SUMS` and `NOTES.md` over every file on the draft.

**Verify and promote:**

- `scripts/release.sh verify <stamp>` runs automated checks on the staged files
  (`SHA256SUMS`, Linux `--version`/`--print-paths`/`ldd`/`file`, Windows PE
  headers/imports/icon, NSIS installer contents and `Central.exe` hash match,
  and portable zip layout).
- `scripts/release.sh promote v0.1.0 --build-stamp vYY.MM.DDbN` downloads the
  smoke-tested batch, checks `SHA256SUMS` and that the batch's smoke binary
  prints `central 0.1.0 (batch vYY.MM.DDbN)`, copies every file byte-for-byte
  under `Central-v0.1.0-...` (never rebuilding), and creates a non-prerelease
  draft tagged `v0.1.0+build.vYY.MM.DDbN`.

**GitHub Actions is deprecated (2026-12-31)** for tests and releases (no minutes
left on the plan). The four testing and release workflows under
`.github/workflows/` are disabled in GitHub settings and are `workflow_dispatch`
only; none runs on pushes, tags or PRs. Only the website's `pages-build-deployment`
stays enabled. Releases are cut locally with `scripts/release.sh` on Deandra
(Arch package and the `.deb` in an Ubuntu 22.04 container) and Cara (Windows 11,
Git Bash), or with Windows cross-built on Deandra using `cargo-xwin`. Use one
cargo job per machine at a time with `CARGO_BUILD_JOBS=2`, and follow the other
RAM rules in [`testing/local-checks.md`](testing/local-checks.md).

## Test a release

Run the full Windows 11 and Linux smoke checklists in
[`testing/release-smoke.md`](testing/release-smoke.md).

Quick Linux install check:

```bash
# download the package from the draft (works for private repos and drafts)
gh release download v26.12.08b1 -p 'Central-*-INSTALL-pacman.pkg.tar.zst' -p SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
sudo pacman -U Central-v26.12.08b1-INSTALL-pacman.pkg.tar.zst

central --print-paths
central
```

Quick smoke test without installing:

```bash
gh release download v26.12.08b1 -p 'Central-*-SMOKE-binary'
chmod +x Central-v26.12.08b1-SMOKE-binary && ./Central-v26.12.08b1-SMOKE-binary
```

Remove it again with `sudo pacman -R central-desktop`. Your vault under
`~/.local/share/central` is not touched by installing or removing.

## After publishing

When a release is published, bump `pkgver` and `sha256sums` in
`packaging/arch/central-desktop` and `central-desktop-bin` to match
(`sha256sum` of the tarball is in `SHA256SUMS`), as
[`packaging/arch/RELEASE_CANDIDATE.md`](../packaging/arch/RELEASE_CANDIDATE.md) says.
While the repository is private, `makepkg` on the `-bin` PKGBUILD cannot download
the tarball by itself; use the `gh release download` steps above instead.

## Production release checklist (0.1.0)

1. Every issue marked "Blocks 0.1.0" is closed and #159's manual tests are ticked.
2. A PR bumps the workspace `version` to `0.1.0` (`Cargo.toml`, `Cargo.lock`) and moves `CHANGELOG.md` `[Unreleased]` to `[0.1.0]`; merged to `staging` and pushed.
3. On a clean checkout of that commit, the local checks in [`testing/local-checks.md`](testing/local-checks.md) print `no new failures`.
4. Cut a candidate batch: `scripts/release.sh vYY.MM.DDbN` on one Linux host, or the split-host flow above. Add `--with-ai` if the AI plugin is included.
5. Run [`testing/release-smoke.md`](testing/release-smoke.md) on Windows 11 and on Omarchy with files downloaded from that draft. Paste the ticked checklist into the draft's notes under "Smoke test".
6. Anything fails: fix on `staging`, cut the next batch, repeat from step 3.
7. Run `scripts/release.sh promote v0.1.0 --build-stamp vYY.MM.DDbN`.
8. The owner reads the production draft and presses **Publish** (creates tag `v0.1.0+build.vYY.MM.DDbN`).
9. After publishing: bump the workspace version to the next planned one, update `packaging/arch/*` per [`packaging/arch/RELEASE_CANDIDATE.md`](../packaging/arch/RELEASE_CANDIDATE.md), close #159, and fast-forward `main` to the 0.1.0 commit.
