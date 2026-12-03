#!/usr/bin/env bash
# Build a Central release and put it in a DRAFT GitHub Release.
#
# Names follow docs/versioning/versioning.md ("Build artifacts and release labels").
# How-to: docs/releases.md.
#
#   scripts/release.sh v26.12.03b1            # build + package + draft (Arch / Omarchy)
#   scripts/release.sh v26.12.03b1 --force    # replace the assets of an existing DRAFT
#   scripts/release.sh v26.12.03b1 --no-pkg   # skip the pacman package (no makepkg here)
#   scripts/release.sh v26.12.03b1 --dry-run  # build and package, upload nothing
#
# Single steps (used by .github/workflows/linux-release.yml):
#   scripts/release.sh build   v26.12.03b1
#   scripts/release.sh package v26.12.03b1
#   scripts/release.sh draft   v26.12.03b1 [--force]
#
# This script only ever creates or updates DRAFT prereleases. It never publishes a
# release and never pushes a tag: GitHub creates the tag when you press Publish.
# A published stamp is never rebuilt (versioning.md: one stamp, one build).

set -euo pipefail

usage() {
  sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-2}"
}

die() { echo "release: $*" >&2; exit 1; }
note() { echo "release: $*" >&2; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

STEP=all
case "${1:-}" in
  build|package|draft) STEP="$1"; shift ;;
  -h|--help|"") usage 0 ;;
esac

STAMP="${1:-}"; shift || true
FORCE=0; NO_PKG=0; DRY_RUN=0
for arg in "$@"; do
  case "$arg" in
    --force) FORCE=1 ;;
    --no-pkg) NO_PKG=1 ;;
    --dry-run) DRY_RUN=1 ;;
    -h|--help) usage 0 ;;
    *) die "unknown option: $arg" ;;
  esac
done

# Release / batch stamp: vYY.MM.DD or vYY.MM.DDbX (versioning.md §1).
[[ "$STAMP" =~ ^v[0-9]{2}\.(0[1-9]|1[0-2])\.(0[1-9]|[12][0-9]|3[01])(b[1-9][0-9]*)?$ ]] \
  || die "stamp must look like v26.12.03 or v26.12.03b1 (got '${STAMP}')"

VER="${STAMP#v}"                                   # 26.12.03b1 (pacman pkgver, tarball)
OUT="releases/${STAMP}"                            # local output; ignored by git

# One folder per platform under $OUT, matching packaging/<platform>/ (packaging/README.md).
# GitHub Releases hold a flat list of files, so the folders are local only; the
# release notes group the files by the same platforms.
PLATFORMS=(arch windows macos android ios docker web)
ARCH_OUT="$OUT/arch"                               # Arch / Omarchy: tarball, binary, pacman package
WIN_OUT="$OUT/windows"                             # Windows 11 exe (CI only for now)
TARBALL_DIR="central-${VER}-x86_64-linux"
TARBALL="${TARBALL_DIR}.tar.gz"                    # central-YY.MM.DDbX-x86_64-linux.tar.gz
BINARY="central-linux-${STAMP}"                    # central-linux-vYY.MM.DDbX
PKG="central-${STAMP}-x86_64.pkg.tar.zst"          # central-vYY.MM.DDbX-x86_64.pkg.tar.zst
WINEXE="central-win11-${STAMP}.exe"                # central-win11-vYY.MM.DDbX.exe (CI only)
TARGET="${RELEASE_TARGET:-${GITHUB_SHA:-$(git rev-parse HEAD)}}"

today_stamp="$(TZ="${RELEASE_TZ:-America/Denver}" date +%y.%m.%d)"
if [[ "$VER" != "${today_stamp}"* ]]; then
  note "warning: ${STAMP} is not today's date (${today_stamp}); batches reset to b1 each new day"
fi

step_build() {
  if [[ -z "${GITHUB_ACTIONS:-}" ]]; then
    git diff --quiet && git diff --cached --quiet \
      || die "working tree has uncommitted changes; commit or stash them so the build matches ${TARGET:0:7}"
  fi
  note "building central-shell (release) at ${TARGET:0:7}"
  cargo build --release --locked -p central-shell

  rm -rf "$OUT"
  mkdir -p "$ARCH_OUT/${TARBALL_DIR}/icons"
  install -m755 target/release/central-shell "$ARCH_OUT/${TARBALL_DIR}/central"
  strip "$ARCH_OUT/${TARBALL_DIR}/central"
  install -m644 packaging/linux/central.desktop "$ARCH_OUT/${TARBALL_DIR}/central.desktop"
  install -m644 packaging/linux/icons/central.svg "$ARCH_OUT/${TARBALL_DIR}/icons/central.svg"
  install -m644 packaging/linux/icons/central-256.png "$ARCH_OUT/${TARBALL_DIR}/icons/central-256.png"
  install -m644 LICENSE "$ARCH_OUT/${TARBALL_DIR}/LICENSE"
  tar -C "$ARCH_OUT" --owner=0 --group=0 -czf "$ARCH_OUT/${TARBALL}" "${TARBALL_DIR}"
  install -m755 "$ARCH_OUT/${TARBALL_DIR}/central" "$ARCH_OUT/${BINARY}"
  rm -rf "${ARCH_OUT:?}/${TARBALL_DIR}"
  echo "$TARGET" > "$OUT/COMMIT"
  make_platform_dirs
  note "built $ARCH_OUT/${TARBALL} and $ARCH_OUT/${BINARY}"
}

# Every platform gets its folder, even before it has a build, so a release always
# has the same layout. A folder with no build holds NOT_BUILT.txt saying where its
# packaging lives; the note goes away once real files are in the folder.
make_platform_dirs() {
  local p dir
  for p in "${PLATFORMS[@]}"; do
    dir="$OUT/$p"
    mkdir -p "$dir"
    if find "$dir" -mindepth 1 -maxdepth 1 ! -name NOT_BUILT.txt | grep -q .; then
      rm -f "$dir/NOT_BUILT.txt"
    else
      echo "No ${p} build in ${STAMP} yet. Packaging: packaging/${p}/README.md" > "$dir/NOT_BUILT.txt"
    fi
  done
}

# Pacman package built from the release tarball with packaging/arch/central-desktop-bin,
# renamed to the published name. Package name inside is `central-desktop` (decision D9).
step_package() {
  [[ -f "$ARCH_OUT/${TARBALL}" ]] || die "missing $ARCH_OUT/${TARBALL}; run the build step first"
  command -v makepkg >/dev/null || die "makepkg not found; run on Arch/Omarchy or pass --no-pkg"

  local work sum built
  work="$(mktemp -d)"
  cp packaging/arch/central-desktop-bin/PKGBUILD "$work/PKGBUILD"
  cp "$ARCH_OUT/${TARBALL}" "$work/"
  sum="$(sha256sum "$ARCH_OUT/${TARBALL}" | cut -d' ' -f1)"
  sed -i \
    -e "s/^pkgname=.*/pkgname=central-desktop/" \
    -e "s/^pkgver=.*/pkgver=${VER}/" \
    -e "s/^pkgrel=.*/pkgrel=1/" \
    -e "s/^provides=.*/provides=('central')/" \
    -e "s/^conflicts=.*/conflicts=('central' 'central-desktop-bin' 'central-desktop-git')/" \
    -e "s|^source=.*|source=(\"${TARBALL}\")|" \
    -e "s/^sha256sums=.*/sha256sums=('${sum}')/" \
    "$work/PKGBUILD"
  (cd "$work" && PKGDEST="$work/out" makepkg -f --nodeps --noconfirm >&2)
  built="$(ls "$work"/out/central-desktop-"${VER}"-1-x86_64.pkg.tar.zst)"
  cp "$built" "$ARCH_OUT/${PKG}"
  rm -rf "$work"
  make_platform_dirs
  note "packaged $ARCH_OUT/${PKG}"
}

# Release files, each from its platform folder. Add a platform's files here when it builds.
assets() {
  local f
  for f in "$ARCH_OUT/$TARBALL" "$ARCH_OUT/$PKG" "$ARCH_OUT/$BINARY" "$WIN_OUT/$WINEXE"; do
    [[ -f "$f" ]] && echo "$f"
  done
  return 0
}

write_notes() {
  local short="${TARGET:0:7}"
  cat > "$OUT/NOTES.md" <<EOF
Central build **${STAMP}** from commit \`${short}\` (${TARGET}).

Built $(date -u +%Y-%m-%dT%H:%MZ). Draft until someone presses Publish; publishing creates the tag \`${STAMP}\`.

| Platform | File | What it is |
| --- | --- | --- |
| Arch / Omarchy | \`${PKG}\` | pacman package (\`central-desktop\`). Install: \`sudo pacman -U ${PKG}\` |
| Arch / Omarchy | \`${TARBALL}\` | Release tarball (\`central\`, desktop file, icons, LICENSE). Used by \`packaging/arch/central-desktop-bin\` |
| Arch / Omarchy | \`${BINARY}\` | Stripped Linux binary for a quick smoke test without installing |
| Windows | \`${WINEXE}\` | Windows 11 build (only when built by GitHub Actions) |
| macOS | none yet | see \`packaging/macos/\` |
| Android | none yet | see \`packaging/android/\` |
| iOS | none yet | see \`packaging/ios/\` |
| Docker | none yet | see \`packaging/docker/\` |
| Web | none yet | see \`packaging/web/\` |
| All | \`SHA256SUMS\` | Checksums for the files above |

Test it: see docs/releases.md in the repository.
EOF
}

step_draft() {
  command -v gh >/dev/null || die "gh (GitHub CLI) not found"
  make_platform_dirs
  mapfile -t files < <(assets)
  [[ ${#files[@]} -gt 0 ]] || die "nothing to upload in $OUT; run the build step first"
  [[ -f "$ARCH_OUT/${TARBALL}" ]] || die "release tarball missing; every release needs ${TARBALL}"
  if [[ ! -f "$ARCH_OUT/${PKG}" ]]; then
    note "warning: no pacman package in this release (${PKG})"
  fi
  if [[ -f "$OUT/COMMIT" && "$(cat "$OUT/COMMIT")" != "$TARGET" ]]; then
    die "$OUT was built from $(cut -c1-7 "$OUT/COMMIT"), but HEAD is ${TARGET:0:7}; rebuild first"
  fi

  # GitHub assets are flat, so SHA256SUMS lists bare file names.
  local f
  : > "$OUT/SHA256SUMS"
  for f in "${files[@]}"; do
    (cd "$(dirname "$f")" && sha256sum "$(basename "$f")") >> "$OUT/SHA256SUMS"
  done
  files+=("$OUT/SHA256SUMS")
  write_notes

  if [[ -z "${GITHUB_ACTIONS:-}" ]]; then
    git fetch --quiet origin || true
    git branch -r --contains "$TARGET" | grep -q . \
      || die "commit ${TARGET:0:7} is not on GitHub yet; push your branch first so the release points at it"
  fi

  local state
  state="$(gh release view "$STAMP" --json isDraft --jq 'if .isDraft then "draft" else "published" end' 2>/dev/null || echo none)"
  case "$state" in
    published)
      die "${STAMP} is already published; never rebuild a published stamp. Cut the next batch instead" ;;
    draft)
      [[ $FORCE -eq 1 ]] || die "a draft for ${STAMP} already exists; pass --force to replace its files with this build"
      note "replacing files on existing draft ${STAMP}"
      gh release edit "$STAMP" --draft --prerelease --title "$STAMP" --target "$TARGET" --notes-file "$OUT/NOTES.md" >/dev/null
      gh release upload "$STAMP" "${files[@]}" --clobber ;;
    none)
      note "creating draft prerelease ${STAMP}"
      gh release create "$STAMP" "${files[@]}" --draft --prerelease \
        --title "$STAMP" --target "$TARGET" --notes-file "$OUT/NOTES.md" >/dev/null ;;
  esac
  note "draft ready: $(gh release view "$STAMP" --json url --jq .url)"
}

case "$STEP" in
  build) step_build ;;
  package) step_package ;;
  draft) step_draft ;;
  all)
    step_build
    if [[ $NO_PKG -eq 1 ]]; then note "skipping pacman package (--no-pkg)"; else step_package; fi
    if [[ $DRY_RUN -eq 1 ]]; then
      note "dry run: files are in $OUT, nothing uploaded"
      assets
    else
      step_draft
    fi
    ;;
esac
