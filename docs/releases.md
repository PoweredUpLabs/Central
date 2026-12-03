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
├── arch/      Arch / Omarchy: pacman package, tarball, smoke-test binary
├── windows/   Windows 11 exe (GitHub Actions only for now)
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

| Platform | File | Use |
| --- | --- | --- |
| Arch / Omarchy | `central-vYY.MM.DDbX-x86_64.pkg.tar.zst` | pacman package (`central-desktop`) |
| Arch / Omarchy | `central-YY.MM.DDbX-x86_64-linux.tar.gz` | Release tarball (`central`, desktop file, icons, LICENSE); what `packaging/arch/central-desktop-bin` installs |
| Arch / Omarchy | `central-linux-vYY.MM.DDbX` | Stripped Linux binary for a quick smoke test |
| Windows | `central-win11-vYY.MM.DDbX.exe` | Windows 11 build (only when built by GitHub Actions) |
| macOS, Android, iOS, Docker, web | none yet | See each platform's README under `packaging/` |
| All | `SHA256SUMS` | Checksums |

The release notes name the exact commit it was built from.

## Cut a release

Pick the stamp first: new calendar day starts at `b1`, each implementation
session is one batch, and a published stamp is never rebuilt.

**On Deandra (Arch / Omarchy)**, from a clean checkout of the commit you want,
pushed to GitHub:

```bash
scripts/release.sh v26.12.03b1
```

It builds `central-shell`, makes the tarball, the smoke-test binary and the
pacman package, writes everything to `releases/v26.12.03b1/<platform>/` (ignored by git),
and creates the draft prerelease with `gh`. Options:

- `--force` replaces the files on an existing **draft** with this build (never a published one).
- `--no-pkg` skips the pacman package on a machine without `makepkg`.
- `--dry-run` builds everything and uploads nothing.

**From GitHub Actions**: Actions → **Central release (draft)** → Run workflow,
pick the branch (usually `staging`) and enter the stamp. It builds the same Linux
files plus the Windows exe and creates the draft. It only runs while Actions is
enabled for the account.

**Arch / Omarchy only, from GitHub Actions**: the **Omarchy (Arch Linux) checks
and release** workflow (`.github/workflows/omarchy.yml`, `ENG.OPS.020.204.BLD`)
builds inside an `archlinux` container with pacman and makepkg, and never waits on
the Windows job. On every push to `staging`, `main` and batch branches, and on PRs
into `staging` or `main`, it runs the workspace tests there. Tests listed in
`.github/omarchy-known-failures.txt` may fail; any other failure fails the check.
To cut an Arch-only draft, either Run workflow with a stamp, or push a stamp tag:

```bash
git tag v26.12.03b1 && git push origin v26.12.03b1
```

It runs the checks first, then `scripts/release.sh build`, `package` and `draft`,
so the draft holds the tarball, the smoke-test binary, the pacman package and
`SHA256SUMS`, without the Windows exe. A tag that belongs to an already published
release (pressing Publish makes one) is skipped, never rebuilt.

**Windows 11 build**: the *Windows 11 Slint Shell Build* workflow
(`.github/workflows/win11-shell.yml`) runs only when a stamp tag (`v*`) is pushed
or when started by hand (Actions → Run workflow). It no longer runs on every push
or PR, because Windows runners use private-repo Actions minutes twice as fast as
Linux. The draft release workflow still builds the Windows exe on its own.

## Test a release

```bash
# download the package from the draft (works for private repos and drafts)
gh release download v26.12.03b1 -p 'central-v*.pkg.tar.zst' -p SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
sudo pacman -U central-v26.12.03b1-x86_64.pkg.tar.zst

central --print-paths
central
```

Quick smoke test without installing:

```bash
gh release download v26.12.03b1 -p 'central-linux-v*'
chmod +x central-linux-v26.12.03b1 && ./central-linux-v26.12.03b1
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
