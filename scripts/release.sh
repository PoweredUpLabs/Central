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
# Channel (staging default): RELEASE_CHANNEL or --channel staging|dev|production
# Production SemVer cuts: pass v1.0.0 with --build-stamp v26.12.08b2 (or RELEASE_BUILD_STAMP).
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
CHANNEL="${RELEASE_CHANNEL:-staging}"
BUILD_STAMP="${RELEASE_BUILD_STAMP:-}"
FORCE=0; NO_PKG=0; DRY_RUN=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --force) FORCE=1; shift ;;
    --no-pkg) NO_PKG=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    --channel)
      [[ $# -ge 2 ]] || die "missing value for --channel (staging|dev|production)"
      CHANNEL="$2"
      shift 2
      ;;
    --build-stamp)
      [[ $# -ge 2 ]] || die "missing value for --build-stamp (e.g. v26.12.08b2)"
      BUILD_STAMP="$2"
      shift 2
      ;;
    -h|--help) usage 0 ;;
    *) die "unknown option: $1" ;;
  esac
done

release_stamp_bin() {
  local bin="$REPO_ROOT/target/release/release-stamp"
  if [[ ! -x "$bin" ]]; then
    note "building release-stamp validator"
    RUSTUP_NO_UPDATE=1 cargo build -q --release --locked -p db-core --bin release-stamp
  fi
  echo "$bin"
}

RS_BIN="$(release_stamp_bin)"
validate_args=(validate --channel "$CHANNEL" --stamp "$STAMP")
gh_tag_args=(gh-tag --channel "$CHANNEL" --stamp "$STAMP")
[[ -n "$BUILD_STAMP" ]] && validate_args+=(--build-stamp "$BUILD_STAMP") && gh_tag_args+=(--build-stamp "$BUILD_STAMP")
"$RS_BIN" "${validate_args[@]}" || die "stamp validation failed (see above)"
GH_TAG="$("$RS_BIN" "${gh_tag_args[@]}")"

FILE_STAMP="${STAMP%%+*}"                          # no +build metadata in paths or asset names
VER="${FILE_STAMP#v}"                              # pacman pkgver / tarball segment
OUT="releases/${FILE_STAMP}"                       # local output; ignored by git
TRACE_NOTE=""
if [[ "${CHANNEL,,}" == "production" ]]; then
  promo="${BUILD_STAMP}"
  if [[ -z "$promo" && "$GH_TAG" == *"+build."* ]]; then
    promo="${GH_TAG#*+build.}"
  fi
  [[ -n "$promo" ]] || die "production release needs a build stamp for traceability"
  TRACE_NOTE="$("$RS_BIN" trace-note --build-stamp "$promo")"
fi

# One folder per platform under $OUT, matching packaging/<platform>/ (packaging/README.md).
# GitHub Releases hold a flat list of files, so the folders are local only; the
# release notes group the files by the same platforms.
PLATFORMS=(arch windows macos android ios docker web)
ARCH_OUT="$OUT/arch"                               # Arch / Omarchy: tarball, binary, pacman package
WIN_OUT="$OUT/windows"                             # Windows 11 exe (CI only for now)
TARBALL_DIR="central-${VER}-x86_64-linux"
TARBALL="${TARBALL_DIR}.tar.gz"                    # name inside the tarball (makepkg source only)
ARCH_INSTALL="Central-${FILE_STAMP}-INSTALL-pacman.pkg.tar.zst"
ARCH_PORTABLE="Central-${FILE_STAMP}-PORTABLE-tarball.tar.gz"
ARCH_SMOKE="Central-${FILE_STAMP}-SMOKE-binary"
WINEXE="central-win11-${FILE_STAMP}.exe"            # central-win11-vYY.MM.DDbX.exe (CI only)
TARGET="${RELEASE_TARGET:-${GITHUB_SHA:-$(git rev-parse HEAD)}}"
APP_VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "$REPO_ROOT/Cargo.toml")"
APP_NAME="Central"
PACMAN_PKGNAME="central-desktop"
PACMAN_EPOCH="${PACMAN_EPOCH:-1}"
BINARY_NAME="central"

if [[ "$STAMP" =~ ^v[0-9]{2}\. ]]; then
  today_stamp="$(TZ="${RELEASE_TZ:-America/Denver}" date +%y.%m.%d)"
  if [[ "$VER" != "${today_stamp}"* ]]; then
    note "warning: ${STAMP} is not today's date (${today_stamp}); batches reset to b1 each new day"
  fi
fi

step_build() {
  if [[ -z "${GITHUB_ACTIONS:-}" ]]; then
    git diff --quiet && git diff --cached --quiet \
      || die "working tree has uncommitted changes; commit or stash them so the build matches ${TARGET:0:7}"
  fi
  note "building central-shell (release) at ${TARGET:0:7} (batch ${FILE_STAMP})"
  CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 cargo build --release --locked -p central-shell

  rm -rf "$OUT"
  mkdir -p "$ARCH_OUT/${TARBALL_DIR}/icons"
  install -m755 target/release/central-shell "$ARCH_OUT/${TARBALL_DIR}/central"
  strip "$ARCH_OUT/${TARBALL_DIR}/central"
  install -m644 packaging/linux/central.desktop "$ARCH_OUT/${TARBALL_DIR}/central.desktop"
  install -m644 packaging/linux/icons/central.svg "$ARCH_OUT/${TARBALL_DIR}/icons/central.svg"
  install -m644 packaging/linux/icons/central-256.png "$ARCH_OUT/${TARBALL_DIR}/icons/central-256.png"
  install -m644 LICENSE "$ARCH_OUT/${TARBALL_DIR}/LICENSE"
  purge_legacy_arch_filenames
  tar -C "$ARCH_OUT" --owner=0 --group=0 -czf "$ARCH_OUT/${ARCH_PORTABLE}" "${TARBALL_DIR}"
  install -m755 "$ARCH_OUT/${TARBALL_DIR}/central" "$ARCH_OUT/${ARCH_SMOKE}"
  rm -rf "${ARCH_OUT:?}/${TARBALL_DIR}"
  echo "$TARGET" > "$OUT/COMMIT"
  make_platform_dirs
  write_arch_artifact_labels
  note "built $ARCH_OUT/${ARCH_PORTABLE} and $ARCH_OUT/${ARCH_SMOKE}"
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
  [[ -f "$ARCH_OUT/${ARCH_PORTABLE}" ]] || die "missing $ARCH_OUT/${ARCH_PORTABLE}; run the build step first"
  command -v makepkg >/dev/null || die "makepkg not found; run on Arch/Omarchy or pass --no-pkg"

  local work sum built
  work="$(mktemp -d)"
  cp packaging/arch/central-desktop-bin/PKGBUILD "$work/PKGBUILD"
  cp "$ARCH_OUT/${ARCH_PORTABLE}" "$work/${TARBALL}"
  sum="$(sha256sum "$work/${TARBALL}" | cut -d' ' -f1)"
  sed -i \
    -e "s/^pkgname=.*/pkgname=central-desktop/" \
    -e "s/^pkgver=.*/pkgver=${VER}/" \
    -e "s/^pkgrel=.*/pkgrel=1/" \
    -e "s/^epoch=.*/epoch=${PACMAN_EPOCH}/" \
    -e "s/^provides=.*/provides=('central')/" \
    -e "s/^conflicts=.*/conflicts=('central' 'central-desktop-bin' 'central-desktop-git')/" \
    -e "s|^source=.*|source=(\"${TARBALL}\")|" \
    -e "s/^sha256sums=.*/sha256sums=('${sum}')/" \
    "$work/PKGBUILD"
  (cd "$work" && PKGDEST="$work/out" makepkg -f --nodeps --noconfirm >&2)
  built="$(ls "$work"/out/central-desktop-${PACMAN_EPOCH}:"${VER}"-1-x86_64.pkg.tar.zst)"
  purge_legacy_arch_filenames
  cp "$built" "$ARCH_OUT/${ARCH_INSTALL}"
  rm -rf "$work"
  make_platform_dirs
  write_arch_artifact_labels
  note "packaged $ARCH_OUT/${ARCH_INSTALL}"
}

# Remove pre-label legacy filenames from $ARCH_OUT (and stray symlinks).
purge_legacy_arch_filenames() {
  [[ -d "$ARCH_OUT" ]] || return 0
  local legacy_pkg="central-${FILE_STAMP}-x86_64.pkg.tar.zst"
  local legacy_tar="central-${VER}-x86_64-linux.tar.gz"
  local legacy_bin="central-linux-${FILE_STAMP}"
  rm -f \
    "$ARCH_OUT/${legacy_pkg}" \
    "$ARCH_OUT/${legacy_tar}" \
    "$ARCH_OUT/${legacy_bin}" \
    "$ARCH_OUT/INSTALL-pacman.pkg.tar.zst" \
    "$ARCH_OUT/PORTABLE-tarball.tar.gz" \
    "$ARCH_OUT/SMOKE-TEST-binary"
}

# README + plain-text identity card (artifact filenames are set at build time).
write_arch_artifact_labels() {
  [[ -d "$ARCH_OUT" ]] || return 0
  local short="${TARGET:0:7}"
  local install_line="" portable_line="" smoke_line=""
  [[ -f "$ARCH_OUT/${ARCH_INSTALL}" ]] && install_line="| Install (pacman / app drawer) | \`${ARCH_INSTALL}\` |"
  [[ -f "$ARCH_OUT/${ARCH_PORTABLE}" ]] && portable_line="| Portable tarball | \`${ARCH_PORTABLE}\` |"
  [[ -f "$ARCH_OUT/${ARCH_SMOKE}" ]] && smoke_line="| Smoke test (no install) | \`${ARCH_SMOKE}\` |"

  cat >"$ARCH_OUT/WHAT-YOU-ARE-INSTALLING.txt" <<EOF
${APP_NAME} — Arch / Omarchy release artifacts (${FILE_STAMP})

  Product:        ${APP_NAME} (desktop shell, local-first object database)
  App version:    ${APP_VERSION}  (reported by \`${BINARY_NAME} --version\` after install)
  Release batch:  ${FILE_STAMP}  (pacman pkgver ${VER}-1)
  GitHub tag:     ${GH_TAG}
  Pacman package: ${PACMAN_PKGNAME}
  Binary name:    ${BINARY_NAME}  (app drawer / Wayland: Central)
  Built from git: ${TARGET}  (${short})

Pick ONE file below — same build, different packaging:

  INSTALL  → ${ARCH_INSTALL}
  PORTABLE → ${ARCH_PORTABLE}
  SMOKE    → ${ARCH_SMOKE}

Install on this machine:

  sudo pacman -U "${ARCH_OUT}/${ARCH_INSTALL}"
EOF

  cat >"$ARCH_OUT/README.md" <<EOF
# ${APP_NAME} ${APP_VERSION} — batch \`${FILE_STAMP}\` (Arch / Omarchy)

| Field | Value |
| --- | --- |
| **Product** | **${APP_NAME}** — desktop shell |
| **App version** | \`${APP_VERSION}\` |
| **Release batch** | \`${FILE_STAMP}\` (see \`docs/versioning/versioning.md\`) |
| **GitHub tag** | \`${GH_TAG}\` |
| **Pacman package** | \`${PACMAN_PKGNAME}\` (pkgver \`${VER}-1\`) |
| **Installed command** | \`${BINARY_NAME}\` — launcher title **Central** |
| **Git commit** | \`${short}\` (\`${TARGET}\`) |

One compile of \`central-shell\`; three **formats** below (not three different apps).

| Use | File in this folder |
| --- | --- |
${install_line}
${portable_line}
${smoke_line}

Install:

\`\`\`bash
sudo pacman -U "${ARCH_OUT}/${ARCH_INSTALL}"
\`\`\`

Plain summary: \`WHAT-YOU-ARE-INSTALLING.txt\`
EOF
}

# Release files, each from its platform folder. Add a platform's files here when it builds.
assets() {
  local f
  for f in "$ARCH_OUT/$ARCH_INSTALL" "$ARCH_OUT/$ARCH_PORTABLE" "$ARCH_OUT/$ARCH_SMOKE" "$WIN_OUT/$WINEXE"; do
    [[ -f "$f" ]] && echo "$f"
  done
  return 0
}

write_notes() {
  local short="${TARGET:0:7}"
  local trace_block=""
  if [[ -n "$TRACE_NOTE" ]]; then
    trace_block="${TRACE_NOTE}

"
  fi
  cat > "$OUT/NOTES.md" <<EOF
**${APP_NAME}** app version **${APP_VERSION}** — release **${FILE_STAMP}** (channel \`${CHANNEL}\`) — commit \`${short}\` (${TARGET}).

${trace_block}Pacman package \`${PACMAN_PKGNAME}\`; installed command \`${BINARY_NAME}\` (launcher **Central**).
Built $(date -u +%Y-%m-%dT%H:%MZ). Draft until someone presses Publish; publishing creates the tag \`${GH_TAG}\`.
Local labels: \`releases/${FILE_STAMP}/arch/WHAT-YOU-ARE-INSTALLING.txt\`.

| Platform | File | What it is |
| --- | --- | --- |
| Arch / Omarchy | \`${ARCH_INSTALL}\` | **INSTALL** — \`${PACMAN_PKGNAME}\` |
| Arch / Omarchy | \`${ARCH_PORTABLE}\` | **PORTABLE** tarball |
| Arch / Omarchy | \`${ARCH_SMOKE}\` | **SMOKE** binary |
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
  [[ -f "$ARCH_OUT/${ARCH_PORTABLE}" ]] || die "release tarball missing; every release needs ${ARCH_PORTABLE}"
  if [[ ! -f "$ARCH_OUT/${ARCH_INSTALL}" ]]; then
    note "warning: no pacman package in this release (${ARCH_INSTALL})"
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
  local gh_title="$GH_TAG"
  state="$(gh release view "$GH_TAG" --json isDraft --jq 'if .isDraft then "draft" else "published" end' 2>/dev/null || echo none)"
  case "$state" in
    published)
      die "${GH_TAG} is already published; never rebuild a published stamp. Cut the next batch instead" ;;
    draft)
      [[ $FORCE -eq 1 ]] || die "a draft for ${GH_TAG} already exists; pass --force to replace its files with this build"
      note "replacing files on existing draft ${GH_TAG}"
      gh release edit "$GH_TAG" --draft --prerelease --title "$gh_title" --target "$TARGET" --notes-file "$OUT/NOTES.md" >/dev/null
      gh release upload "$GH_TAG" "${files[@]}" --clobber ;;
    none)
      note "creating draft prerelease ${GH_TAG}"
      gh release create "$GH_TAG" "${files[@]}" --draft --prerelease \
        --title "$gh_title" --target "$TARGET" --notes-file "$OUT/NOTES.md" >/dev/null ;;
  esac
  note "draft ready: $(gh release view "$GH_TAG" --json url --jq .url)"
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
