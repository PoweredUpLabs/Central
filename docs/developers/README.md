# Central developer guide

> **Dewey:** `DEV.OPS.060.101.BLD` · **Work item:** `CNTRL-T-027` (#210)
>
> This guide explains how Central fits together, so you can build tools, plugins
> or packs for it, or work on the code base. It is not a full SDK. It points to
> the docs that own each topic instead of repeating them. The Figma side of this
> guide is the **Developers** page in the **Central — Team Library** file.

## 1. Vision

Central is one local hub for everything you run on hardware you own: notes, tasks,
people, money, mail, calendar and more in one app and one vault. It is also an
open-source platform other developers can build their next apps on. With the
optional AI plugin (#187), an agent such as Claude can run its dashboard. The
whole stack can run in one Docker container.

## 2. Philosophy

**Private by design, extensible on demand.**

Central is local first and you own all your data. Nothing outside gets in unless you allow it: when you add a third-party app or service, you choose which apps get access, to what, and what is shared and how.

- **Local first.** Your data stays on your devices. Only trusted models touch it.
- **Not built for Anytype, built better.** It looks and feels like Anytype, then goes further.
- **Light core.** The main release ships only what it needs. Extra types, properties and tools come later as installable packs.
- **AI is optional.** All AI lives in one optional plugin crate (#187). Nothing AI is in core.
- **Small, quick releases.** Quick features, not large sprints: each component ships with the feature that uses it, once its Figma design looks right.
- **Usable first.** It has to work before it has to be pretty.
- **Everything is an object.** Notes, tasks, people, invoices and agents are all objects with types and properties. Say "property", never "relation".
- **Every part has an address.** Each screen, component and feature has a Dewey code, so anyone can find where it lives and what breaks.

## 3. Tech stack

| Area | What Central uses | Where |
|---|---|---|
| Language | Rust only, one Cargo workspace. No TypeScript, Node, Python, Electron or WebView. | `Cargo.toml`, `rust-toolchain.toml` |
| UI | Slint (desktop, and WebAssembly for the web app), one token set | `apps/central-shell/ui`, `design-tokens.slint` |
| Objects | Automerge CRDT documents, signed with Ed25519 | `crates/db-core` |
| Index and queries | SQLite (`rusqlite`) | `crates/db-core` |
| Files and media | BLAKE3 content-addressed storage | `crates/storage-cas` |
| Sync and sharing | iroh P2P, UCAN capability tokens | `crates/db-sync` |
| Plugins | `central-plugin-sdk`, compiled-in plugin crates; Wasm host (`crates/ext-runtime`) later | `crates/plugin-sdk`, `plugins/` |
| Local API | Loopback HTTP (MCP tools ship with the AI plugin) | `crates/local-api` |
| Server | Headless axum node for a NAS or Docker | `apps/server-node`, `Dockerfile` |

The full stack, data model and guardrails are in
[`docs/ARCHITECTURE.md`](../ARCHITECTURE.md). Where the two differ, that file wins.

## 4. Architecture

### Repo map

| Folder | What it holds | Dewey layer |
|---|---|---|
| `apps/central-shell` | The desktop app: Slint UI (`ui/`) and the Rust that drives it (`src/`) | `SHL`, `CVS`, `AGT`, `EXT` (Extensions) |
| `crates/ui-bridge` | Turns vault data into Slint models | `SHL`, `CVS` |
| `crates/db-core` | Vault, objects, types, properties, queries | `ENG.VLT` |
| `crates/plugin-sdk` | Plugin SDK and host registry | `ENG.EXH` (Extension Host) |
| `crates/db-sync`, `storage-cas`, `memory-vector`, `ext-runtime` | Sync, files, vectors, plugin host (Wasm later) | `ENG.SYN`, `ENG.CAS`, `ENG.VEC`, `ENG.XRT` |
| `crates/editor-block` | Block editor model | `CVS.BLK` |
| `plugins/` | First-party plugin crates (`ai`, `finance`, …), one crate each | `PLG`, `AGT` |
| `extensions/` | Legacy tools and connectors (moving to `plugins/`) | `TOL`, `PLG` |
| `packs/` | Installable packs of types, views and templates | `PCK` |
| `docs/` | Governance, catalog, roadmap and tests ([`docs/README.md`](../README.md)) | `DEV.OPS` |

`docs/taxonomy/v4-modules.yaml` gives the `localPath` for each module that has one.

### Screen layout

| Zone | Module |
|---|---|
| Zone 1, channel sidebar (200 / 64 / 0 px) | `SHL.DOK` |
| Zone 2, space rail (200 / 0 px) | `SHL.RAL` |
| Zone 3, top bar | `SHL.TOP` |
| Zone 4, main canvas (dashboards, editor, views, types) | `CVS.*` |
| Right sidebar (properties, edit type) | `SHL.RAL` |

### Types and properties

The built-in catalog is [`docs/catalog/types.md`](../catalog/types.md),
[`docs/catalog/properties.md`](../catalog/properties.md), and
[`docs/catalog/templates.md`](../catalog/templates.md). Change a type or property
there in the same PR as the code.

## 5. Dewey codes

Every part of Central has an address: `LLL.MMM.SSS.FFF.PPP`, for example
`CVS.BLK.140.003.DSK`.

- `LLL` is the layer (`SHL` shell, `CVS` canvas, `ENG` engines, `TOL` tools, `PLG` plugins…).
- `MMM` is the module (`BLK` block editor, `VLT` vault…).
- `SSS` is the part (100s headers, 200s main views, 300s cards and rows, 400s popovers…).
- `FFF` is the job (100s read, 200s write, 300s keys and drag…).
- `PPP` is the platform (`DSK` desktop shell, `COR` shared core).

The rules are in [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md).
When you first use a new code, add it to `dewey.md` and `v4-modules.yaml` in the
same PR. New GUI codes also go on the screens page in the **Screens & Workflows**
Figma file.

### Find code by its Dewey code

```bash
git grep "CVS.BLK.140.003"
```

- **UI:** the control carries its code as `accessible-label` in a `.slint` file.
- **Tests:** test names carry the code in snake case (`cvs_blk_140_003_…`), in
  `apps/central-shell/tests/suite/` or the crate's `tests/`.
- **Backend:** the module's `localPath` in `v4-modules.yaml` (for example
  `ENG.VLT` is `crates/db-core`).
- **Plans:** the row in [`docs/roadmap.md`](../roadmap.md).

## 6. From Figma to Slint

1. The component is designed in the **Central — Team Library** Figma file and
   named with its Dewey code.
2. It is built as a Slint component in `apps/central-shell/ui`, styled only with
   `CentralTokens`. No third-party kits or `std-widgets`
   ([`docs/rules/design-system.md`](../rules/design-system.md)).
3. Its look and behavior match Anytype. No Anytype logos, icons or brand assets.
4. It ships with its own tests, tagged by Dewey code
   ([`docs/testing/test-tags.md`](../testing/test-tags.md)). Tests for the old UI
   it replaces are dropped or rewritten in the same PR.

## 7. Building a tool, plugin or pack

| You want to add | Put it in | Read |
|---|---|---|
| A plugin of any kind (tool, connector, hardware bridge, panel, AI) | `plugins/<name>` (first party) or your own repo (community), with `plugin.toml` | [`crates/plugin-sdk/README.md`](../../crates/plugin-sdk/README.md) |
| Types and properties for a use case | `packs/<pack-id>/type-pack.json` | [`packs/pack-media-library/type-pack.json`](../../packs/pack-media-library/type-pack.json) |
| Types a plugin needs | `[requires] packs` in `plugin.toml` | #217 |
| Core behavior | `crates/` (keep it light) | [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) |

Trust tier and category are manifest fields in `plugin.toml`, never folders.
Plugins reach the vault only through the SDK `Host` and the permission check (#218).
Code still in `extensions/` is moving to `plugins/` (#213). The full plugin walkthrough
(`docs/developers/plugins.md`) is not written yet; #213 owns that doc.

## 8. How work flows

Issues move through the GitHub project board:

**Backlog → Design → To Do → Doing → Done** (use **Canceled** for dropped work).

Stage meanings: [`docs/issue-tracking/status-vocabulary.md`](../issue-tracking/status-vocabulary.md).
Work item IDs (`CNTRL-F`, `CNTRL-B`, `CNTRL-T`): [`docs/taxonomy/work-item-ids.md`](../taxonomy/work-item-ids.md).

### Pull requests

- Branch from the current batch branch and open the PR into it (`docs/rules/agent-guide.md` §5). Never push to `main` or `staging`.
- The PR title starts with the work item ID and the body links the issue.
- One test per Dewey ID. Extend the existing test instead of adding a second one.

### Local checks

Run the checks on your own machine and paste each summary line in the PR. See
[`docs/testing/local-checks.md`](../testing/local-checks.md) and
[`AGENTS.md`](../../AGENTS.md) (section 5) for what to run.

## 9. Where to start

1. [`docs/status/current-focus.md`](../status/current-focus.md): what's in flight.
2. [`CHANGELOG.md`](../../CHANGELOG.md): what changed lately.
3. [`docs/rules/agent-mandate.md`](../rules/agent-mandate.md): rules for agents and contributors.