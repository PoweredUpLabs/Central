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
| 5 | Doing | `doing` |
| 6 | Review | `review` |
| 7 | Done | `done` |
| 8 | Canceled | `canceled` |

## What each stage means (owner's workflow, 2026-12-10)

Work moves **Backlog → Design → To Do → Doing → Done**. Most of the effort goes into getting items out of Backlog, through Design and into To Do.

| Stage | Meaning | Leaves the stage when |
| --- | --- | --- |
| **Backlog** | A rough idea or draft. Not a synonym for To Do. | Someone pulls it into Design. |
| **Design** | The item gets qualified and quantified: done criteria, deliverables, measures and design decisions are written into the issue. Open owner decisions are listed under *Waiting on the owner* and labeled `needs-decision`. | Every section of [`../templates/work-item.md`](../templates/work-item.md) is filled and no owner decision is open. Then it moves to To Do and gets the `agent-ready` label. |
| **To Do** | Fully defined. Check blockers (`Blocked by CNTRL-X-###`), then assign an agent (Cursor, Grok or a person). | An agent picks it up. |
| **Doing** | In progress. | Its pull request is merged (Done), or its group reaches a QA gate (Review). |
| **Done** | Merged and checked. | — |

**Review** is used for a group of tasks waiting at a QA gate for Powerline's OK ([`../rules/agent-guide.md`](../rules/agent-guide.md) §5). Single pull requests go straight from Doing to Done. Blocked and Canceled keep their meanings from the table above.

**Terminal outcomes:** **Done** = completed work; **Canceled** = abandoned or will-not-do (not folded into Backlog or Done). GitHub may spell the label **Cancelled**; the connector maps both spellings to slug `canceled`.

The connector (`conn-github-projects`) maps **case-insensitive** GitHub Status → slug. Legacy names (e.g. `Todo`, `In Progress`, `In Review`) map to the nearest row above for one migration pass.

## Grok Build tracker migration

Cursor Project tracker ships with five lanes (`queued`, `in-progress`, `for-review`, `done`, `canceled`). Until the Grok UI exposes all eight canonical slugs, **GitHub Projects** remains the board you look at for truth.

`central-github-kanban reconcile` sets **`proposed_grok_status_id`** to the **legacy tracker id** the coordinator should apply:

| GitHub / canonical slug | Grok tracker `status_id` (apply) |
| --- | --- |
| `backlog` | `queued` |
| `design` | `queued` |
| `to-do` | `queued` |
| `blocked` | `for-review` |
| `doing` | `in-progress` |
| `review` | `for-review` |
| `done` | `done` |
| `canceled` | `canceled` |

Comparison uses canonical status (GitHub label → slug table above); exports may still list canonical slugs or legacy ids — `from_grok_status_id` accepts both. When Cursor adds full column parity, switch proposals to canonical slugs (`to_grok_status_id`) in `grok_bridge`.

## GitHub Projects setup (board **Central** #1)

Three **project fields** on each item (SoT for workflow + product address):

| Field name | Type | Connector reads |
| --- | --- | --- |
| **Status** | Single select | `linked_pull_requests`, reconcile, Grok slug |
| **Priority** | Number | `UnifiedKanbanItem.priority` (lower = sooner) |
| **Dewey Code** or **Dewey Codes** | Text (one or multiline) | Merged with issue body `## Dewey` block → `dewey_codes[]` |

Singular **Dewey Code** is supported. For multiple components per issue, use multiline **Dewey Codes** or list extra codes in the issue body; the connector dedupes.

Issue **title** stays `CNTRL-F-### Short title`; Dewey lives in the field + body, not the title.