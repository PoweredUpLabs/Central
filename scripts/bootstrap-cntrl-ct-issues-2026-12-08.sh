#!/usr/bin/env bash
# Create CNTRL issues for CT rows lacking GitHub links (2026-12-08 alignment).
# Run on Omarchy with Joshua's user gh (not cloud App token).
set -euo pipefail

REPO="PoweredUpLabs/Central"
OWNER="PoweredUpLabs"
PROJECT=1

link_ct_issue() {
  local issue="$1" ct="$2"
  local body
  body="$(gh issue view "$issue" -R "$REPO" --json body -q .body)"
  if printf '%s' "$body" | grep -q 'central-cursor-task:'; then
    echo "#$issue already has footer"
    return 0
  fi
  printf '%s\n\ncentral-cursor-task: %s\n' "$body" "$ct" \
    | gh issue edit "$issue" -R "$REPO" --body-file -
}

add_to_project() {
  local issue="$1"
  gh project item-add "$PROJECT" --owner "$OWNER" \
    --url "https://github.com/${REPO}/issues/${issue}" || true
}

create_issue() {
  local title="$1" body="$2"
  gh issue create -R "$REPO" --title "$title" --body "$body"
}

echo "==> ACTION 1 — new CNTRL issues (next F/B/T per kind)"

# CT-5
create_issue "CNTRL-T-011: Try live vault shell on Win11" "$(cat <<'EOF'
## Dewey
ENG.VLT.310.232.COR

## Work item
CNTRL-T-011

Manual verification of the live vault shell on Windows 11.

central-cursor-task: CT-5
EOF
)"

# CT-13
create_issue "CNTRL-T-012: Wireframe v4 Dewey components in Figma" "$(cat <<'EOF'
## Dewey
SHL.DSN.010.001.DSK

## Work item
CNTRL-T-012

Wireframe every v4 Dewey component in a new Figma file.

central-cursor-task: CT-13
EOF
)"

# CT-47
create_issue "CNTRL-B-006: Fix bugs logged after sprint 33" "$(cat <<'EOF'
## Dewey
ENG.QAH.020.001.COR

## Work item
CNTRL-B-006

Triage and fix bugs logged after sprint 33.

central-cursor-task: CT-47
EOF
)"

# CT-73
create_issue "CNTRL-T-013: Anytype 1:1 object database MVP plan" "$(cat <<'EOF'
## Dewey
ENG.VLT.310.100.COR

## Work item
CNTRL-T-013

Planning doc: Anytype 1:1 object database MVP.

central-cursor-task: CT-73
EOF
)"

# CT-107
create_issue "CNTRL-T-014: Test Wave G staging on Omarchy" "$(cat <<'EOF'
## Dewey
ENG.DPL.310.001.COR

## Work item
CNTRL-T-014

Staging validation for Wave G on Omarchy.

central-cursor-task: CT-107
EOF
)"

# CT-112
create_issue "CNTRL-T-015: Figma staging-review-production workflow" "$(cat <<'EOF'
## Dewey
PLG.DSN.610.201.DSK

## Work item
CNTRL-T-015

Document and run Figma staging → review → production workflow.

central-cursor-task: CT-112
EOF
)"

# CT-115
create_issue "CNTRL-F-020: GPU Whisper STT 0.0.2" "$(cat <<'EOF'
## Dewey
AGT.DRW.210.502.DSK

## Work item
CNTRL-F-020

GPU Whisper speech-to-text 0.0.2 (see PR #150).

central-cursor-task: CT-115
EOF
)"

# CT-116
create_issue "CNTRL-T-016: Voice staging manual checklist" "$(cat <<'EOF'
## Dewey
AGT.DRW.210.502.DSK

## Work item
CNTRL-T-016

Manual voice staging checklist (see PR #149).

central-cursor-task: CT-116
EOF
)"

# CT-119
create_issue "CNTRL-T-017: Grok–GitHub issue footers alignment" "$(cat <<'EOF'
## Dewey
PLG.GIT.610.201.DSK

## Work item
CNTRL-T-017

Align CT tracker rows with CNTRL issues via central-cursor-task footers.

central-cursor-task: CT-119
EOF
)"

echo "==> ACTION 2 — footer on existing CNTRL (clear CT ownership only)"
link_ct_issue 144 CT-108

echo "==> Add new issues + #144 to Project Central #1 (if project scope ok)"
echo "After create_issue output above, run item-add for each new number and #144."

echo "Done. Update grok-tasks.json github_issue_number from gh issue list."