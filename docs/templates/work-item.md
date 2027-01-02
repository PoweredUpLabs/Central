# Work item template (Design → To Do)

An issue leaves **Design** for **To Do** only when every section below is filled
(see [`../issue-tracking/status-vocabulary.md`](../issue-tracking/status-vocabulary.md)).
A coding agent should be able to finish it from the issue alone.

| Owner's word | Section |
| --- | --- |
| Deliverables | **Scope** |
| Done criteria, measures | **Acceptance criteria** (each one checkable) |
| Design decisions | **Waiting on the owner** (empty before To Do) |
| Blockers | `Blocked by CNTRL-X-###` line |

```markdown
## Dewey

(one code per line; `(proposed)` for a new one)

## Work item

**`CNTRL-X-###`** (Feature | Bug | Chore or task) · **Board priority:** N

Blocked by CNTRL-X-### (or omit)

## Goal

One or two sentences on what the user can do afterwards.

## What works today

Current behavior with file paths and line numbers.

## Scope

Numbered deliverables, each naming the files to change.

## Waiting on the owner

Open design decisions. Must be empty before To Do.

## Out of scope

## Acceptance criteria

- [ ] Checkable, measurable outcomes.

## Tests

Which Dewey-named tests to add or extend (one test per ID).

## For the agent

Branch from the current batch branch, PR into it, local checks from
`docs/testing/local-checks.md`, "property" never "relation", update
[`docs/types-and-properties/`](../types-and-properties/) (Types & Properties catalog) in the same PR when a type or property changes.
```
