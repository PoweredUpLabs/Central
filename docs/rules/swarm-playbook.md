# Multi-agent swarm playbook (Central)

Adapted from [`PoweredUpLabs/ai-dev-playbook`](https://github.com/PoweredUpLabs/ai-dev-playbook)
for this repo. Operational detail for small tasks, handoffs, and QA gates also lives in
[`agent-guide.md`](agent-guide.md) §5; this file owns **swarm pacing**, **model tiering**,
**agent lanes**, and **conservative context** rules.

## Micro-task cycle

Work one **atomic micro-task** at a time (1–2 allowed files per issue).

1. Read only what conservative usage allows (below).
2. Implement the micro-task within the issue's `## Allowed files`.
3. Pass the build/test gate before commit:
   - `cargo fmt --all --check`
   - `cargo clippy -p <touched> -- -D warnings`
   - Tests for each touched crate (for example `cargo test -p db-core`)
4. Commit with message body `Closes #N` for the issue you finished.
5. Leave a concise handoff (≤15 lines) as a **GitHub issue comment** — not a `HANDOFF.md` file.
6. In the same **5-hour usage window**, chain straight into the next labeled micro-task in your lane
   to keep the prompt cache warm.

## Stop conditions

Stop the chain when any of these is true:

- **QA gate:** every 3–5 completed micro-tasks in an epic (see [`agent-guide.md`](agent-guide.md) §5).
- **Human decision:** anything that needs Powerline or another human.
- **Empty lane:** no ready issues in your lane's queue.
- **Usage wall:** the 5-hour window ends (see cron pacing below).

## Conservative usage (low prefill)

Keep context small so cache and quota go to code, not rereads.

**Read only:**

- [`AGENTS.md`](../../AGENTS.md)
- The issue handoff comment on the active issue
- The lane issue list (board filter for your label)
- The active brief on the issue (≤50 lines)
- Files listed under `## Allowed files` on that issue

**Never:**

- Swap models mid-thread (one model per conversation).
- Pull in architecture docs, full `dewey.md`, or unrelated crates unless the issue lists them.

After a quota reset, **start a fresh conversation**; do not continue a prior thread.

## Model tiering matrix

Pick the smallest tier that can finish the micro-task.

| Tier | Use for |
| --- | --- |
| **Smallest model** | Single-file Slint atoms (`SHL.ENT.011.*`), lint fixes, simple docs/label edits |
| **Primary coding model** | Routine multi-file Rust/Slint builds and wiring |
| **Top reasoning model** | System architecture, large refactors, code review, PR review |
| **Low-cost model** | GitHub board triage and issue routing |

## Agent lanes (GitHub labels)

Each lane owns non-overlapping work. Claim only issues with your label (or unlabeled ready work
your coordinator assigns). Never start an issue another lane already claimed.

| Label | Lane | Responsibility |
| --- | --- | --- |
| **`Claude`** | Design | Figma — Screens & Workflows wireframes and Team Library polish |
| **`Cursor`** | Dev | Rust/Slint micro-tasks |
| **`Antigravity`** | Dev | Parallel Rust/Slint micro-tasks (files must not overlap `Cursor`) |
| **`Grokbot`** | Coordination | Board hygiene, PR reviews/merges, overflow fill-in |

**`Powerline`** is the owner; escalations and taxonomy/catalog conflict stops go there.

## 5-hour cron pacing

Automation may restart a stopped chain on a schedule:

```cron
CRON_TZ=America/Denver
0 */5 * * *
```

Rules:

- Restart **only** when the previous chain stopped at the **usage wall** — not mid-task.
- **Skip** if a run is still active.
- Always **start a fresh conversation** on restart (never resume an old thread).

## Terminology and Dewey reminders

- **Bento** (`SHL.BNT`) — use for product layout surfaces; not "widget" in docs or UI copy.
  Slint's `std-widgets` crate name is unchanged.
- **Types & properties** — say this instead of "content model" in agent-facing text.
- **Context rail** — Dewey module **`SHL.RAL`** (both side rails; not `SHL.CRL`, `SHL.CXR` or "RSB").