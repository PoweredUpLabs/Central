# Central agent mandate (adapted)

> Adapted from `SubTerraCo/grounded-rules` `.cursor/rules/governance-agent.mdc`
> and `CI_OPS_CONSTITUTION.md` §9. Wording remapped to Central’s Cargo workspace.
> Stack rules that conflict with pure Rust / Slint are **not** carried forward;
> see the ingest report.

## Mandate

When working in this repository, prefer:

1. **Rules & taxonomy** — Dewey codes and the pack catalog under [`docs/taxonomy/`](../taxonomy/).
2. **Version stamps** — date + batch format in [`docs/versioning/`](../versioning/).
3. **Design gates** — Round 1 / Round 2 conflict audits before `/NF` `/NB` `/RD` work ([`docs/design-process/`](../design-process/)).
4. **Workspace QA ownership** — crate-local `cargo test` vs cross-crate contracts ([`docs/testing/`](../testing/)).
5. **Vendor remotes** — `origin` is always our fork; third-party history stays on a separate `upstream` remote.

## Source of truth in Central

| Concern | Path |
|---------|------|
| Product architecture | [`ARCHITECTURE.md`](../../ARCHITECTURE.md) |
| Dewey / catalog | [`docs/taxonomy/`](../taxonomy/) |
| Versioning | [`docs/versioning/versioning.md`](../versioning/versioning.md) |
| Feature / incident templates | [`docs/templates/`](../templates/) |
| Win11 Slint shell | `apps/central-shell/` |
| Vault / Objects / Spaces | `crates/db-core/` |
| Pepper AI | `crates/agent-pepper/` |
| Packs | `packs/` |
| Extensions / connectors | `extensions/` |

## Standing invariants (Central-adapted)

- This GitHub default branch is **`main`** (`PoweredUpLabs/Central`). Grounded Rules’ SubTerraCo `master` lock is **not** applied here without an explicit user decision (see ingest report).
- Application and host code in this monorepo is **Rust** (Cargo workspaces, `resolver = "2"`). Do not introduce Node, Electron, Flutter, or WebView2 product runtimes.
- Presentation is **Slint** (`apps/central-shell`), Material 3–oriented tokens in `apps/central-shell/ui/design-tokens.slint`. Do not add a second UI kit.
- Everything is an **Object** in a **Space**, typed by **Type**, projected through **Views**, bundled via **Packs**, extended via **Tools** / **Connectors**, mediated by **UCAN** share grants — see root `ARCHITECTURE.md`.
- **Pepper** is a first-class `system/agent` object (`crates/agent-pepper`). Local-first routing preferences stay user-supplied; never commit API keys.
- **NFC** for SubTerra Metro must be NTAG424 **challenge-response**; UID-only auth is forbidden (carried from Grounded Rules constitution §13).
- Installable **Packs** and **extensions** should stand alone against an empty hub/vault where practical; optional cross-pack facts require an explicit user grant (adapted marketplace isolation rule).

## Out of scope unless asked

Implementing SubTerraCo leftover twin SDKs (`@subterra/app-sdk` / `@subterra/integration-sdk`), pnpm Turborepo product shells, or Grounded Rules reusable Node workflows inside this repo.
