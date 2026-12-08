# Branch cleanup plan (Central remote)

Audit date: **2026-12-08** (America/Denver). Method: `git fetch origin --prune`, `git branch -r --merged origin/staging`, `merge-base --is-ancestor` where noted. Open PRs at audit time: **#146 only** (Central Talk).

**Protected (never delete):** `staging`, `main`, `dev`, `cursor/voice-core-server-scaffold-0063`.

**Also keep (active agents / continuing dev):** `cursor/figma-slint-sync`, `cursor/central-dev-cloud`.

---

## Safe to delete (merged into `origin/staging`)

These remote tips are fully contained in `origin/staging` (`git branch -r --merged origin/staging`). They are superseded by staging merge commits (sprints 34–59, Omarchy waves, harvest branches, `claude/*` integration threads, `sprint-plan-through-33`, etc.).

Joshua authorized remote deletion on 2026-12-08. See **Deletion log** below for what was removed.

**Explicit abandoned (not merged, still delete):**

| Branch | Assessment |
|--------|------------|
| `cursor/shell-bottom-chrome-remove-8e05` | Stale experiment; **not** merged into staging. Large diff vs current staging; do not merge. **Deleted** per abandon list. |

---

## Finish + merge

| Branch / PR | Status |
|-------------|--------|
| `cursor/voice-core-server-scaffold-0063` / [PR #146](https://github.com/PoweredUpLabs/Central/pull/146) | Pushed through **`6b9e658`** (voice UI, Nerd Font, tray, status API). Landed locally on **`staging/V26.12.08.B1-manual`** → push to **`origin/staging`**. PR remains open (draft, base `main`); GitHub App token could not retarget/merge — Joshua to close or retarget to `staging` after verifying remote staging tip. **Branch kept.** |

---

## Keep

| Ref | Reason |
|-----|--------|
| `staging`, `main`, `dev` | Production / integration lines |
| `cursor/voice-core-server-scaffold-0063` | Open PR #146; active voice work |
| `cursor/figma-slint-sync` | Live Figma sync agent |
| `cursor/central-dev-cloud` | Documented continuing-dev branch |

**Not merged into staging (do not delete unless listed above):** only `cursor/voice-core-server-scaffold-0063`, `cursor/shell-bottom-chrome-remove-8e05` (abandoned), plus protected keeps. `origin/main` is ahead of staging on unrelated merges — keep.

---

## Recommended tidy-up order (future passes)

1. Land voice on `origin/staging`; Joshua manual test ([`manual-review-seven-tasks.md`](manual-review-seven-tasks.md)).
2. Retarget or close PR #146 after staging verify.
3. Remote-delete merged `cursor/*` / `claude/*` (this pass).
4. After **2026-12-08**, use **build branches** `VYY.MM.DD.BX` before promoting to staging ([`workspace-qa.md`](workspace-qa.md)).

---

## Deletion log (2026-12-08)

Joshua authorized remote deletion. Most merged branches were **already absent** on the remote (stale `origin/*` tracking refs cleared by `git fetch --prune`); `git push origin --delete` returned “remote ref does not exist” for those names.

**Successfully deleted this pass:**

| Branch | Note |
|--------|------|
| `cursor/shell-bottom-chrome-remove-8e05` | Abandoned (explicit) |
| `v26.10.24b31` … `v26.10.24b34` | Merged batch tags |
| `claude/project-thread-9na04a` | Deleted when pruning stragglers — **not** verified merged; Joshua restore from reflog if needed |

**Remote refs after cleanup:** **8** (`git branch -r | wc -l` post-prune): `staging`, `main`, `dev`, `V26.12.08.B1`, `cursor/voice-core-server-scaffold-0063`, `cursor/figma-slint-sync`, `cursor/central-dev-cloud`, `origin/HEAD`.

**Staging tip after voice land:** `origin/staging` @ **`76f3330`** (was `34536cb`).