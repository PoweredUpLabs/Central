# Central agent mandate (adapted)

> Adapted from upstream grounded-rules agent governance. Wording remapped to
> Central’s Cargo workspace. Stack rules that conflict with pure Rust / Slint
> are **not** carried forward; see the ingest report.

## Mandate

When working in this repository, prefer:

1. **Rules & taxonomy** — Dewey codes and the pack catalog under [`docs/taxonomy/`](../taxonomy/).
2. **Version stamps** — date + batch format, plus UI kit semver (not per-Dewey), in [`docs/versioning/`](../versioning/).
3. **Design gates** — Round 1 / Round 2 conflict audits before `/NF` `/NB` `/RD` work ([`Design/design-process/`](../../Design/design-process/)).
4. **Workspace QA ownership** — crate-local `cargo test` vs cross-crate contracts ([`docs/testing/`](../testing/)).
5. **Vendor remotes** — `origin` is always our fork; third-party history stays on a separate `upstream` remote.

## Source of truth in Central

| Concern | Path |
|---------|------|
| Product architecture | [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) |
| Dewey / catalog | [`docs/taxonomy/`](../taxonomy/) |
| Types & Properties (paths `docs/types-and-properties/`) | [`docs/types-and-properties/types.md`](../types-and-properties/types.md), [`docs/types-and-properties/properties.md`](../types-and-properties/properties.md) |
| Versioning | [`docs/versioning/versioning.md`](../versioning/versioning.md) |
| Feature / incident templates | [`docs/templates/`](../templates/) |
| Win11 Slint shell | `apps/central-shell/` |
| Vault / Objects / Spaces | `crates/db-core/` |
| Central agent | `plugins/ai/src/agent/central_agent.rs` |
| Packs | `packs/` |
| Extensions / connectors | `extensions/` |

## Standing invariants (Central-adapted)

- Default git branch is **`main`** (forge: `PoweredUpLabs/Central`). Product name is **Central** only.
- Application and host code in this monorepo is **Rust** (Cargo workspaces, `resolver = "2"`). Do not introduce Node, Electron, Flutter, or WebView2 product runtimes.
- Presentation is **Slint** (`apps/central-shell`) with Central's own components and icons, designed in Figma and reused for the WebAssembly web app; tokens live in `apps/central-shell/ui/design-tokens.slint`. Shell icons may use Material Symbols Outlined; do not add Material 3 / Material You or a second UI kit (see `docs/rules/design-system.md`).
- **Public Web & Self-Hosted Publishing (Unified Rust SSR):** Public-facing web surfaces (including `PoweredUpLabs/powereduplabs-website` and self-hosted Central web publishing) use **pure-Rust SSR (`Axum` + `Askama`)** backed by shared Rust domain crates (`pul-core`), emitting semantic HTML5, **JSON-LD**, `/sitemap.xml`, and `/llms.txt` for Google SEO and LLM/AI crawlers. Central dark tokens stay unified via a single canonical `tokens.json` (`build.rs` codegen → `design-tokens.slint` + `tokens.css`). Slint Wasm is reserved strictly for optional interactive demo islands, never as a canvas-only replacement for crawlable web content.
- **Types & Properties:** before a feature, issue or pull request adds, changes or depends on an object type or property, check [`docs/types-and-properties/`](../types-and-properties/types.md) (now Types & Properties in UI copy) and update the matching row in the same change. Each entry is **required** (locked), **default** (ships, deletable and renamable) or **pack** (installable, not in core). New entries default to `pack`; keep the core install light.
- Everything is an **Object** in a **Space**, typed by **Type**, projected through **Views**, bundled via **Packs**, extended via **Tools** / **Connectors**, mediated by **UCAN** share grants — see `docs/ARCHITECTURE.md`.
- Topology: **one vault, one shell, many Spaces/channels**.
- **Work tracking:** Central development work is tracked in the **Central project management** app in the owner's **Powerline** main workspace. Any item an agent adds there must be created from the **New task** template and carry the **Central** tag, so it is logged with the rest of Central's work.
- **Properties, not relations.** Properties and relations are one concept, and Central calls it a **property** everywhere: code, UI text, Dewey titles, docs and Figma. A property that links to other objects is an **object property** (`PropertyFormat::Objects`, `PropertyValue::Object` / `Objects`, UI type `"object"`). Do not add new names with "relation" in them; the word survives only where older vaults are read (serde aliases, migration 3500, legacy format tokens).
- **Cross-space / public sharing (N4 = A):** **no fixed pack or Type allowlist**. Any object may be shared via object-level `ShareGrant` + property visibility (`private_properties` / `public_properties`). Do not hard-block Types for sharing.
- **Central agent** is a first-class `system/agent` object (`plugins/ai/src/agent/central_agent.rs`). Local-first routing preferences stay user-supplied; never commit API keys.
- **NFC** gates must use NTAG424 **challenge-response**; UID-only auth is forbidden.
- Installable **Packs** and **extensions** should stand alone against an empty hub/vault where practical; optional cross-pack facts require an explicit user grant (adapted marketplace isolation rule).
- **License (N5 = A):** stay **MIT**. White-label / BSL commercial packaging is out of scope for the Grounded Rules import — do not add a white-label catalog row.
- **Desktop release (N6 = A):** ship **Slint** (`apps/central-shell`, Win11 gnu exe workflow). Ignore upstream Tauri release-timing questions.

## Out of scope unless asked

Implementing leftover twin SDKs, pnpm Turborepo product shells, or Grounded Rules reusable Node workflows inside this repo.
