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

## GitHub Projects setup (board **Central** #1)

Three **project fields** on each item (SoT for workflow + product address):

| Field name | Type | Connector reads |
| --- | --- | --- |
| **Status** | Single select | `linked_pull_requests`, reconcile, Grok slug |
| **Priority** | Number | `UnifiedKanbanItem.priority` (lower = sooner) |
| **Dewey Code** or **Dewey Codes** | Text (one or multiline) | Merged with issue body `## Dewey` block → `dewey_codes[]` |

Singular **Dewey Code** is supported. For multiple components per issue, use multiline **Dewey Codes** or list extra codes in the issue body; the connector dedupes.

Issue **title** stays `CNTRL-F-### Short title`; Dewey lives in the field + body, not the title.