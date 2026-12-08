# Kanban status vocabulary (SoT)

**Source of truth:** GitHub Projects **Status** field on board **Central** (#1).  
Same labels on **Anytype** boards and **Grok Build** Project tasks after migration.

## Canonical labels (exact spelling)

| # | GitHub / Anytype label | Grok `status_id` slug |
| --- | --- | --- |
| 1 | Backlog | `backlog` |
| 2 | Design | `design` |
| 3 | To Do | `to-do` |
| 4 | Blocked | `blocked` |
| 5 | Needs Attention | `needs-attention` |
| 6 | Doing | `doing` |
| 7 | Review | `review` |
| 8 | Done | `done` |

The connector (`conn-github-projects`) maps **case-insensitive** GitHub Status → slug. Legacy names (e.g. `Todo`, `In Progress`, `In Review`) map to the nearest row above for one migration pass.

## Grok Build tracker migration

Cursor Project tracker ships with generic lanes (Queued, In Progress, For Review, Done). **Rename or re-home tasks** so each `CT-*` item’s status matches the slug column in the table (coordinator-owned). Until the Grok UI shows all eight columns, treat **GitHub Projects** as the board you look at for truth; reconcile JSON carries `proposed_grok_status_id` from GitHub.

## GitHub Projects setup

Project **Settings → Fields → Status** (single select): create exactly the eight options above, in workflow order if desired.