# CNTRL issue prefix and GitHub Projects board

Central’s short work-item IDs on GitHub use the **`CNTRL-`** prefix (feature / bug / task).
Dewey codes stay the product address; see [`../taxonomy/work-item-ids.md`](../taxonomy/work-item-ids.md)
for format, Dewey field, and regression suffix rules.

## ID convention (GitHub issues)

| ID | Kind |
| --- | --- |
| `CNTRL-F-###` | Feature |
| `CNTRL-B-###` | Bug |
| `CNTRL-T-###` | Chore or task |

- Title shape: `CNTRL-B-004 Rail width mismatch`
- Post-MVP: `CNTRL-F-003 [Post-MVP] Chat`
- Cross-references in the body: `Blocked by CNTRL-X-###` (same rules as in `work-item-ids.md`)

### Migration from `CEN-`

GitHub open issues **#114–#145** use **`CNTRL-`** titles on board **Central** #1 (Dec 2026).
The connector (`conn-github-projects`) still **reads** legacy `CEN-` tokens but **exports** canonical `CNTRL-` ids.

If any straggler issue titles still show `CEN-`, run `./scripts/cntrl-rename-issues.sh --apply` (titles plus `CEN-` → `CNTRL-` references in bodies).

**Do not use** a read-only or GitHub App installation token for edits or Projects —
those tokens cannot run `gh issue edit` or `gh project item-add` with your user Projects.

## Rename script (local / Deandra)

From the repo root, with Joshua’s (or Deandra’s) interactive `gh` login:

```bash
# 1) Ensure issue write on the repo
gh auth status

# 2) Dry-run (default) — lists every issue that would change
./scripts/cntrl-rename-issues.sh

# 3) Apply
./scripts/cntrl-rename-issues.sh --apply

# 4) Verify
gh issue list -R PoweredUpLabs/Central --state open --limit 200 --json number,title
```

Options:

- `-R owner/repo` — default `PoweredUpLabs/Central`
- `--limit N` — default `200`

The script is **idempotent**: issues already titled with `CNTRL-` and with no `CEN-` body refs are skipped.

A December 2026 dry run (before apply) found **33** open issues (`#113`–`#145`) and **41** body
references to update; counts may drift as issues open or close.

## GitHub Projects v2 board

`PoweredUpLabs` is a **user** account, not an org. User-owned Projects v2 require a **user OAuth**
token with the **`project`** scope. Refresh before listing or editing boards:

```bash
gh auth refresh -s project
gh auth status   # confirm project scope
```

### Discover or create the board

```bash
gh project list --owner PoweredUpLabs
```

If no board exists yet, create one (title example):

```bash
gh project create --owner PoweredUpLabs --title "Central"
```

Note the project **number** from `gh project list` (or the create output).

### Add open issues to the board

For each issue (or in a loop):

```bash
PROJECT=1   # replace with your project number
gh project item-add "$PROJECT" --owner PoweredUpLabs \
  --url "https://github.com/PoweredUpLabs/Central/issues/113"
```

Draft tracker items that only exist in Cursor (not as GitHub issues) cannot be added until they
are created as issues or linked manually on the board.

Suggested board fields (align with [`work-item-ids.md`](../taxonomy/work-item-ids.md)):

- **Priority** — execution order (lower first)
- **Dewey Code** (or **Dewey Codes**) — text; one or more `LLL.MMM.SSS.FFF.PPP` lines (merged with `## Dewey` in issue body)

Grok ↔ GitHub CLI: [`grok-github-kanban-bridge.md`](grok-github-kanban-bridge.md).

## Cursor Project tracker keys (`CT-`)

The **Central** Grok Build Project uses **`CT-###`** keys for coordination tasks (for example
`CT-110` for this rename and board work). Those keys are **not** GitHub issue IDs.

| Namespace | Where | Purpose |
| --- | --- | --- |
| `CNTRL-F/B/T-###` | GitHub issues + Projects board | Product bugs, features, chores |
| `CT-###` | Cursor Project tracker | Agent/coordination work items |
| Dewey `LLL.MMM...` | Docs, code, board **Dewey Code** field | Product address of a surface |

When a `CT-` task ships repo changes, the GitHub side stays on `CNTRL-`; link in the PR or issue
body if both need to be traceable.

## Auth checklist (Joshua / Deandra)

| Step | Command / check |
| --- | --- |
| User login (not App token) | `gh auth login` |
| Issue rename | repo **write** / maintainer on `PoweredUpLabs/Central` |
| Projects | `gh auth refresh -s project` then `gh project list --owner PoweredUpLabs` |
| Permissions probe | `gh api /repos/PoweredUpLabs/Central --jq .permissions` should show write-capable flags for your user |

Cloud agents and CI GitHub App tokens are intentionally **read-only** for issues in this workflow;
run the script and board steps on a machine where your personal `gh` session is active.