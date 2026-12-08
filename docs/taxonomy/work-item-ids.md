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

## Dewey Code field

Every task carries a Dewey code in the board's **Dewey Code** field, using the v4 grammar
`LLL.MMM.SSS.FFF.PPP` ([`dewey-draft.md`](dewey-draft.md)).

- Use the code of the screen, control or area the task touches. Several tasks may point at the
  same code.
- Where no code exists yet, propose one in an unused slot and say `proposed` in the task
  description. Check `docs/`, `apps/`, `crates/` and open branches first so a code that is
  already taken is not reused.

## Bug regressions

- A bug that comes back keeps its ID and gains an iteration suffix: `CNTRL-B-003.2` the second
  time, `CNTRL-B-003.3` the third.
- The first occurrence has no suffix (iteration 1 is implied).
- A bug's description records the build it was found in, for example `Found in v26.12.03b2`.
  If the build is not known, say so rather than guessing.

The `.2` suffix belongs to the work item ID. It is separate from the Dewey incident suffix
(`-001`) and from release stamps ([`../versioning/versioning.md`](../versioning/versioning.md)).