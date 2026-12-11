#!/usr/bin/env bash
# Print the workspace crates a pull request changed, one package name per line.
#
#   scripts/ci/changed-crates.sh <base-ref> [<head-ref>]
#
# A file belongs to the workspace member whose folder holds it (the deepest one
# wins). Files outside every member (docs, workflows, the root Cargo.toml, ...)
# map to no crate: the repo gate tests in db-core cover docs drift, and the full
# run on every push to staging covers the rest. Used by
# .github/workflows/pr-checks.yml (Dewey: ENG.OPS.020.202.BLD), which tests only
# the crates a PR touched until 0.1.0 (AGENTS.md section 4).

set -euo pipefail

base="${1:?usage: changed-crates.sh <base-ref> [<head-ref>]}"
head="${2:-HEAD}"
root="$(git rev-parse --show-toplevel)"

# Member folders relative to the repo root, with their package names.
members="$(cargo metadata --no-deps --format-version 1 --manifest-path "$root/Cargo.toml" |
  jq -r --arg root "$root/" '.packages[] |
    "\(.manifest_path | ltrimstr($root) | sub("/?Cargo.toml$"; ""))\t\(.name)"')"

git -C "$root" diff --name-only "$(git -C "$root" merge-base "$base" "$head")" "$head" |
  while IFS= read -r file; do
    best_dir=""
    best_name=""
    while IFS=$'\t' read -r dir name; do
      [[ -z "$dir" ]] && continue
      if [[ "$file" == "$dir/"* && ${#dir} -gt ${#best_dir} ]]; then
        best_dir="$dir"
        best_name="$name"
      fi
    done <<<"$members"
    [[ -n "$best_name" ]] && echo "$best_name"
  done | sort -u
