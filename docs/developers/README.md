# Central developer guide

> **Dewey:** `DEV.OPS.060.101.BLD` *(proposed)* · **Work item:** `CNTRL-T-027` (#210)
>
> This guide explains how Central fits together, so you can build tools, plugins
> or packs for it, or work on the code base. It is not a full SDK. It points to
> the docs that own each topic instead of repeating them. The Figma side of this
> guide is the **Developers** page in the **Central — Team Library** file.

## 1. Vision

Central is one local hub for everything. It replaces the outside apps its owner
uses today (Anytype, Actual Budget, HubSpot, QuickBooks, invoicing tools, a mail
client, a calendar and Blocks) with one app and one vault on hardware you own.
Claude is the main agent on its dashboard, and the whole thing can run in one
Docker container.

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
| Vault key (local) | OS credential manager + host state secrets | [`vault-key-storage.md`](vault-key-storage.md), `crates/vault-keys` |
| Files and media | BLAKE3 content-addressed storage | `crates/storage-cas` |
| Sync and sharing | iroh P2P, UCAN capability tokens | `crates/db-sync` |
| Plugins | Wasm (wasmtime) or native IPC host | `crates/ext-runtime` |
| Local API | Loopback HTTP and in-process MCP | `crates/local-api` |
| Server | Headless axum node for a NAS or Docker | `apps/server-node`, `Dockerfile` |

The full stack, data model and guardrails are in
[`docs/ARCHITECTURE.md`](../ARCHITECTURE.md). Where the two differ, that file wins.

## 4. Architecture

### Repo map

| Folder | What it holds | Dewey layer |
|---|---|---|
| `apps/central-shell` | The desktop app: Slint UI (`ui/`) and the Rust that drives it (`src/`) | `SHL`, `CVS`, `AGT`, `MKT` |
| `crates/ui-bridge` | Turns vault data into Slint models | `SHL`, `CVS` |
| `crates/db-core` | Vault, objects, types, properties, queries | `ENG.VLT` |
| `crates/db-sync`, `storage-cas`, `ext-runtime` | Sync, files, plugin host | `ENG.SYN`, `ENG.CAS`, `ENG.EXT` |
| `crates/editor-block` | Block editor model | `CVS.BLK` |
| `plugins/ai` | Central agent, vector memory, voice, MCP (optional `plugin-ai`, #187) | `AGT`, `AGT.RUN`, `AGT.VEC` |
| `extensions/` | Tools (`tool-*`), connectors (`conn-*`), hardware bridges (`hw-*`) | `TOL`, `PLG` |
| `packs/` | Installable packs of types, views and templates | `PCK` |
| `docs/` | Governance, catalog, roadmap and tests ([`docs/README.md`](../README.md)) | `DEV.OPS` |

`docs/taxonomy/v4-modules.yaml` gives the `localPath` for each module that has one.

### Screen layout

| Zone | Module |
|---|---|
| Zone 1, dock / channels (200 / 64 / 0 px) | `SHL.DOK` |
| Zone 2, app rail & Bento rail (200 / 0 px) | `SHL.ARL` |
| Zone 3, top bar | `SHL.TOP` |
| Zone 4, main canvas (dashboards, editor, views, types) | `CVS.*` |
| Context rail (properties, edit type) | `SHL.CRL` *(live Figma `SHL.CRL` — proposed MAJOR rename)* |
| Central agent drawer | `AGT.DRW` |

### Types & Properties

The built-in catalog lives at [`docs/types-and-properties/types.md`](../types-and-properties/types.md)
and [`properties.md`](../types-and-properties/properties.md) (UI label **Types & Properties**;
directory path unchanged). Change a type or property there in the same PR as the code.

## 5. Dewey codes

Every part of Central has an address: `LLL.MMM.CCC.III.PPP`, for example
`CVS.BLK.140.003.DSK`.

- `LLL` is the layer (`SHL` shell, `CVS` canvas, `ENG` engines, `TOL` tools, `PLG` plugins…).
- `MMM` is the module (`BLK` block editor, `VLT` vault…).
- `CCC` is the component (100s headers, 200s main views, 300s cards and rows, 400s popovers…).
- `III` is the implementation (100s read, 200s write, 300s keys and drag…).
- `PPP` is the platform (`DSK` desktop shell, `COR` shared core).

The rules are in [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md).
New codes go to [`dewey-proposed.md`](../taxonomy/dewey-proposed.md) and need the
owner's OK.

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

Follow the three-stage pipeline in
[`docs/design/figma-to-slint-pipeline.md`](../design/figma-to-slint-pipeline.md)
(Figma → Slint plugin export, Figma MCP + Code Connect for screens, headless
visual verification). In short:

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

Full taxonomy (App, Plugin, Skill, Tool, Connector, Pack, Extension catch-all), **Community
Templates**, unified type/property library (§9), ownership tiers, and surfaces:
[`sdk/extension-types.md`](sdk/extension-types.md).

| You want to add | Put it in | Layer |
|---|---|---|
| An in-app tool (a timer, ledger, calculator) | `extensions/tool-*` | `TOL` |
| A bridge to an outside service | `extensions/conn-*` | `PLG` |
| Hardware support | `extensions/hw-*` | `PLG` |
| Types, views and templates for a use case | `packs/pack-*` | `PCK` |
| Agent skills (playbooks for Pepper) | marketplace / `extensions/skill-*` **(proposed)** | `MKT.SKL` / `AGT.SKL` **(proposed)** |
| Anything AI (host runtime) | the AI plugin crate (#187) | `AGT` |

Plugins run in the Wasm or IPC host (`crates/ext-runtime`) and only get the
access they are granted. Register a new module code in `v4-modules.yaml` when you
publish it.

## 8. How work flows

Issues move through the GitHub project board:

**Backlog → Design → To do → In progress → Done**

- **Backlog:** a rough draft.
- **Design:** done criteria, deliverables and design decisions are written down.
- **To do:** fully defined, blockers checked, ready for anyone to pick up.

Stage meanings: [`docs/issue-tracking/status-vocabulary.md`](../issue-tracking/status-vocabulary.md).
Work item IDs (`CNTRL-F`, `CNTRL-B`, `CNTRL-T`): [`docs/taxonomy/work-item-ids.md`](../taxonomy/work-item-ids.md).

### Pull requests

- Branch from `staging` and open the PR against `staging`. Never push to `main`.
- The PR title starts with the work item ID and the body links the issue.
- One test per Dewey ID. Extend the existing test instead of adding a second one.

### Local checks

GitHub Actions is off. Run the checks on your own machine and paste each summary
line in the PR. The commands are in
[`docs/testing/local-checks.md`](../testing/local-checks.md).

## 9. Where to start

1. [`docs/status/current-focus.md`](../status/current-focus.md): what's in flight.
2. [`CHANGELOG.md`](../../CHANGELOG.md): what changed lately.
3. [`docs/rules/agent-mandate.md`](../rules/agent-mandate.md): rules for agents and contributors.
