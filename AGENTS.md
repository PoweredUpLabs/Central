# AGENTS.md

For every coding agent on Central: a local-first personal hub, one Rust workspace with a Slint UI.
Keep this file under 40 lines. Detail is in [`docs/rules/agent-guide.md`](docs/rules/agent-guide.md) (§ = its sections).
When this file and a linked doc disagrees, the linked doc wins, and this file should be fixed.

## Each task
1. `git status` first: finish or save interrupted work. Then `git fetch` and branch from the current batch branch (`VYY.MM.DD.BX`, cut from `staging`; guide §5).
2. Read this file, the issue, and the files it lists under `## Allowed files`. Open other docs only when the issue needs them.
3. Skip an issue with another agent's label or an open PR. When you take any ticket, add your label, comment that you have taken it (with your branch) and move it to Doing.
4. Change only the allowed files, 1 or 2 where possible. If another file has to change, say so in the issue first.
5. Test only the crates you touched: `cargo test -p <crate>`, then `cargo fmt --all --check`. No full workspace run before 0.1.0.
6. Rebase on the batch branch and open a PR into it: `CNTRL-F-008 Title`, Before / After / How, test summary, `Closes #N` (§5).
7. Take the next ready task. Stop at a QA gate, at a decision only Powerline can make, or at the usage limit.
8. When you stop, leave a handoff comment, 15 lines or fewer: done, last commit, tests, next task, blockers. If nobody is actively working on it, drop your label and move it back to To Do.

## Always
- Flow: agent branch → batch branch → `staging` → `main` (release only). A batch is 5–8 issues (10 at most), built and tested as a unit. Never push to `main` or `staging`, and never force-push. GitHub Actions is deprecated (2026-12-31) except the branch flow check: checks and builds run locally on Deandra and Cara, one job at a time to save RAM (docs/testing/local-checks.md).
- Commit, push your own branch, open PRs and post handoffs without asking. **Never merge a pull request**, your own included. Team Library publishing, another agent's PR and parked PRs stay off limits.
- Never close, delete, unlink or change the visibility of a GitHub Project.
- Never commit, print or log keys, tokens or vault keys. Never touch a real vault: tests use temporary folders.
- Rust and Slint only. No WebView, no second UI kit. AI stays in the optional plugin. Core stays light.
- Shell UI icons use **Material Symbols Outlined** (not Material 3 / Material You as a kit); Lucide lives in `ui/icons/archived-lucide/`. See [`docs/rules/design-system.md`](docs/rules/design-system.md).
- Colours, sizes and type come from `CentralTokens`. Input fields have placeholders, not labels, and 20px kept free for errors (§7).
- Write each code's plain name beside it. New Dewey codes need no approval: check for a clash, then add them to `docs/taxonomy/dewey.md`. Stop for Powerline only on a conflict you can't easily decide. Renaming, moving or retiring a code still needs Powerline (§6).
- If a rebase conflicts in `docs/taxonomy/`, `docs/catalog/` or `docs/types-and-properties/`, stop and tell Powerline.
- Figma is the source of truth for the UI right now. Batch changes to the Central Figma files; only Powerline publishes the Team Library (§7).
- New screens and wireframes: put drafts on **Drafts** (`4434:4`) in Screens & Workflows; after Powerline approves, move the frame to the numbered page for its Dewey layer and mark the draft **[Replaced]** in **References**. **`---`** header pages (e.g. **`--- Screens`** `154:45763`) stay empty; **`References`** (`154:27755`) is archive-only (see [`docs/design/figma-to-slint-pipeline.md`](docs/design/figma-to-slint-pipeline.md)).
- Building a screen: get its Slint from the Figma frame, then adapt it. Never write it from a picture or from memory, or copy Figma's React code. Read [`docs/design/figma-to-slint-pipeline.md`](docs/design/figma-to-slint-pipeline.md) first.
- Say "property", never "relation". People see "Extensions" for the area, "Marketplace" for getting new things, or the item's own kind (§7).
- Shortcuts and manual tests go in issue #159. Finished work gets a line in `CHANGELOG.md`.

## Where to look
- Repo map, commands and repo gate tests: guide §3 and §4. Find code by Dewey code with `git grep`.
- In flight: [`docs/status/current-focus.md`](docs/status/current-focus.md). Architecture: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
- Codes: [`docs/taxonomy/dewey.md`](docs/taxonomy/dewey.md) (**10.0.2**). QA gates, releases, board and swarm lanes: guide §5; swarm pacing and model tiers: [`docs/rules/swarm-playbook.md`](docs/rules/swarm-playbook.md).