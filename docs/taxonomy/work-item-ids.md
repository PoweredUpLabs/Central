# Work item IDs (CNTRL-F / CNTRL-B / CNTRL-T)

Central work is tracked on the board by a short ID. Dewey codes stay the product
address of a feature; they are too long to track work by.

GitHub issue rename and Projects setup: [`../issue-tracking/cntrl-prefix-and-board.md`](../issue-tracking/cntrl-prefix-and-board.md).

## Format

| ID | Kind |
| --- | --- |
| `CNTRL-F-###` | Feature |
| `CNTRL-B-###` | Bug |
| `CNTRL-T-###` | Chore or task |

- Each kind has its own sequence, starting at `001`.
- A new item takes the next number after the highest of its kind. Numbers are never reused.
- When a batch of items is numbered, number them in the order the work should be done.
  Once assigned, an ID does not change; the board's **Priority** field carries the current order
  (lower first).
- The task name is the ID followed by a short name: `CNTRL-B-004 Rail width mismatch`.
- Post-MVP items keep a marker after the ID: `CNTRL-F-003 [Post-MVP] Chat`.
- Where one item waits on another, its description says `Blocked by CNTRL-X-###`.

Legacy open issues may still show **`CEN-`** until `scripts/cntrl-rename-issues.sh --apply` is run
with a user `gh` token (see the issue-tracking doc).

## Dewey index (multi-value)

Work items may touch **multiple** product surfaces. List every relevant code using v4 grammar
`LLL.MMM.SSS.FFF.PPP` from the taxonomy **Dewey index**
([`dewey-index.md`](dewey-index.md) · folder map [`README.md`](README.md)).
Legend mnemonics for teaching segments: **layer (L)**, **module (M)**, **component (CCC)**,
**implementation (III)**, **platform (P)** — see Dewey index §8.1 (Figma legend sync pending).

- **Issue body:** `## Dewey` section first (one code per line), then `## Work item`, then the
  narrative. Optional footer `central-cursor-task: CT-###` links the Grok Build tracker.
- **Projects field:** **Dewey Codes** (multiline text) stays in sync with the body block.
- Where no code exists yet, propose one in an unused slot and suffix `(proposed)` on that line.
  Check `docs/`, `apps/`, `crates/` and open branches before reusing a code.

## Issue body and workflow

Issues move Backlog → Design → To Do → Doing → Done
([`../issue-tracking/status-vocabulary.md`](../issue-tracking/status-vocabulary.md)).
An issue goes to To Do only when it follows [`../templates/work-item.md`](../templates/work-item.md)
with no open owner decisions.

## Bug regressions

- A bug that comes back keeps its ID and gains an iteration suffix: `CNTRL-B-003.2` the second
  time, `CNTRL-B-003.3` the third.
- The first occurrence has no suffix (iteration 1 is implied).
- A bug's description records the build it was found in, for example `Found in v26.12.03b2`.
  If the build is not known, say so rather than guessing.

The `.2` suffix belongs to the work item ID. It is separate from the Dewey incident suffix
(`-001`) and from release stamps ([`../versioning/versioning.md`](../versioning/versioning.md)).