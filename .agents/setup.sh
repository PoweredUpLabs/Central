#!/usr/bin/env bash
# Idempotent, non-interactive cloud environment setup for Central.
# Invoked automatically by .agents/environment.json from the repository root.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

# Ensure non-interactive shells load ~/.bashrc exports and have Cargo on PATH.
if [ -f "$HOME/.bashrc" ]; then
  sed -i '/case \$- in/,/esac/d' "$HOME/.bashrc" 2>/dev/null || true
  grep -qxF 'export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"' "$HOME/.bashrc" \
    || echo 'export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"' >> "$HOME/.bashrc"
fi
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

# Install native Linux dependencies required by Slint, graphics, OpenSSL, and release scripts.
APT_PKGS=(
  libxcb-render0-dev
  libxcb-shape0-dev
  libxcb-xfixes0-dev
  libxkbcommon-dev
  libssl-dev
  libpango1.0-dev
  libx11-dev
  libxcursor-dev
  libxrandr-dev
  libxi-dev
  libgl1-mesa-dev
  libfontconfig1-dev
  pkg-config
  librsvg2-bin
)
if command -v apt-get >/dev/null 2>&1; then
  if ! dpkg -s "${APT_PKGS[@]}" >/dev/null 2>&1; then
    sudo DEBIAN_FRONTEND=noninteractive apt-get update
    sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${APT_PKGS[@]}"
  fi
fi

# Install the Rust toolchain and components pinned in rust-toolchain.toml.
if command -v rustup >/dev/null 2>&1; then
  rustup install --no-self-update
else
  echo "error: rustup not found on PATH" >&2
  exit 1
fi

# Install cargo-deny for `cargo deny check licenses` (fast verified binary on x86_64 Linux,
# falling back to `cargo install --locked` elsewhere).
if ! command -v cargo-deny >/dev/null 2>&1; then
  CARGO_BIN_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"
  mkdir -p "$CARGO_BIN_DIR"
  CARGO_DENY_VERSION="0.22.3"
  CARGO_DENY_SHA256="f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c"
  installed_prebuilt=0
  if [ "$(uname -s)" = "Linux" ] && [ "$(uname -m)" = "x86_64" ] && command -v curl >/dev/null 2>&1; then
    tmp_dir="$(mktemp -d)"
    tarball="$tmp_dir/cargo-deny.tar.gz"
    url="https://github.com/EmbarkStudios/cargo-deny/releases/download/${CARGO_DENY_VERSION}/cargo-deny-${CARGO_DENY_VERSION}-x86_64-unknown-linux-musl.tar.gz"
    if curl -fsSL "$url" -o "$tarball" \
      && echo "${CARGO_DENY_SHA256}  ${tarball}" | sha256sum -c - >/dev/null 2>&1 \
      && tar -xzf "$tarball" -C "$tmp_dir" \
      && install -m 0755 "$tmp_dir/cargo-deny-${CARGO_DENY_VERSION}-x86_64-unknown-linux-musl/cargo-deny" "$CARGO_BIN_DIR/cargo-deny"; then
      installed_prebuilt=1
    fi
    rm -rf "$tmp_dir"
  fi
  if [ "$installed_prebuilt" -ne 1 ]; then
    cargo install cargo-deny --locked
  fi
fi

# Pre-fetch workspace crates so subsequent builds/tests start warm.
cargo fetch --locked
