#!/usr/bin/env bash
# Build release-stamp + central-shell and assemble the .deb inside ubuntu:22.04 (glibc 2.35).
# Invoked by scripts/release.sh step_deb via podman/docker; do not run on Arch hosts.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

FILE_STAMP="${FILE_STAMP:-${CENTRAL_RELEASE_STAMP:-}}"
[[ -n "$FILE_STAMP" ]] || { echo "container-build: FILE_STAMP not set" >&2; exit 1; }
[[ -n "${RELEASE_COMMIT:-}" ]] || { echo "container-build: RELEASE_COMMIT not set" >&2; exit 1; }

export DEBIAN_FRONTEND=noninteractive
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target/deb-ubuntu2204}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export RELEASE_BUILD_STAMP="${RELEASE_BUILD_STAMP:-${BUILD_STAMP:-}}"
export RELEASE_CHANNEL="${RELEASE_CHANNEL:-staging}"

DEB_STAMP="${STAMP:-${FILE_STAMP}}"

apt-get update -qq
apt-get install -y -qq --no-install-recommends \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libssl-dev libpango1.0-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libgl1-mesa-dev libfontconfig1-dev pkg-config \
  librsvg2-bin curl ca-certificates build-essential binutils \
  dpkg-dev

if ! command -v cargo >/dev/null 2>&1; then
  toolchain="$(awk -F'"' '/^channel = / { print $2; exit }' rust-toolchain.toml)"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain "${toolchain}"
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

mkdir -p "${REPO_ROOT}/${CARGO_TARGET_DIR}"

echo "container-build: compiling release-stamp and central-shell in ${CARGO_TARGET_DIR} (batch ${FILE_STAMP})" >&2
RUSTUP_NO_UPDATE=1 cargo build --release --locked -p db-core --bin release-stamp
CENTRAL_RELEASE_STAMP="${FILE_STAMP}" RUSTUP_NO_UPDATE=1 \
  cargo build --release --locked -p central-shell

export RELEASE_DEB_BINARY="${REPO_ROOT}/${CARGO_TARGET_DIR}/release/central-shell"
exec "${REPO_ROOT}/scripts/release.sh" deb "${DEB_STAMP}"