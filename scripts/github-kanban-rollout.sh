#!/usr/bin/env bash
# GitHub Projects ↔ Grok rollout helper (run on Joshua's machine with user gh + project scope).
# Usage: ./scripts/github-kanban-rollout.sh [CT-118_issue_number]
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

OWNER="PoweredUpLabs"
PROJECT_NUMBER=1
REPO="${OWNER}/Central"
ISSUE_CT118="${1:-152}"

export CENTRAL_GITHUB_TOKEN="${CENTRAL_GITHUB_TOKEN:-$(gh auth token)}"

if ! command -v mise >/dev/null 2>&1; then
  echo "mise not found; install mise or run: mise x rust@1.100.1 -- cargo build ..." >&2
  exit 1
fi

echo "==> gh auth"
gh auth status -h github.com

echo "==> build central-github-kanban (if missing)"
BIN="$REPO_ROOT/target/release/central-github-kanban"
if [[ ! -x "$BIN" ]]; then
  mise x rust@1.100.1 -- cargo build -p conn-github-projects --release
fi

link_ct_issue() {
  local ISSUE="$1" CT="$2"
  local BODY
  BODY="$(gh issue view "$ISSUE" -R "$REPO" --json body -q .body)"
  if printf '%s' "$BODY" | grep -q 'central-cursor-task:'; then
    echo "#$ISSUE already has central-cursor-task footer"
    return 0
  fi
  printf '%s\n\ncentral-cursor-task: %s\n' "$BODY" "$CT" \
    | gh issue edit "$ISSUE" -R "$REPO" --body-file -
  echo "linked #$ISSUE → $CT"
}

echo "==> remove proof footer on #129 (CT-114), if present"
BODY129="$(gh issue view 129 -R "$REPO" --json body -q .body)"
if printf '%s' "$BODY129" | grep -q '^central-cursor-task: CT-114$'; then
  printf '%s' "$BODY129" | sed '/^central-cursor-task: CT-114$/d' \
    | gh issue edit 129 -R "$REPO" --body-file -
  echo "removed CT-114 footer from #129"
else
  echo "#129: no CT-114 footer (ok)"
fi

echo "==> write grok-tasks.json (13-row coordinator export)"
cat > grok-tasks.json <<'EOF'
[
  {
    "key": "CT-114",
    "title": "Kanban–GitHub Projects sync",
    "status_id": "done",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-117",
    "title": "GitHub Projects SoT rollout",
    "status_id": "done",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-115",
    "title": "GPU Whisper 0.0.2",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-116",
    "title": "Voice staging manual checklist",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-113",
    "title": "CNTRL prefix and Projects board",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-112",
    "title": "Figma staging-review-production workflow",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-110",
    "title": "CNTRL issue prefix and Projects board",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-107",
    "title": "Test Wave G staging on Omarchy",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-73",
    "title": "Anytype 1:1 object database MVP plan",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-5",
    "title": "Try the live vault shell on Win11",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-13",
    "title": "Wireframe every v4 Dewey component in a new Figma file",
    "status_id": "review",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-118",
    "title": "GitHub Projects first pull",
    "status_id": "doing",
    "cntrl_id": null,
    "github_issue_number": null
  },
  {
    "key": "CT-47",
    "title": "Fix bugs logged after sprint 33",
    "status_id": "to-do",
    "cntrl_id": null,
    "github_issue_number": null
  }
]
EOF
jq -e 'length == 13' grok-tasks.json >/dev/null

echo "==> CT-118 issue #$ISSUE_CT118: add to board + footer"
gh issue view "$ISSUE_CT118" -R "$REPO" --json number,title >/dev/null
gh project item-add "$PROJECT_NUMBER" --owner "$OWNER" \
  --url "https://github.com/${REPO}/issues/${ISSUE_CT118}" 2>/dev/null || true
link_ct_issue "$ISSUE_CT118" CT-118

echo "==> pull board + export unified"
"$BIN" pull --owner "$OWNER" --project-number "$PROJECT_NUMBER" --out kanban-pull.json
"$BIN" export-unified --github kanban-pull.json --out kanban-unified.json

CNTRL="$(jq -r --argjson n "$ISSUE_CT118" '.[] | select(.github_issue_number == $n) | .cntrl_id' kanban-unified.json)"
jq --argjson n "$ISSUE_CT118" --arg c "${CNTRL:-null}" '
  map(if .key == "CT-118" then
    . + {
      github_issue_number: $n,
      cntrl_id: (if $c == "null" or $c == "" then null else $c end)
    }
  else . end)
' grok-tasks.json > grok-tasks.tmp.json && mv grok-tasks.tmp.json grok-tasks.json

echo "==> reconcile"
"$BIN" reconcile \
  --github kanban-pull.json --grok grok-tasks.json --out kanban-reconcile.json

echo ""
echo "=== Summary ==="
echo "CT-118 grok row:"
jq '.[] | select(.key == "CT-118")' grok-tasks.json
echo ""
echo "CT-118 reconcile row:"
jq '.[] | select(.cursor_task_key == "CT-118")' kanban-reconcile.json
echo ""
echo "Linked issues: $(jq '[.[] | select(.cursor_task_key != null)] | length' kanban-reconcile.json)"
echo "Grok mismatches (apply propose in tracker):"
jq '.[] | select(.notes | contains("behind")) | {ct: .cursor_task_key, gh: .github_status, propose: .proposed_grok_status_id}' kanban-reconcile.json
echo ""
echo "Next: In GitHub Project Central #1, set issue #$ISSUE_CT118 Status (Doing/Done) — GitHub is SoT."
echo "Then re-run: CENTRAL_GITHUB_TOKEN=\$(gh auth token) $BIN pull ... && $BIN reconcile ..."