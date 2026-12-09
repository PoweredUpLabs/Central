#!/usr/bin/env bash
# Rename open GitHub issues from CEN- to CNTRL- (titles + body cross-refs).
#
# Runbook: docs/issue-tracking/cntrl-prefix-and-board.md
#
#   scripts/cntrl-rename-issues.sh              # dry-run (default)
#   scripts/cntrl-rename-issues.sh --apply      # write changes via gh issue edit
#   scripts/cntrl-rename-issues.sh -R owner/repo --limit 200
#
# Requires: gh, python3, and a user OAuth token with repo issue write access.
# Projects board setup is separate (needs gh auth refresh -s project).

set -euo pipefail

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-2}"
}

die() { echo "cntrl-rename: $*" >&2; exit 1; }
note() { echo "cntrl-rename: $*" >&2; }

REPO="PoweredUpLabs/Central"
LIMIT=200
APPLY=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --apply) APPLY=1; shift ;;
    -R|--repo) REPO="${2:-}"; shift 2 ;;
    --limit) LIMIT="${2:-}"; shift 2 ;;
    -h|--help) usage 0 ;;
    *) die "unknown argument: $1 (try --help)" ;;
  esac
done

command -v gh >/dev/null 2>&1 || die "gh not found"
command -v python3 >/dev/null 2>&1 || die "python3 not found"

if ! gh auth status >/dev/null 2>&1; then
  die "gh is not logged in; run: gh auth login"
fi

ISSUES_JSON="$(mktemp)"
trap 'rm -f "$ISSUES_JSON"' EXIT

gh issue list -R "$REPO" --state open --limit "$LIMIT" --json number,title,body \
  >"$ISSUES_JSON" || die "gh issue list failed (check -R and token repo scope)"

export ISSUES_JSON REPO APPLY
python3 - <<'PY'
import json
import os
import re
import subprocess
import sys

issues_path = os.environ["ISSUES_JSON"]
repo = os.environ["REPO"]
apply = os.environ.get("APPLY", "0") == "1"

issues = json.load(open(issues_path, encoding="utf-8"))

title_re = re.compile(r"^CEN-")
# Work-item IDs in bodies: CNTRL-{F|B|T}-NNN with optional regression .N
body_ref_re = re.compile(r"\bCEN-([A-Z]-\d+(?:\.\d+)?)")


def transform(title: str, body: str | None) -> tuple[str, str, bool]:
    body = body or ""
    new_title = title_re.sub("CNTRL-", title)
    new_body = body_ref_re.sub(r"CNTRL-\1", body)
    changed = new_title != title or new_body != body
    refs = len(body_ref_re.findall(body))
    return new_title, new_body, changed


would_change = 0
applied = 0
failed = 0
skipped = 0

print(f"{'mode':<8} {'issue':<8} {'body_refs':<10} old_title -> new_title")
print("-" * 100)

for item in sorted(issues, key=lambda i: i["number"]):
    num = item["number"]
    title = item["title"]
    body = item.get("body") or ""
    new_title, new_body, changed = transform(title, body)
    refs = len(body_ref_re.findall(body))

    if not changed:
        skipped += 1
        continue

    would_change += 1
    mode = "APPLY" if apply else "DRY-RUN"
    print(f"{mode:<8} #{num:<7} {refs:<10} {title}")
    if new_title != title:
        print(f"{'':8}          -> {new_title}")

    if apply:
        proc = subprocess.run(
            [
                "gh",
                "issue",
                "edit",
                str(num),
                "-R",
                repo,
                "--title",
                new_title,
                "--body",
                new_body,
            ],
            capture_output=True,
            text=True,
        )
        if proc.returncode == 0:
            applied += 1
        else:
            failed += 1
            err = (proc.stderr or proc.stdout or "").strip()
            print(f"{'':8} ERROR: {err}", file=sys.stderr)

print("-" * 100)
if apply:
    note = f"applied={applied} failed={failed} skipped_unchanged={skipped} total_open={len(issues)}"
    print(note)
    if failed:
        sys.exit(1)
else:
    print(
        f"dry-run: would_update={would_change} skipped_unchanged={skipped} "
        f"total_open={len(issues)} (pass --apply to write)"
    )
PY

if [[ "$APPLY" -eq 1 ]]; then
  note "verify with: gh issue list -R $REPO --state open --limit $LIMIT --json number,title"
fi