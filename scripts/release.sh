#!/usr/bin/env bash
# Build a Central release and put it in a DRAFT GitHub Release.
#
# Names follow docs/versioning/versioning.md ("Build artifacts and release labels").
# How-to: docs/releases.md.
#
#   scripts/release.sh v26.12.11b1               # build + package + windows + verify + draft
#   scripts/release.sh v26.12.11b1 --no-windows  # Linux only (split-host flow)
#   scripts/release.sh v26.12.11b1 --no-pkg      # skip the pacman package (no makepkg here)
#   scripts/release.sh v26.12.11b1 --with-ai     # also build -ai PORTABLE and SMOKE files
#   scripts/release.sh v26.12.11b1 --force       # replace the assets of an existing DRAFT
#   scripts/release.sh v26.12.11b1 --dry-run     # build, package and verify, upload nothing
#   scripts/release.sh v26.12.11b1 --no-upload   # build only; skip GitHub draft upload
#
# GitHub draft upload needs `gh` on PATH and a logged-in account with repo access:
#   gh auth login
#   gh auth status
# Upload is skipped when `--dry-run`, `--no-upload`, `gh` is missing, or `gh auth status` fails.
#
# Single steps (also used for split-host builds and promotion):
#   scripts/release.sh build   v26.12.11b1 [--with-ai]
#   scripts/release.sh package v26.12.11b1
#   scripts/release.sh deb     v26.12.11b1   # .deb in ubuntu:22.04 (or assemble only when RELEASE_DEB_BINARY is set)
#   RELEASE_COMMIT=<40-char SHA> overrides the commit stamped into releases (default: git HEAD).
#   scripts/release.sh windows v26.12.11b1 [--with-ai]
#   scripts/release.sh verify  v26.12.11b1
#   scripts/release.sh draft   v26.12.11b1 [--force]
#   scripts/release.sh upload  v26.12.11b1
#   scripts/release.sh promote v0.1.0 --build-stamp v26.12.11b1 [--dry-run] [--force]
#
# Channel (staging default): RELEASE_CHANNEL or --channel staging|dev|production
# Production SemVer cuts: use `promote v0.1.0 --build-stamp vYY.MM.DDbN` (copies tested batch).
#
# This script only ever creates or updates DRAFT releases. It never publishes a
# release and never pushes a tag: GitHub creates the tag when you press Publish.
# A published stamp is never rebuilt (versioning.md: one stamp, one build).

set -euo pipefail

usage() {
  sed -n '2,34p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-2}"
}

die() { echo "release: $*" >&2; exit 1; }
note() { echo "release: $*" >&2; }

is_git_sha() {
  [[ "$1" =~ ^[0-9a-fA-F]{40}$ ]]
}

resolve_target_commit() {
  local candidate="${RELEASE_TARGET:-${RELEASE_COMMIT:-${GITHUB_SHA:-}}}"
  if [[ -n "$candidate" ]]; then
    is_git_sha "$candidate" || die "RELEASE_COMMIT/RELEASE_TARGET must be a 40-character git SHA (got '${candidate}')"
    echo "$candidate"
    return 0
  fi
  if command -v git >/dev/null 2>&1 && git rev-parse HEAD >/dev/null 2>&1; then
    git rev-parse HEAD
    return 0
  fi
  die "set RELEASE_COMMIT, RELEASE_TARGET, or GITHUB_SHA when git is unavailable (e.g. ubuntu:22.04 .deb container)"
}

# Asset basenames listed on the draft (SHA256SUMS first, else GitHub Release assets).
release_asset_names() {
  if [[ -f "$OUT/SHA256SUMS" ]]; then
    awk '{ n = $2; sub(/^\*/, "", n); print n }' "$OUT/SHA256SUMS"
    return 0
  fi
  if command -v gh >/dev/null 2>&1; then
    gh release view "$GH_TAG" --json assets --jq '.assets[].name' 2>/dev/null || true
  fi
}

release_includes_deb_asset() {
  if [[ "${NO_DEB:-0}" == 1 ]]; then
    return 1
  fi
  release_asset_names | grep -Fxq "$DEB_INSTALL"
}

# Reproducible timestamp for .deb packaging; never substitute the current time.
deb_source_date_epoch() {
  local epoch
  if command -v git >/dev/null 2>&1; then
    if epoch="$(git -C "$REPO_ROOT" log -1 --format=%ct "$TARGET" -- 2>/dev/null)" && [[ "$epoch" =~ ^[0-9]+$ ]]; then
      echo "$epoch"
      return 0
    fi
    if epoch="$(git -C "$REPO_ROOT" log -1 --format=%ct HEAD -- 2>/dev/null)" && [[ "$epoch" =~ ^[0-9]+$ ]]; then
      note "deb: warning: cannot read timestamp for commit $TARGET; using HEAD's commit timestamp"
      echo "$epoch"
      return 0
    fi
  fi
  die "deb: cannot determine SOURCE_DATE_EPOCH for commit $TARGET; no git commit timestamp is available"
}

gh_auth_ok() {
  command -v gh >/dev/null 2>&1 || return 1
  gh auth status -h github.com >/dev/null 2>&1
}

# After the windows step: merge into an existing draft (split-host) or create one (Windows-only).
maybe_upload_after_windows() {
  if [[ $DRY_RUN -eq 1 ]]; then
    note "dry run: Windows artifacts are in $OUT; nothing uploaded"
    return 0
  fi
  if [[ $NO_UPLOAD -eq 1 ]]; then
    note "skipping GitHub upload (--no-upload); run draft or upload when ready"
    return 0
  fi
  if ! command -v gh >/dev/null 2>&1; then
    note "skipping GitHub upload (gh not found); install gh and run 'gh auth login', or pass --no-upload"
    return 0
  fi
  if ! gh_auth_ok; then
    note "skipping GitHub upload (gh auth status failed); run 'gh auth login' or pass --no-upload"
    return 0
  fi

  local state
  state="$(gh release view "$GH_TAG" --json isDraft --jq 'if .isDraft then "draft" else "published" end' 2>/dev/null || echo none)"
  case "$state" in
    published)
      die "${GH_TAG} is already published; never upload a new build for a published stamp" ;;
    draft)
      note "uploading Windows artifacts to existing draft ${GH_TAG}"
      step_upload ;;
    none)
      note "creating draft prerelease ${GH_TAG} from Windows artifacts"
      step_draft ;;
  esac
}

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

HOST_UNAME="$(uname -s 2>/dev/null || echo unknown)"
HOST_IS_WINDOWS=0
case "$HOST_UNAME" in
  MINGW*|MSYS*|CYGWIN*) HOST_IS_WINDOWS=1 ;;
esac

STEP=all
case "${1:-}" in
  build|package|deb|windows|verify|draft|upload|promote) STEP="$1"; shift ;;
  -h|--help|"") usage 0 ;;
esac

STAMP="${1:-}"; shift || true
CHANNEL="${RELEASE_CHANNEL:-staging}"
if [[ "$STEP" == "promote" ]]; then
  CHANNEL="production"
fi
BUILD_STAMP="${RELEASE_BUILD_STAMP:-}"
FORCE=0; NO_PKG=0; NO_DEB=0; NO_WINDOWS=0; NO_UPLOAD=0; DRY_RUN=0; WITH_AI=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --force) FORCE=1; shift ;;
    --no-pkg) NO_PKG=1; shift ;;
    --no-deb) NO_DEB=1; shift ;;
    --no-windows) NO_WINDOWS=1; shift ;;
    --no-upload) NO_UPLOAD=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    --with-ai) WITH_AI=1; shift ;;
    --channel)
      [[ $# -ge 2 ]] || die "missing value for --channel (staging|dev|production)"
      CHANNEL="$2"
      shift 2
      ;;
    --build-stamp)
      [[ $# -ge 2 ]] || die "missing value for --build-stamp (e.g. v26.12.11b1)"
      BUILD_STAMP="$2"
      shift 2
      ;;
    -h|--help) usage 0 ;;
    *) die "unknown option: $1" ;;
  esac
done

cargo_release_dir() {
  local base="target"
  if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
    base="${CARGO_TARGET_DIR}"
  fi
  echo "${REPO_ROOT}/${base}/release"
}

release_stamp_bin() {
  local ext=""
  [[ $HOST_IS_WINDOWS -eq 1 ]] && ext=".exe"
  local bin
  bin="$(cargo_release_dir)/release-stamp${ext}"
  if [[ ! -x "$bin" && ! -f "$bin" ]]; then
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
PLATFORMS=(arch debian windows macos android ios docker web)
ARCH_OUT="$OUT/arch"                               # Arch / Omarchy: tarball, binary, pacman package
DEB_OUT="$OUT/debian"                              # Debian/Ubuntu: .deb package (ubuntu:22.04 build)
DEB_INSTALL="central-${FILE_STAMP}-amd64.deb"
DEB_CARGO_TARGET_DIR="${DEB_CARGO_TARGET_DIR:-target/deb-ubuntu2204}"
# Pinned 2026-12-31 (docker.io/library/ubuntu:22.04).
DEB_UBUNTU2204_IMAGE="ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f"
WIN_OUT="$OUT/windows"                             # Windows 11: NSIS installer, portable zip, smoke exe
TARBALL_DIR="central-${VER}-x86_64-linux"
TARBALL="${TARBALL_DIR}.tar.gz"                    # name inside the tarball (makepkg source only)
ARCH_INSTALL="Central-${FILE_STAMP}-INSTALL-pacman.pkg.tar.zst"
ARCH_PORTABLE="Central-${FILE_STAMP}-PORTABLE-tarball.tar.gz"
ARCH_SMOKE="Central-${FILE_STAMP}-SMOKE-binary"
ARCH_AI_PORTABLE="Central-${FILE_STAMP}-PORTABLE-tarball-ai.tar.gz"
ARCH_AI_SMOKE="Central-${FILE_STAMP}-SMOKE-binary-ai"
WIN_INSTALL="Central-${FILE_STAMP}-INSTALL-win11-x64.exe"
WIN_PORTABLE="Central-${FILE_STAMP}-PORTABLE-win11-x64.zip"
WIN_SMOKE="Central-${FILE_STAMP}-SMOKE-win11-x64.exe"
WIN_AI_PORTABLE="Central-${FILE_STAMP}-PORTABLE-win11-x64-ai.zip"
WIN_AI_SMOKE="Central-${FILE_STAMP}-SMOKE-win11-x64-ai.exe"
TARGET="$(resolve_target_commit)"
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

# Resolve the AI Cargo feature name (`plugin-ai` after #187, `ai` before).
detect_ai_feature() {
  if grep -Eq '^plugin-ai[[:space:]]*=' "$REPO_ROOT/apps/central-shell/Cargo.toml"; then
    echo "plugin-ai"
  elif grep -Eq '^ai[[:space:]]*=' "$REPO_ROOT/apps/central-shell/Cargo.toml"; then
    echo "ai"
  else
    die "--with-ai requested, but neither plugin-ai nor ai feature exists in apps/central-shell/Cargo.toml"
  fi
}

# Find makensis on PATH or in the default NSIS install folder on Windows.
find_makensis() {
  if command -v makensis >/dev/null 2>&1; then
    command -v makensis
    return 0
  fi
  if [[ $HOST_IS_WINDOWS -eq 1 ]]; then
    local cand
    for cand in \
      "/c/Program Files (x86)/NSIS/makensis.exe" \
      "/c/Program Files/NSIS/makensis.exe"
    do
      if [[ -x "$cand" || -f "$cand" ]]; then
        echo "$cand"
        return 0
      fi
    done
  fi
  return 1
}

# Find 7z on PATH or in the default 7-Zip install folder on Windows.
find_7z() {
  if command -v 7z >/dev/null 2>&1; then
    command -v 7z
    return 0
  fi
  if [[ $HOST_IS_WINDOWS -eq 1 ]]; then
    local cand
    for cand in \
      "/c/Program Files/7-Zip/7z.exe" \
      "/c/Program Files (x86)/7-Zip/7z.exe"
    do
      if [[ -x "$cand" || -f "$cand" ]]; then
        echo "$cand"
        return 0
      fi
    done
  fi
  return 1
}

# Find bsdtar (Arch ships `bsdtar`; Windows 10/11 ships it as C:\Windows\System32\tar.exe).
find_bsdtar() {
  if command -v bsdtar >/dev/null 2>&1; then
    command -v bsdtar
    return 0
  fi
  if [[ $HOST_IS_WINDOWS -eq 1 && -f "/c/Windows/System32/tar.exe" ]]; then
    echo "/c/Windows/System32/tar.exe"
    return 0
  fi
  if command -v tar >/dev/null 2>&1 && tar --version 2>/dev/null | grep -qi bsdtar; then
    command -v tar
    return 0
  fi
  return 1
}

to_host_path() {
  if [[ $HOST_IS_WINDOWS -eq 1 ]] && command -v cygpath >/dev/null 2>&1; then
    cygpath -w "$1"
  else
    echo "$1"
  fi
}

check_clean_tree() {
  if [[ -z "${GITHUB_ACTIONS:-}" ]]; then
    git diff --quiet && git diff --cached --quiet \
      || die "working tree has uncommitted changes; commit or stash them so the build matches ${TARGET:0:7}"
  fi
}

record_commit() {
  mkdir -p "$OUT"
  if [[ -f "$OUT/COMMIT" && "$(cat "$OUT/COMMIT")" != "$TARGET" ]]; then
    die "$OUT was built from $(cut -c1-7 "$OUT/COMMIT"), but HEAD is ${TARGET:0:7}; clean $OUT or rebuild"
  fi
  echo "$TARGET" > "$OUT/COMMIT"
}

step_build() {
  check_clean_tree
  note "building central-shell (release) at ${TARGET:0:7} (batch ${FILE_STAMP})"
  CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 cargo build --release --locked -p central-shell

  rm -rf "$ARCH_OUT"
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

  if [[ $WITH_AI -eq 1 ]]; then
    local ai_feat
    ai_feat="$(detect_ai_feature)"
    note "building central-shell --features ${ai_feat} (Linux -ai)"
    CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 cargo build --release --locked -p central-shell --features "$ai_feat"
    mkdir -p "$ARCH_OUT/${TARBALL_DIR}/icons"
    install -m755 target/release/central-shell "$ARCH_OUT/${TARBALL_DIR}/central"
    strip "$ARCH_OUT/${TARBALL_DIR}/central"
    install -m644 packaging/linux/central.desktop "$ARCH_OUT/${TARBALL_DIR}/central.desktop"
    install -m644 packaging/linux/icons/central.svg "$ARCH_OUT/${TARBALL_DIR}/icons/central.svg"
    install -m644 packaging/linux/icons/central-256.png "$ARCH_OUT/${TARBALL_DIR}/icons/central-256.png"
    install -m644 LICENSE "$ARCH_OUT/${TARBALL_DIR}/LICENSE"
    tar -C "$ARCH_OUT" --owner=0 --group=0 -czf "$ARCH_OUT/${ARCH_AI_PORTABLE}" "${TARBALL_DIR}"
    install -m755 "$ARCH_OUT/${TARBALL_DIR}/central" "$ARCH_OUT/${ARCH_AI_SMOKE}"
    rm -rf "${ARCH_OUT:?}/${TARBALL_DIR}"
  fi

  record_commit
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

detect_container_engine() {
  if command -v podman >/dev/null 2>&1; then
    echo podman
    return 0
  fi
  if command -v docker >/dev/null 2>&1; then
    echo docker
    return 0
  fi
  return 1
}

deb_build_env_native() {
  [[ -f /etc/os-release ]] || return 1
  grep -qi '^ID=ubuntu$' /etc/os-release || return 1
  grep -qE 'VERSION_ID="22\.04"' /etc/os-release
}

# Assemble central-<stamp>-amd64.deb from a already-built linux binary (ubuntu:22.04 glibc).
step_deb_assemble() {
  local binary="${1:?}"
  [[ -f "$binary" ]] || die "deb: missing binary at $binary"
  command -v dpkg-deb >/dev/null 2>&1 || die "deb: dpkg-deb not found"
  mkdir -p "$DEB_OUT"
  local root
  root="$(mktemp -d)"
  mkdir -p \
    "$root/DEBIAN" \
    "$root/usr/bin" \
    "$root/usr/share/applications" \
    "$root/usr/share/icons/hicolor/scalable/apps" \
    "$root/usr/share/icons/hicolor/256x256/apps" \
    "$root/usr/share/doc/central-desktop"
  install -m755 "$binary" "$root/usr/bin/central"
  if command -v strip >/dev/null 2>&1; then
    strip "$root/usr/bin/central" 2>/dev/null || true
  fi
  install -m644 "$REPO_ROOT/packaging/linux/central.desktop" "$root/usr/share/applications/central.desktop"
  install -m644 "$REPO_ROOT/packaging/linux/icons/central.svg" \
    "$root/usr/share/icons/hicolor/scalable/apps/central.svg"
  install -m644 "$REPO_ROOT/packaging/linux/icons/central-256.png" \
    "$root/usr/share/icons/hicolor/256x256/apps/central.png"
  install -m644 "$REPO_ROOT/LICENSE" "$root/usr/share/doc/central-desktop/copyright"
  chmod 0755 "$root"
  local installed_kb
  installed_kb="$(du -sk "$root" | awk '{ print $1 }')"
  sed -e "s/@DEB_VERSION@/${APP_VERSION}/g" \
    -e "s/@FILE_STAMP@/${FILE_STAMP}/g" \
    -e "s/@INSTALLED_SIZE@/${installed_kb}/g" \
    "$REPO_ROOT/packaging/debian/control.in" >"$root/DEBIAN/control"
  printf '\n' >>"$root/DEBIAN/control"
  if [[ -z "${SOURCE_DATE_EPOCH:-}" ]]; then
    if ! SOURCE_DATE_EPOCH="$(deb_source_date_epoch)"; then
      rm -rf "$root"
      exit 1
    fi
  fi
  export SOURCE_DATE_EPOCH
  dpkg-deb --root-owner-group --build "$root" "$DEB_OUT/${DEB_INSTALL}"
  rm -rf "$root"
  record_commit
  make_platform_dirs
  note "packaged $DEB_OUT/${DEB_INSTALL}"
}

deb_cargo_env() {
  export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$DEB_CARGO_TARGET_DIR}"
  export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
}

deb_build_binaries() {
  deb_cargo_env
  mkdir -p "$REPO_ROOT/$DEB_CARGO_TARGET_DIR"
  note "deb: building release-stamp and central-shell in ${CARGO_TARGET_DIR} (jobs=${CARGO_BUILD_JOBS})"
  RUSTUP_NO_UPDATE=1 cargo build --release --locked -p db-core --bin release-stamp
  CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 \
    cargo build --release --locked -p central-shell
  echo "$(cargo_release_dir)/central-shell"
}

step_deb_build_native() {
  deb_build_env_native || die "deb: native build only supported on Ubuntu 22.04"
  local built
  built="$(deb_build_binaries)"
  step_deb_assemble "$built"
}

# Debian/Ubuntu .deb: compile in ubuntu:22.04 for glibc 2.35 (decision 0.1.0 Linux ship list).
step_deb() {
  if [[ -n "${RELEASE_DEB_BINARY:-}" ]]; then
    step_deb_assemble "$RELEASE_DEB_BINARY"
    return 0
  fi
  if deb_build_env_native; then
    step_deb_build_native
    return 0
  fi
  local engine
  engine="$(detect_container_engine)" \
    || die "deb: podman or docker required to build on ubuntu:22.04 (Arch glibc is too new for Ubuntu .deb)"
  chmod +x "$REPO_ROOT/packaging/debian/container-build.sh"
  local deb_commit sde deb_jobs
  deb_commit="$TARGET"
  if [[ -n "${SOURCE_DATE_EPOCH:-}" ]]; then
    sde="$SOURCE_DATE_EPOCH"
  else
    sde="$(deb_source_date_epoch)" || exit 1
  fi
  deb_jobs="${CARGO_BUILD_JOBS:-2}"
  note "deb: building inside ubuntu:22.04 via ${engine} (memory=6g, jobs=${deb_jobs})"
  "$engine" run --rm --memory=6g \
    -v "${REPO_ROOT}:/work:Z" \
    -w /work \
    -e "STAMP=${STAMP}" \
    -e "FILE_STAMP=${FILE_STAMP}" \
    -e "CENTRAL_RELEASE_STAMP=${FILE_STAMP}" \
    -e "RELEASE_COMMIT=${deb_commit}" \
    -e "RELEASE_BUILD_STAMP=${BUILD_STAMP}" \
    -e "RELEASE_CHANNEL=${CHANNEL}" \
    -e "SOURCE_DATE_EPOCH=${sde}" \
    -e "CARGO_BUILD_JOBS=${deb_jobs}" \
    -e "CARGO_TARGET_DIR=${DEB_CARGO_TARGET_DIR}" \
    "${DEB_UBUNTU2204_IMAGE}" \
    bash packaging/debian/container-build.sh
}

# Windows 11 release files (CNTRL-F-001 decisions 3, 4, 5, 12; DEV.OPS.100.101/102.BLD).
# Builds natively in Git Bash on Windows, or cross-compiles with cargo-xwin on Linux.
# Both paths call makensis on packaging/windows/central.nsi and bsdtar for the zip.
step_windows() {
  check_clean_tree
  local makensis_bin bsdtar_bin built_exe
  makensis_bin="$(find_makensis)" \
    || die "makensis (NSIS) not found; install with 'winget install NSIS.NSIS' on Windows or 'sudo pacman -S nsis' on Arch"
  bsdtar_bin="$(find_bsdtar)" \
    || die "bsdtar not found; install libarchive on Linux or use Windows 10/11 C:\\Windows\\System32\\tar.exe"

  if [[ $HOST_IS_WINDOWS -eq 1 ]]; then
    note "building central-shell natively for Windows x86_64-pc-windows-msvc (batch ${FILE_STAMP})"
    CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 \
      cargo build --release --locked --target x86_64-pc-windows-msvc -p central-shell --bin central-shell
    built_exe="$REPO_ROOT/target/x86_64-pc-windows-msvc/release/central-shell.exe"
  else
    command -v cargo-xwin >/dev/null 2>&1 \
      || die "cargo-xwin not found; install with 'cargo install cargo-xwin --locked' (and 'sudo pacman -S clang lld llvm nsis 7zip')"
    note "cross-compiling central-shell for x86_64-pc-windows-msvc via cargo-xwin (batch ${FILE_STAMP})"
    CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 \
      cargo xwin build --release --locked --target x86_64-pc-windows-msvc -p central-shell --bin central-shell
    built_exe="$REPO_ROOT/target/x86_64-pc-windows-msvc/release/central-shell.exe"
  fi
  [[ -f "$built_exe" ]] || die "expected built exe at $built_exe"

  mkdir -p "$WIN_OUT"
  rm -f "$WIN_OUT/${WIN_INSTALL}" "$WIN_OUT/${WIN_PORTABLE}" "$WIN_OUT/${WIN_SMOKE}"

  local stage
  stage="$(mktemp -d)"
  trap 'rm -rf "${stage:-}"' RETURN
  mkdir -p "$stage/Central"
  cp "$built_exe" "$stage/Central/Central.exe"
  cp "$REPO_ROOT/LICENSE" "$stage/Central/LICENSE"
  sed -e "s/@APP_VERSION@/${APP_VERSION}/g" -e "s/@BATCH@/${FILE_STAMP}/g" \
    "$REPO_ROOT/packaging/windows/README.txt.in" > "$stage/Central/README.txt"

  cp "$built_exe" "$WIN_OUT/${WIN_SMOKE}"
  (cd "$stage" && "$bsdtar_bin" -a -cf "$(to_host_path "$REPO_ROOT/$WIN_OUT/${WIN_PORTABLE}")" Central/Central.exe Central/LICENSE Central/README.txt)

  note "building Windows installer $WIN_OUT/${WIN_INSTALL} via makensis"
  "$makensis_bin" -V2 \
    "-DAPP_VERSION=${APP_VERSION}" \
    "-DBATCH=${FILE_STAMP}" \
    "-DEXE_PATH=$(to_host_path "$stage/Central/Central.exe")" \
    "-DLICENSE_PATH=$(to_host_path "$stage/Central/LICENSE")" \
    "-DREADME_PATH=$(to_host_path "$stage/Central/README.txt")" \
    "-DOUT_FILE=$(to_host_path "$REPO_ROOT/$WIN_OUT/${WIN_INSTALL}")" \
    "$(to_host_path "$REPO_ROOT/packaging/windows/central.nsi")"

  if [[ $WITH_AI -eq 1 ]]; then
    local ai_feat
    ai_feat="$(detect_ai_feature)"
    note "building Windows -ai portable and smoke files (--features ${ai_feat}; no -ai installer)"
    if [[ $HOST_IS_WINDOWS -eq 1 ]]; then
      CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 \
        cargo build --release --locked --target x86_64-pc-windows-msvc -p central-shell --features "$ai_feat"
    else
      CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 \
        cargo xwin build --release --locked --target x86_64-pc-windows-msvc -p central-shell --features "$ai_feat"
    fi
    cp "$built_exe" "$stage/Central/Central.exe"
    cp "$built_exe" "$WIN_OUT/${WIN_AI_SMOKE}"
    rm -f "$WIN_OUT/${WIN_AI_PORTABLE}"
    (cd "$stage" && "$bsdtar_bin" -a -cf "$(to_host_path "$REPO_ROOT/$WIN_OUT/${WIN_AI_PORTABLE}")" Central/Central.exe Central/LICENSE Central/README.txt)
  fi

  rm -rf "$stage"
  trap - RETURN
  record_commit
  make_platform_dirs
  note "built $WIN_OUT/${WIN_INSTALL}, $WIN_OUT/${WIN_PORTABLE}, $WIN_OUT/${WIN_SMOKE}"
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
  for f in \
    "$ARCH_OUT/$ARCH_INSTALL" \
    "$ARCH_OUT/$ARCH_PORTABLE" \
    "$ARCH_OUT/$ARCH_SMOKE" \
    "$ARCH_OUT/$ARCH_AI_PORTABLE" \
    "$ARCH_OUT/$ARCH_AI_SMOKE" \
    "$WIN_OUT/$WIN_INSTALL" \
    "$WIN_OUT/$WIN_PORTABLE" \
    "$WIN_OUT/$WIN_SMOKE" \
    "$WIN_OUT/$WIN_AI_PORTABLE" \
    "$WIN_OUT/$WIN_AI_SMOKE"
  do
    [[ -f "$f" ]] && echo "$f"
  done
  if [[ $NO_DEB -eq 0 && -f "$DEB_OUT/$DEB_INSTALL" ]]; then
    echo "$DEB_OUT/$DEB_INSTALL"
  fi
  return 0
}

write_checksums() {
  local files f
  mapfile -t files < <(assets)
  [[ ${#files[@]} -gt 0 ]] || die "no release files in $OUT to checksum"
  : > "$OUT/SHA256SUMS"
  for f in "${files[@]}"; do
    (cd "$(dirname "$f")" && sha256sum "$(basename "$f")") >> "$OUT/SHA256SUMS"
  done
}

# Automated verification step (DEV.TST.050.101.BLD). Non-zero exit on any failure.
step_verify() {
  local files f failures=0
  mapfile -t files < <(assets)
  [[ ${#files[@]} -gt 0 ]] || die "verify: no release files in $OUT"

  write_checksums
  note "verify: checking SHA256SUMS (${#files[@]} files)"
  for f in "${files[@]}"; do
    local base expected actual
    base="$(basename "$f")"
    expected="$(awk -v name="$base" '$2 == name || $2 == "*" name { print $1; exit }' "$OUT/SHA256SUMS")"
    actual="$(sha256sum "$f" | awk '{ print $1 }')"
    if [[ -z "$expected" || "$expected" != "$actual" ]]; then
      note "FAIL: SHA256SUMS mismatch for $base"
      failures=$((failures + 1))
    fi
  done

  # Linux smoke binary checks (on Linux hosts).
  if [[ -f "$ARCH_OUT/$ARCH_SMOKE" && $HOST_IS_WINDOWS -eq 0 ]]; then
    note "verify: checking Linux smoke binary $ARCH_SMOKE"
    local got_ver expected_ver
    expected_ver="central ${APP_VERSION} (batch ${FILE_STAMP})"
    got_ver="$("$ARCH_OUT/$ARCH_SMOKE" --version 2>&1 || true)"
    if [[ "$got_ver" != "$expected_ver" ]]; then
      note "FAIL: $ARCH_SMOKE --version printed '$got_ver' (expected '$expected_ver')"
      failures=$((failures + 1))
    else
      note "OK: $ARCH_SMOKE --version -> $got_ver"
    fi

    local probe_dir paths_out
    probe_dir="$(mktemp -d)"
    paths_out="$(CENTRAL_DATA_DIR="$probe_dir" "$ARCH_OUT/$ARCH_SMOKE" --print-paths 2>&1 || true)"
    rm -rf "$probe_dir"
    if ! grep -Fq "vault=${probe_dir}" <<< "$paths_out"; then
      note "FAIL: $ARCH_SMOKE --print-paths did not honour CENTRAL_DATA_DIR"
      failures=$((failures + 1))
    else
      note "OK: $ARCH_SMOKE --print-paths honours CENTRAL_DATA_DIR"
    fi

    if command -v ldd >/dev/null 2>&1; then
      if ldd "$ARCH_OUT/$ARCH_SMOKE" 2>&1 | grep -q "not found"; then
        note "FAIL: ldd reports missing shared libraries on $ARCH_SMOKE"
        failures=$((failures + 1))
      else
        note "OK: ldd clean on $ARCH_SMOKE"
      fi
    fi

    if command -v file >/dev/null 2>&1; then
      if ! file "$ARCH_OUT/$ARCH_SMOKE" | grep -q "stripped"; then
        note "FAIL: $ARCH_SMOKE is not stripped"
        failures=$((failures + 1))
      else
        note "OK: $ARCH_SMOKE is stripped"
      fi
    fi
  fi

  if [[ -f "$DEB_OUT/$DEB_INSTALL" ]]; then
    note "verify: checking Debian package $DEB_INSTALL"
    if ! command -v dpkg-deb >/dev/null 2>&1; then
      note "FAIL: dpkg-deb not found; cannot inspect $DEB_INSTALL"
      failures=$((failures + 1))
    else
      if ! dpkg-deb --info "$DEB_OUT/$DEB_INSTALL" | grep -Fq ' Package: central-desktop'; then
        note "FAIL: $DEB_INSTALL control Package is not central-desktop"
        failures=$((failures + 1))
      fi
      if ! dpkg-deb --contents "$DEB_OUT/$DEB_INSTALL" | grep -q './usr/bin/central$'; then
        note "FAIL: $DEB_INSTALL does not install usr/bin/central"
        failures=$((failures + 1))
      else
        note "OK: $DEB_INSTALL contains usr/bin/central"
      fi
    fi
  fi

  # Windows smoke exe checks.
  if [[ -f "$WIN_OUT/$WIN_SMOKE" ]]; then
    note "verify: checking Windows exe $WIN_SMOKE"
    local forbidden_re='VCRUNTIME140\.dll|MSVCP140\.dll|api-ms-win-crt-.*\.dll|WebView2Loader\.dll'
    if [[ $HOST_IS_WINDOWS -eq 0 ]]; then
      if ! command -v llvm-readobj >/dev/null 2>&1; then
        note "FAIL: llvm-readobj not found (install llvm) to inspect $WIN_SMOKE"
        failures=$((failures + 1))
      else
        local pe_info
        pe_info="$(llvm-readobj --file-headers --coff-imports --coff-resources "$WIN_OUT/$WIN_SMOKE" 2>&1)"
        if ! grep -q "IMAGE_FILE_MACHINE_AMD64" <<< "$pe_info"; then
          note "FAIL: $WIN_SMOKE is not x86-64 (IMAGE_FILE_MACHINE_AMD64)"
          failures=$((failures + 1))
        fi
        if ! grep -q "IMAGE_SUBSYSTEM_WINDOWS_GUI" <<< "$pe_info"; then
          note "FAIL: $WIN_SMOKE does not use IMAGE_SUBSYSTEM_WINDOWS_GUI"
          failures=$((failures + 1))
        fi
        if grep -Eiq "$forbidden_re" <<< "$pe_info"; then
          note "FAIL: $WIN_SMOKE imports a forbidden DLL ($(grep -Eio "$forbidden_re" <<< "$pe_info" | sort -u | tr '\n' ' '))"
          failures=$((failures + 1))
        fi
        if ! grep -Eiq "RT_ICON|RT_GROUP_ICON|Type:.*ICON" <<< "$pe_info"; then
          note "FAIL: $WIN_SMOKE has no embedded icon resource"
          failures=$((failures + 1))
        fi
        note "OK: llvm-readobj PE/imports/icon checks run on $WIN_SMOKE"
      fi
    else
      # Native Windows host: use dumpbin when on PATH, otherwise warn.
      if command -v dumpbin >/dev/null 2>&1; then
        local pe_hdr pe_imp win_smoke_host
        win_smoke_host="$(to_host_path "$REPO_ROOT/$WIN_OUT/$WIN_SMOKE")"
        pe_hdr="$(MSYS_NO_PATHCONV=1 dumpbin -headers "$win_smoke_host" 2>&1 || true)"
        pe_imp="$(MSYS_NO_PATHCONV=1 dumpbin -imports "$win_smoke_host" 2>&1 || true)"
        if ! grep -qi "machine (x64)" <<< "$pe_hdr"; then
          note "FAIL: $WIN_SMOKE is not x64"
          failures=$((failures + 1))
        fi
        if ! grep -qi "Windows GUI" <<< "$pe_hdr"; then
          note "FAIL: $WIN_SMOKE does not use Windows GUI subsystem"
          failures=$((failures + 1))
        fi
        if grep -Eiq "$forbidden_re" <<< "$pe_imp"; then
          note "FAIL: $WIN_SMOKE imports a forbidden DLL"
          failures=$((failures + 1))
        fi
        if ! grep -qi "Resource Directory" <<< "$pe_hdr"; then
          note "FAIL: $WIN_SMOKE has no resource directory (icon/VERSIONINFO)"
          failures=$((failures + 1))
        fi
        note "OK: dumpbin PE/imports/resources checks run on $WIN_SMOKE"
      else
        note "warning: dumpbin not on PATH; skipping PE header/import check on $WIN_SMOKE (run from VS Developer Prompt to enable)"
      fi
    fi
  fi

  # Windows NSIS installer checks.
  if [[ -f "$WIN_OUT/$WIN_INSTALL" ]]; then
    note "verify: checking Windows installer $WIN_INSTALL"
    local magic
    magic="$(head -c 2 "$WIN_OUT/$WIN_INSTALL" 2>/dev/null || true)"
    if [[ "$magic" != "MZ" ]]; then
      note "FAIL: $WIN_INSTALL is not a PE executable (missing MZ header)"
      failures=$((failures + 1))
    fi
    local sevenz_bin
    if ! sevenz_bin="$(find_7z)"; then
      note "FAIL: 7z not found; install 7zip ('sudo pacman -S 7zip' on Arch, 'winget install 7zip.7zip' on Windows)"
      failures=$((failures + 1))
    else
      local inst_list
      inst_list="$("$sevenz_bin" l -slt "$(to_host_path "$REPO_ROOT/$WIN_OUT/$WIN_INSTALL")" 2>&1 || true)"
      local req
      for req in Central.exe LICENSE README.txt; do
        if ! grep -Fq "Path = ${req}" <<< "$inst_list"; then
          note "FAIL: $WIN_INSTALL does not contain ${req}"
          failures=$((failures + 1))
        fi
      done
      if [[ -f "$WIN_OUT/$WIN_SMOKE" ]]; then
        local ext_dir ext_hash smoke_hash
        ext_dir="$(mktemp -d)"
        "$sevenz_bin" x -y "-o$(to_host_path "$ext_dir")" "$(to_host_path "$REPO_ROOT/$WIN_OUT/$WIN_INSTALL")" Central.exe >/dev/null 2>&1 || true
        if [[ ! -f "$ext_dir/Central.exe" ]]; then
          note "FAIL: could not extract Central.exe from $WIN_INSTALL"
          failures=$((failures + 1))
        else
          ext_hash="$(sha256sum "$ext_dir/Central.exe" | awk '{ print $1 }')"
          smoke_hash="$(sha256sum "$WIN_OUT/$WIN_SMOKE" | awk '{ print $1 }')"
          if [[ "$ext_hash" != "$smoke_hash" ]]; then
            note "FAIL: Central.exe inside $WIN_INSTALL ($ext_hash) differs from $WIN_SMOKE ($smoke_hash)"
            failures=$((failures + 1))
          else
            note "OK: $WIN_INSTALL contains exact Central.exe ($smoke_hash), LICENSE, README.txt"
          fi
        fi
        rm -rf "$ext_dir"
      fi
    fi
  fi

  # Windows portable zip checks.
  if [[ -f "$WIN_OUT/$WIN_PORTABLE" ]]; then
    note "verify: checking Windows portable zip $WIN_PORTABLE"
    local bsdtar_bin zip_entries expected_zip
    bsdtar_bin="$(find_bsdtar)" || die "bsdtar not found to inspect $WIN_PORTABLE"
    zip_entries="$("$bsdtar_bin" -tf "$(to_host_path "$REPO_ROOT/$WIN_OUT/$WIN_PORTABLE")" | tr -d '\r' | sed 's|^\./||' | grep -v '/$' | sort)"
    expected_zip="$(printf '%s\n' "Central/Central.exe" "Central/LICENSE" "Central/README.txt" | sort)"
    if [[ "$zip_entries" != "$expected_zip" ]]; then
      note "FAIL: $WIN_PORTABLE entries differ from expected:"
      note "  got:      $(echo "$zip_entries" | tr '\n' ' ')"
      note "  expected: $(echo "$expected_zip" | tr '\n' ' ')"
      failures=$((failures + 1))
    else
      note "OK: $WIN_PORTABLE lists exact Central/Central.exe, Central/LICENSE, Central/README.txt"
    fi
  fi

  if [[ $failures -gt 0 ]]; then
    die "verify failed with ${failures} error(s)"
  fi
  note "verify: all checks passed"
}

write_notes() {
  local short="${TARGET:0:7}"
  local trace_block=""
  if [[ -n "$TRACE_NOTE" ]]; then
    trace_block="${TRACE_NOTE}

"
  fi
  local deb_row="" ai_rows=""
  if release_includes_deb_asset; then
    deb_row="| Debian / Ubuntu | \`${DEB_INSTALL}\` | **INSTALL** — \`central-desktop\` (.deb, ubuntu:22.04 glibc) |
"
  fi
  if [[ -f "$WIN_OUT/$WIN_AI_PORTABLE" || -f "$ARCH_OUT/$ARCH_AI_PORTABLE" ]]; then
    ai_rows="| Windows (AI) | \`${WIN_AI_PORTABLE}\` | **PORTABLE** zip with AI plugin |
| Windows (AI) | \`${WIN_AI_SMOKE}\` | **SMOKE** exe with AI plugin |
| Arch / Omarchy (AI) | \`${ARCH_AI_PORTABLE}\` | **PORTABLE** tarball with AI plugin |
| Arch / Omarchy (AI) | \`${ARCH_AI_SMOKE}\` | **SMOKE** binary with AI plugin |
"
  fi
  cat > "$OUT/NOTES.md" <<EOF
**${APP_NAME}** app version **${APP_VERSION}** — release **${FILE_STAMP}** (channel \`${CHANNEL}\`) — commit \`${short}\` (${TARGET}).

${trace_block}Windows 11: download **\`${WIN_INSTALL}\`** (per-user installer, no admin prompt). Because this build is not code-signed yet, Windows SmartScreen will show "Windows protected your PC" — click **More info**, then **Run anyway** (check \`SHA256SUMS\` first).
Arch / Omarchy: pacman package \`${PACMAN_PKGNAME}\`; installed command \`${BINARY_NAME}\` (launcher **Central**).
Built $(date -u +%Y-%m-%dT%H:%MZ). Draft until someone presses Publish; publishing creates the tag \`${GH_TAG}\`.

| Platform | File | What it is |
| --- | --- | --- |
| Windows 11 | \`${WIN_INSTALL}\` | **INSTALL** — per-user installer (recommended download) |
| Windows 11 | \`${WIN_PORTABLE}\` | **PORTABLE** zip (\`Central/Central.exe\`, \`LICENSE\`, \`README.txt\`) |
| Windows 11 | \`${WIN_SMOKE}\` | **SMOKE** exe (no install) |
| Arch / Omarchy | \`${ARCH_INSTALL}\` | **INSTALL** — \`${PACMAN_PKGNAME}\` |
| Arch / Omarchy | \`${ARCH_PORTABLE}\` | **PORTABLE** tarball |
| Arch / Omarchy | \`${ARCH_SMOKE}\` | **SMOKE** binary |
${deb_row}${ai_rows}| macOS | none yet | see \`packaging/macos/\` |
| Android | none yet | see \`packaging/android/\` |
| iOS | none yet | see \`packaging/ios/\` |
| Docker | none yet | see \`packaging/docker/\` |
| Web | none yet | see \`packaging/web/\` |
| All | \`SHA256SUMS\` | Checksums for every file above |

Smoke test: see \`docs/testing/release-smoke.md\` and \`docs/releases.md\`.
EOF
}

step_draft() {
  command -v gh >/dev/null || die "gh (GitHub CLI) not found"
  make_platform_dirs
  mapfile -t files < <(assets)
  [[ ${#files[@]} -gt 0 ]] || die "nothing to upload in $OUT; run the build or windows step first"
  if [[ -f "$ARCH_OUT/${ARCH_PORTABLE}" && ! -f "$ARCH_OUT/${ARCH_INSTALL}" ]]; then
    note "warning: no pacman package in this release (${ARCH_INSTALL})"
  fi
  if [[ -f "$OUT/COMMIT" && "$(cat "$OUT/COMMIT")" != "$TARGET" ]]; then
    die "$OUT was built from $(cut -c1-7 "$OUT/COMMIT"), but HEAD is ${TARGET:0:7}; rebuild first"
  fi

  write_checksums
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

# Split-host upload (CNTRL-F-001 decision 11): adds local platform files to an existing
# draft only if the draft's target commit equals HEAD, then rewrites SHA256SUMS and
# NOTES.md over every file on the draft.
step_upload() {
  command -v gh >/dev/null || die "gh (GitHub CLI) not found"
  local files
  mapfile -t files < <(assets)
  [[ ${#files[@]} -gt 0 ]] || die "upload: no local files in $OUT; run windows or build first"
  if [[ -f "$OUT/COMMIT" && "$(cat "$OUT/COMMIT")" != "$TARGET" ]]; then
    die "upload: $OUT was built from $(cut -c1-7 "$OUT/COMMIT"), but HEAD is ${TARGET:0:7}"
  fi

  local meta is_draft draft_target
  meta="$(gh release view "$GH_TAG" --json isDraft,targetCommitish 2>/dev/null)" \
    || die "upload: draft ${GH_TAG} does not exist yet; create it first with 'scripts/release.sh ${FILE_STAMP} --no-windows'"
  is_draft="$(jq -r '.isDraft' <<< "$meta" 2>/dev/null || gh release view "$GH_TAG" --json isDraft --jq .isDraft)"
  draft_target="$(jq -r '.targetCommitish' <<< "$meta" 2>/dev/null || gh release view "$GH_TAG" --json targetCommitish --jq .targetCommitish)"
  [[ "$is_draft" == "true" ]] || die "upload: ${GH_TAG} is already published; never modify a published release"
  if [[ "$draft_target" != "$TARGET" ]]; then
    die "upload: draft ${GH_TAG} targets ${draft_target:0:7}, but local HEAD is ${TARGET:0:7}; check out the same commit first"
  fi

  note "upload: uploading ${#files[@]} file(s) to draft ${GH_TAG}"
  gh release upload "$GH_TAG" "${files[@]}" --clobber

  local tmp all_f
  tmp="$(mktemp -d)"
  trap 'rm -rf "${tmp:-}"' RETURN
  gh release download "$GH_TAG" -D "$tmp"
  : > "$OUT/SHA256SUMS"
  for all_f in $(find "$tmp" -maxdepth 1 -type f ! -name SHA256SUMS -printf '%f\n' | sort); do
    (cd "$tmp" && sha256sum "$all_f") >> "$OUT/SHA256SUMS"
  done
  write_notes
  gh release upload "$GH_TAG" "$OUT/SHA256SUMS" --clobber
  gh release edit "$GH_TAG" --notes-file "$OUT/NOTES.md" >/dev/null
  rm -rf "$tmp"
  trap - RETURN
  note "upload: updated ${GH_TAG} with unified SHA256SUMS and notes"
}

# Production promotion (CNTRL-F-001 decisions 13 & 14; DEV.OPS.100.201.BLD).
# Copies a smoke-tested batch byte-for-byte into the production SemVer draft; never rebuilds.
step_promote() {
  [[ -n "$BUILD_STAMP" ]] || die "promote requires --build-stamp <vYY.MM.DDbN>"
  local batch="${BUILD_STAMP%%+*}"
  local src_dir cleanup_src=0
  if [[ -n "${RELEASE_PROMOTE_FROM:-}" ]]; then
    src_dir="$RELEASE_PROMOTE_FROM"
    [[ -d "$src_dir" ]] || die "RELEASE_PROMOTE_FROM directory not found: $src_dir"
  else
    command -v gh >/dev/null || die "gh (GitHub CLI) not found"
    src_dir="$(mktemp -d)"
    cleanup_src=1
    note "promote: downloading batch ${batch} from GitHub release"
    gh release download "$batch" -D "$src_dir"
  fi
  if [[ $cleanup_src -eq 1 ]]; then
    trap 'rm -rf "${src_dir:-}"' RETURN
  fi

  [[ -f "$src_dir/SHA256SUMS" ]] || die "promote: missing SHA256SUMS in batch ${batch}"
  note "promote: verifying batch ${batch} checksums"
  (cd "$src_dir" && sha256sum -c SHA256SUMS >&2) \
    || die "promote: SHA256SUMS verification failed for batch ${batch}"

  local batch_smoke="$src_dir/Central-${batch}-SMOKE-binary"
  [[ -f "$batch_smoke" ]] || die "promote: missing Linux smoke binary Central-${batch}-SMOKE-binary"
  chmod +x "$batch_smoke"
  local got_ver expected_ver
  expected_ver="central ${VER} (batch ${batch})"
  got_ver="$("$batch_smoke" --version 2>&1 || true)"
  if [[ "$got_ver" != "$expected_ver" ]]; then
    die "promote: batch smoke binary reported '${got_ver}', expected '${expected_ver}' (rebuild after bumping version to ${VER})"
  fi
  note "promote: verified smoke binary -> ${got_ver}"

  rm -rf "$OUT"
  mkdir -p "$ARCH_OUT" "$DEB_OUT" "$WIN_OUT"
  local f base new_name dest_dir promoted_files=()
  : > "$OUT/SHA256SUMS"
  for f in $(find "$src_dir" -maxdepth 1 -type f ! -name SHA256SUMS ! -name NOTES.md -printf '%f\n' | sort); do
    base="$f"
    new_name="${base/Central-${batch}-/Central-${FILE_STAMP}-}"
    if [[ "$base" == "central-${batch}-amd64.deb" ]]; then
      new_name="central-${FILE_STAMP}-amd64.deb"
      dest_dir="$DEB_OUT"
    elif [[ "$new_name" == *"-win11-"* ]]; then
      dest_dir="$WIN_OUT"
    elif [[ "$new_name" == *"-amd64.deb" ]]; then
      dest_dir="$DEB_OUT"
    else
      dest_dir="$ARCH_OUT"
    fi
    cp -p "$src_dir/$base" "$dest_dir/$new_name"
    (cd "$dest_dir" && sha256sum "$new_name") >> "$OUT/SHA256SUMS"
    promoted_files+=("$dest_dir/$new_name")
  done
  [[ ${#promoted_files[@]} -gt 0 ]] || die "promote: no batch files copied from ${src_dir}"

  make_platform_dirs
  APP_VERSION="$VER"
  write_notes

  if [[ $cleanup_src -eq 1 ]]; then
    rm -rf "$src_dir"
    trap - RETURN
  fi

  if [[ $DRY_RUN -eq 1 ]]; then
    note "promote: dry run complete; promoted ${#promoted_files[@]} file(s) into $OUT"
    printf '%s\n' "${promoted_files[@]}"
    return 0
  fi

  command -v gh >/dev/null || die "gh (GitHub CLI) not found"
  promoted_files+=("$OUT/SHA256SUMS")
  local state
  state="$(gh release view "$GH_TAG" --json isDraft --jq 'if .isDraft then "draft" else "published" end' 2>/dev/null || echo none)"
  case "$state" in
    published)
      die "${GH_TAG} is already published; never rebuild a published release" ;;
    draft)
      [[ $FORCE -eq 1 ]] || die "a draft for ${GH_TAG} already exists; pass --force to replace its files"
      gh release edit "$GH_TAG" --draft --prerelease=false --title "$GH_TAG" --target "$TARGET" --notes-file "$OUT/NOTES.md" >/dev/null
      gh release upload "$GH_TAG" "${promoted_files[@]}" --clobber ;;
    none)
      gh release create "$GH_TAG" "${promoted_files[@]}" --draft \
        --title "$GH_TAG" --target "$TARGET" --notes-file "$OUT/NOTES.md" >/dev/null ;;
  esac
  note "production draft ready (non-prerelease): $(gh release view "$GH_TAG" --json url --jq .url)"
}

case "$STEP" in
  build) step_build ;;
  package) step_package ;;
  deb) step_deb ;;
  windows)
    step_windows
    maybe_upload_after_windows
    ;;
  verify) step_verify ;;
  draft) step_draft ;;
  upload) step_upload ;;
  promote) step_promote ;;
  all)
    step_build
    if [[ $NO_PKG -eq 1 ]]; then note "skipping pacman package (--no-pkg)"; else step_package; fi
    if [[ $NO_DEB -eq 1 ]]; then note "skipping Debian package (--no-deb)"; else step_deb; fi
    if [[ $NO_WINDOWS -eq 1 ]]; then note "skipping Windows build (--no-windows)"; else step_windows; fi
    step_verify
    if [[ $DRY_RUN -eq 1 ]]; then
      note "dry run: files are in $OUT, nothing uploaded"
      assets
    elif [[ $NO_UPLOAD -eq 1 ]]; then
      note "skipping GitHub upload (--no-upload); run draft when ready"
      assets
    elif ! command -v gh >/dev/null 2>&1; then
      note "skipping GitHub upload (gh not found); install gh and run 'gh auth login', or pass --no-upload"
      assets
    elif ! gh_auth_ok; then
      note "skipping GitHub upload (gh auth status failed); run 'gh auth login' or pass --no-upload"
      assets
    else
      step_draft
    fi
    ;;
esac
