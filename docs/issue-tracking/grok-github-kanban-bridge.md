# Grok Build ↔ GitHub Projects Kanban bridge

**Dewey:** `PLG.GIT.610.201.DSK`  
**Parent:** Project store `docs/github-projects-two-way-sync-plan.md` (Grok Build Context).

GitHub Projects v2 is the **status source of truth**. Central’s in-app Kanban and the Grok Build Project tracker stay aligned via the `conn-github-projects` crate and this bridge.

## Naming (all three surfaces)

| Surface | IDs |
| --- | --- |
| GitHub issue title | `CNTRL-{F,B,T}-### Short title` (legacy `CEN-` titles are normalized to `CNTRL-` in CLI exports) |
| GitHub issue body | `## Dewey` (one code per line) → `## Work item` → narrative → `central-cursor-task: CT-###` |
| Projects fields | **Status**, **Priority**, **Dewey Codes** (multiline text) |
| Grok Build tracker | `CT-###` keys; status ids per [`status-vocabulary.md`](status-vocabulary.md) (`backlog`, `design`, `to-do`, …) |

**Status SoT:** [`status-vocabulary.md`](status-vocabulary.md) — eight labels shared with GitHub Projects and Anytype.

## CLI (local or Omarchy)

Requires a user token with `project` + `repo` scope (`CENTRAL_GITHUB_TOKEN`).

```bash
cargo build -p conn-github-projects --release

# 1) Pull board (GraphQL data JSON)
CENTRAL_GITHUB_TOKEN=… ./target/release/central-github-kanban pull \
  --owner PoweredUpLabs --project-number 1 --out kanban-pull.json

# 2) Coordinator exports Grok tasks to grok-tasks.json (see schema below)

# 3) Reconcile: proposes Grok status updates from GitHub SoT
./target/release/central-github-kanban reconcile \
  --github kanban-pull.json --grok grok-tasks.json --out kanban-reconcile.json
```

### `grok-tasks.json` schema

```json
[
  {
    "key": "CT-114",
    "title": "Kanban–GitHub Projects sync",
    "status_id": "for-review",
    "cntrl_id": "CNTRL-F-008",
    "github_issue_number": 129,
    "display_id": "CNTRL-F-008 · CT-114"
  }
]
```

`display_id` is **CNTRL primary, CT secondary** (`CNTRL-F-008 · CT-114`). The connector fills it from `cntrl_id` + `key` on reconcile and in `kanban-unified.json`.

The coordinator applies `proposed_grok_status_id` from `kanban-reconcile.json` in the Grok Build tracker. Until the tracker exposes eight statuses, proposals use **legacy** ids (`queued`, `in-progress`, `for-review`, `done`) per [`status-vocabulary.md`](status-vocabulary.md). Agents should read GitHub or unified JSON for queue state once sync is routine.

## Linked pull requests

Each **issue** row in a pull/unified export includes **`linked_pull_requests`**: every PR tied to that issue via:

- GitHub **development / closing** links (`closedByPullRequestsReferences`)
- **Timeline** cross-references (`CROSS_REFERENCED`, `CONNECTED`, `REFERENCED`)
- **Projects board** rows that are pull requests and list the issue in `closingIssuesReferences`

PR-only board cards are still exported as their own `ProjectBoardItem` with `is_pull_request: true`.

## In-app Central (next slices)

Vault `Task` objects and Kanban views (`CVS.QRY.220.*`) will consume the same `UnifiedKanbanItem` mapping inside the running app (connector OAuth, poll 60–120s). This CLI is the bootstrap until Slint setup UI lands.

## Bootstrap

1. Merge PR with `docs/issue-tracking/` and `./scripts/cntrl-rename-issues.sh`.
2. Joshua: `gh auth refresh -s project`, rename issues, create board fields **Dewey Codes** + Status + Priority.
3. Link each open `CT-*` item to a GitHub issue (`central-cursor-task` footer).