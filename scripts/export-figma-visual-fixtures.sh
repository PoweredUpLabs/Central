#!/usr/bin/env bash
# DEV.TST.060.301 — export Figma reference frames into testing/fixtures/visual/
# Requires FIGMA_ACCESS_TOKEN in the environment (never commit the token).

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MANIFEST="$ROOT/testing/fixtures/visual/figma-frames.json"
OUT_ROOT="$ROOT/testing/fixtures/visual/figma"

if [[ -z "${FIGMA_ACCESS_TOKEN:-}" ]]; then
  echo "FIGMA_ACCESS_TOKEN is required" >&2
  exit 1
fi

if ! command -v jq >/dev/null 2>&1; then
  echo "jq is required" >&2
  exit 1
fi

FILE_KEY="$(jq -r '.file_key' "$MANIFEST")"

export_frame_png() {
  local screen="$1"
  local profile="$2"
  local node_id="$3"
  local scale="$4"
  if [[ -z "$node_id" ]]; then
    echo "skip $screen/$profile (empty node_id — fill figma-frames.json)" >&2
    return 0
  fi
  local dest="$OUT_ROOT/$screen/${profile}.png"
  mkdir -p "$(dirname "$dest")"
  local url
  url="$(
    curl -sS -H "X-Figma-Token: $FIGMA_ACCESS_TOKEN" \
      "https://api.figma.com/v1/images/${FILE_KEY}?ids=${node_id}&format=png&scale=${scale}" \
      | jq -r --arg id "$node_id" '.images[$id] // empty'
  )"
  if [[ -z "$url" ]]; then
    echo "Figma images API returned no URL for $screen/$profile ($node_id)" >&2
    return 1
  fi
  curl -sSL "$url" -o "$dest"
  echo "wrote $dest"
}

# Layer geometry: stub JSON array until node ids are wired; extend with GET /v1/files/:key/nodes.
write_empty_boxes() {
  local screen="$1"
  local profile="$2"
  local dest="$OUT_ROOT/$screen/${profile}.boxes.json"
  mkdir -p "$(dirname "$dest")"
  if [[ ! -f "$dest" ]]; then
    echo '[]' >"$dest"
    echo "stub $dest"
  fi
}

while IFS= read -r screen; do
  while IFS= read -r profile; do
    node_id="$(jq -r --arg s "$screen" --arg p "$profile" '.screens[$s][$p].node_id' "$MANIFEST")"
    scale="$(jq -r --arg s "$screen" --arg p "$profile" '.screens[$s][$p].scale' "$MANIFEST")"
    export_frame_png "$screen" "$profile" "$node_id" "$scale"
    write_empty_boxes "$screen" "$profile"
  done < <(jq -r --arg s "$screen" '.screens[$s] | keys[]' "$MANIFEST")
done < <(jq -r '.screens | keys[]' "$MANIFEST")

echo "done (fill node_id fields in $MANIFEST for full exports)"