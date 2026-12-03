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
  mkdir -p "$OUT/${TARBALL_DIR}/icons"
  install -m755 target/release/central-shell "$OUT/${TARBALL_DIR}/central"
  strip "$OUT/${TARBALL_DIR}/central"
  install -m644 packaging/linux/central.desktop "$OUT/${TARBALL_DIR}/central.desktop"
  install -m644 packaging/linux/icons/central.svg "$OUT/${TARBALL_DIR}/icons/central.svg"
  install -m644 packaging/linux/icons/central-256.png "$OUT/${TARBALL_DIR}/icons/central-256.png"
  install -m644 LICENSE "$OUT/${TARBALL_DIR}/LICENSE"
  tar -C "$OUT" --owner=0 --group=0 -czf "$OUT/${TARBALL}" "${TARBALL_DIR}"
  install -m755 "$OUT/${TARBALL_DIR}/central" "$OUT/${BINARY}"
  rm -rf "${OUT:?}/${TARBALL_DIR}"
  echo "$TARGET" > "$OUT/COMMIT"
  note "built $OUT/${TARBALL} and $OUT/${BINARY}"
}

# Pacman package built from the release tarball with packaging/arch/central-desktop-bin,
# renamed to the published name. Package name inside is `central-desktop` (decision D9).
step_package() {
  [[ -f "$OUT/${TARBALL}" ]] || die "missing $OUT/${TARBALL}; run the build step first"
  command -v makepkg >/dev/null || die "makepkg not found; run on Arch/Omarchy or pass --no-pkg"

  local work sum built
  work="$(mktemp -d)"
  cp packaging/arch/central-desktop-bin/PKGBUILD "$work/PKGBUILD"
  cp "$OUT/${TARBALL}" "$work/"
  sum="$(sha256sum "$OUT/${TARBALL}" | cut -d' ' -f1)"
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
  cp "$built" "$OUT/${PKG}"
  rm -rf "$work"
  note "packaged $OUT/${PKG}"
}

assets() {
  local f
  for f in "$TARBALL" "$PKG" "$BINARY" "$WINEXE"; do
    [[ -f "$OUT/$f" ]] && echo "$OUT/$f"
  done
  return 0
}

write_notes() {
  local short="${TARGET:0:7}"
  cat > "$OUT/NOTES.md" <<EOF
Central build **${STAMP}** from commit \`${short}\` (${TARGET}).

Built $(date -u +%Y-%m-%dT%H:%MZ). Draft until someone presses Publish; publishing creates the tag \`${STAMP}\`.

| File | What it is |
| --- | --- |
| \`${PKG}\` | Arch / Omarchy pacman package (\`central-desktop\`). Install: \`sudo pacman -U ${PKG}\` |
| \`${TARBALL}\` | Release tarball (\`central\`, desktop file, icons, LICENSE). Used by \`packaging/arch/central-desktop-bin\` |
| \`${BINARY}\` | Stripped Linux binary for a quick smoke test without installing |
| \`${WINEXE}\` | Windows 11 build (only when built by GitHub Actions) |
| \`SHA256SUMS\` | Checksums for the files above |

Test it: see docs/releases.md in the repository.
EOF
}

step_draft() {
  command -v gh >/dev/null || die "gh (GitHub CLI) not found"
  mapfile -t files < <(assets)
  [[ ${#files[@]} -gt 0 ]] || die "nothing to upload in $OUT; run the build step first"
  [[ -f "$OUT/${TARBALL}" ]] || die "release tarball missing; every release needs ${TARBALL}"
  if [[ ! -f "$OUT/${PKG}" ]]; then
    note "warning: no pacman package in this release (${PKG})"
  fi
  if [[ -f "$OUT/COMMIT" && "$(cat "$OUT/COMMIT")" != "$TARGET" ]]; then
    die "$OUT was built from $(cut -c1-7 "$OUT/COMMIT"), but HEAD is ${TARGET:0:7}; rebuild first"
  fi

  (cd "$OUT" && sha256sum "${files[@]##*/}" > SHA256SUMS)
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
