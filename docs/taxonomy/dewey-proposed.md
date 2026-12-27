# Dewey proposed codes inbox

**Version: 3.0.0** (paired with `dewey.md` **3.0.0**).

> **Promoted 2026-12-13.** The scaffold below was promoted into `dewey.md` 2.0.0 (§9: rule, X-ID grammar, full legend, crosswalk) on Powerline's instruction. This file stays as the decision record and the scratchpad for the next proposals.

### Workflow

1. **`dewey.md` is the canonical index.** It is versioned at **3.0.0** (paired with this file). Semver applies from here: **MAJOR** when an established code breaks, **MINOR** for additions, **PATCH** for fixes and clarifications.
2a. **Dewey changelog.** Every change to a code (added, renamed, moved, retired, dropped) is also listed in [`CHANGELOG.md`](CHANGELOG.md) in this folder, in the same commit. No Dewey change lands without a row there.
2. **`dewey-proposed.md` is the working scratchpad.** All incremental Dewey changes are drafted and iterated here first, marked **(proposed)**.
3. **Promotion:** a change moves from `dewey-proposed.md` into `dewey.md` **only** after **Powerline’s explicit approval**. On promotion, bump `dewey.md` per semver, add a changelog entry in **both** files, remove or mark the entry promoted in this file, and mirror the change in the Figma Team Library Dewey index ([`AGENTS.md`](../../AGENTS.md) §6 parity).
4. **Code-reuse rule (Joshua, 2026-12-12):** One concept → one three-letter **`MMM`**, reused at layer, module, and Marketplace tab (full prefix required). **`TMP`** = templates, **`PCK`** = packs, **`PLG`** = plugins (tab **`MKT.PLG`**), **`TOL`** = tools (layer **`TOL`**; hub **`HUB.TOL` (proposed)**), **`LYT`** = layouts. **`TPL`** and **`TUL`** **withdrawn**. Resolved in § Code-reuse resolutions below.
5. **Strict Marketplace tab scoping (Joshua, 2026-12-12):** Five type tabs — **`MKT.HUB`** · **`MKT.PCK`** · **`MKT.TMP`** *(deferred)* · **`MKT.PLG`** · **`MKT.TOL`** — each **single-kind**; **`MKT.STR`** = frame/search only. Remaining violations → § Strict tab scoping audit.

### Semantic versioning (this document)

- **MAJOR**: an established code breaks, meaning an existing code's meaning or address changes so that existing references break.
- **MINOR**: codes are added without breaking anything (new codes, types or layers).
- **PATCH**: fixes and clarifications.

From here on, version bumps on this document follow the rules above.

## Team Library unification audit · 2026-12-26 (proposed)

Central Team Library page-by-page Dewey audit (#768 / CNTRL-T-067). Nothing below promotes into `dewey.md` until Powerline approves; labels and retirements that are already mirrored in `dewey.md` §8–§9 are documentation parity only.

### Proposed live codes **(proposed)**

| Code | Figma / product name | Note |
|---|---|---|
| `CVS.QRY.010.010.DSK` | `card-preview-editor` | Query view chrome |
| `CVS.DSH.210.003.DSK` | `Home Command Center` | Space home dashboard frame. **Promoted to `dewey.md` 3.2.0, 2026-12-26** |
| `CVS.QRY.230.003.DSK` | *(Team Library row — confirm label on promotion)* | Query view band |
| `CVS.QRY.230.004.DSK` | *(Team Library row — confirm label on promotion)* | Query view band |
| `CVS.QRY.230.005.DSK` | *(Team Library row — confirm label on promotion)* | Query view band |
| `AGT.CMD.010.002.DSK` | *(Team Library row — confirm label on promotion)* | Agent CC chrome |

### Module rename **(promoted to `dewey.md` 3.0.0, 2026-12-26)**

**`SHL.CXR` → `SHL.CRL`** (Context Rail; Powerline, 2026-12-26). Same `CCC.III.PPP` on every slot; live code and tests updated.

### Proposed module **(proposed)**

| Module | Name | Live example |
|---|---|---|
| `SHL.BNT` | Bento | `SHL.BNT.010.101.DSK` — `bento-card` |

Product **Bento** replaces the retired **`SHL.WGT`** shell module name for dashboard tiles, app-rail cards and command cards. **`SHL.WGT`** remains the retired module mnemonic in superseded rows only.

### Proposed label renames (same Dewey code) **(proposed)**

| Code | Old Figma / doc label | New label |
|---|---|---|
| `SHL.ENT.011.027.DSK` | `widget-card` | `bento/command-card` |
| `SHL.ENT.011.045.DSK` | `dashboard-slot-card` | `bento-slot-card` |
| `PLG.TPO.310.101.DSK` | `tempo-widget` | `tempo-bento` |
| `SHL.SET.070.014.DSK` | `content-model` | **Types & Properties** |
| `SHL.SET.080.001.DSK` | `content-model-page` | **Types & Properties** page |

### Retired / archived candidates **(proposed)**

| Code | Component | Figma archive node | Note |
|---|---|---|---|
| `SHL.WGT.110.001.DSK` | `widget/header` | `1088:1719` | Archived in Team Library |
| `SHL.WGT.310.001.DSK` | `widget/container` | `1088:1724` | Archived in Team Library |
| `CVS.DSH.210.101.DSK` | `Global Command Center` | `1029:8` | Archived — confirm retirement vs `CVS.DSH.210.003` Home Command Center **(proposed)** |

### Corrected live status

`SHL.ENT.011.143.DSK` — **`file-dropzone`** is **live** in Team Library. Any earlier **(proposed) removed** claim in scratch notes is **withdrawn**.

---

## Legend

Segment codes used in this file. **LLL** = layer, **MMM** = module (written `LLL.MMM`); component (CCC), implementation (III) and platform (PPP) codes follow in the full address `LLL.MMM.CCC.III.PPP`. Status: **Adopted** = in `dewey.md` and the YAML registries today; the other values are **proposed** in this file and not adopted until Powerline approves.

**Definitions (terminology — CNTRL-T-067, 2026-12-26):**

- **Bento** = a shell-mounted card or slot surface (dashboard tile, app-rail module, command card). **Proposed** module: **`SHL.BNT`**. Retired product module name: **`SHL.WGT`** (archived `110.001`, `310.001`).
- **Tool** = *interactive*: takes input or changes data (a timer, add entry, a poll). Tools are built on one shared tool crate and can be supplied by apps, plugins, connectors or hubs; each tool records what provides it. The shell shows tools inside **Bentos**. (Not Slint **`std-widgets`** — that is the built-in Slint widget kit.)
- **`TOL`** = small tools that plug straight into the shell.

**Platform rule:** platform lives only in the PPP tail suffix (`.DSK`, `.AND`, `.MOB`, ...), never in a module code.

**Status tracker rule (proposed):** every code needs a status in one tracker, like a project board for codes, so broken parts are easy to find, test and fix. The tracker does not exist yet; the Status column of this Legend is its seed.

**Maintenance rule:** every batch that adds, renames, moves or retires a layer or module must update this legend in the same commit, and add a Changelog line.

### `SHL` — Shell Frame

Persistent chrome of the app: dock, app rail, title and top bars, context rail, settings, Bentos (see **`SHL.BNT`**), start menu.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `SHL.ENT` | Vault Entry | Vault unlock and entry: vault key field and the first window the user sees. Was `SHL.HST` (Window Host & Design Tokens). | Proposed rename |
| `SHL.TUT` | Tutorial | Tutorial and getting-started flow (stub). | Proposed |
| `SHL.DOK` | Dock | The dock of apps and channels (leftmost rail). Was `SHL.CHN` (Zone 1 Channels Rail). | Proposed rename |
| `SHL.ARL` | App Rail | The rail for the open app: spaces, types and nav links. Its top right holds the sync pill (`SHL.RAL.140.101`) and its top slot holds the conflict card (`SHL.CFL`), in flow; both fold away and hide whenever the rail hides. Was `SHL.SPC` (Zone 2 Space Sidebar). | Proposed rename |
| `SHL.TTL` | Title Bar | Title bar: the Central menu, the tab bar and the window controls (close, maximize, minimize). Was `SHL.TOP`. Slots `100.101`, `115.101` to `115.103`, `410.101`, `410.102` moved here 2026-12-14. | Proposed rename |
| `SHL.TOP` | Top Bar | The new top bar (second of the two bars). Reuses the retired code `SHL.TOP`. | Proposed |
| `SHL.CRL` | Context Rail | The rail on the right for the open object, and anything that pops out of it. Stays on top of the right-hand layout; the Agent CC chat docks below it as an `SHL.PNL` panel. Was `SHL.RSB`, `SHL.INS`, `SHL.CXR`. | Adopted 3.0.0 |
| `SHL.BNT` | Bento | Bento cards and layout primitives (`bento-card`, command cards, dashboard slots). **(proposed)**; live example `SHL.BNT.010.101`. | Proposed |
| `SHL.WGT` | Widgets *(retired module)* | Superseded by **`SHL.BNT`** for product surfaces; `110.001` and `310.001` archived. Keep mnemonic only in historical rows. | Retired **(proposed)** |
| `SHL.SET` | Settings & Vault Admin | Settings windows and vault administration. | Adopted |
| `SHL.STM` | Start Menu | Start menu (stub). | Proposed |
| `SHL.PNL` | Panels | Layout panels and slots that things are pinned to: context rail side (lower section), bottom row, dashboard areas. Bentos (`SHL.BNT` **(proposed)**), plugin views and the Agent CC chat (`AGT.CMD`) draw inside them. Moved from `CVS.PNL`. | Proposed move |
| `SHL.CFL` | Conflict Card | Card in the top slot of the app rail (`SHL.ARL`), in flow, shown only when sync cannot settle a clash itself: pick a winner for a multi-value conflict. Folds away and hides with the rail. Sync arbitration stays in core (`ENG.VLT`, `ENG.SYN`); `AGT` calls this shell card when needed. Was `AGT.ARB`. | Proposed move |
| `SHL.SHR` | Share | The share dialog (UI): the two-function share button, share out, and view or edit permissions. Part of retired `CVS.SHR`; rules live in `ENG.PRM`. | Approved 2026-12-14 |
| `SHL.NTF` | Notifications | Notification center in the shell: mentions, invites, replies. Core receives from any source; the chat plugin only posts to it. New. | Approved 2026-12-13 |

### `CVS` — Core Canvas

Zone 4 workspace modes: block editor, views, dashboards, query views, schema.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `CVS.BLK` | Block Editor | Block editor canvas: notes, blocks, object header and properties. | Adopted |
| `CVS.COE` | Co-editing | Live cursors, selections and "who is editing" markers on the canvas, on top of the CRDT sync. New. | Approved 2026-12-13 |
| `CVS.DSH` | Dashboard Canvas | Dashboards and bento layouts on the canvas. | Adopted |
| `CVS.QRY` | Query Views Engine | Query views over objects. | Adopted |
| `CVS.SCM` | Schema, Types & Templates | Object types, properties, templates and the type library. | Adopted |
| `CVS.TBL` | Table View | Table view. | Proposed |
| `CVS.KAN` | Kanban View | Kanban view. | Proposed |
| `CVS.CAL` | Calendar View | Calendar view. Replaces the earlier stub `CVS.CLD`. `CAL` is now used only here (calculators moved to `TOL.CLC`). | Proposed |
| `CVS.GRD` | Grid View | Grid view. | Proposed |
| `CVS.GPH` | Graph View | Graph view. | Proposed |

### `ENG` — Engines

Headless Rust engines that run without any UI: vault, sync, media storage, extension host, search, sharing data and the server node. Build, QA and docs tooling moved to `DEV`.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `ENG.VLT` | Vault Core | Vault core: objects, types, properties, CRDT store (`crates/db-core`). | Adopted |
| `ENG.SYN` | P2P Sync & UCAN | Peer-to-peer sync: Ed25519, UCAN, Iroh QUIC (`crates/db-sync`). | Adopted |
| `ENG.PRS` | Presence | Who is online and where: presence state per Space and object, typing and cursor positions, sent over the sync engine. Headless. New (multiplayer outline). | Approved 2026-12-13 |
| `ENG.MBR` | Members & Roles | Members of a shared Space, their roles, invites, join and leave; roles are enforced through `ENG.PRM`. Data half of the members list (was `CVS.SHR.220.201`, #137). Four preset roles (owner, editor, commenter, viewer); a Space owner can make custom roles by cloning a preset and toggling permissions such as edit, comment, invite, share. Headless. New. | Approved 2026-12-13 |
| `ENG.SWM` | Swarm | Peer hosting: members' devices serve encrypted, signed chat chunks when the owner is offline; consent, storage and bandwidth caps, Wi-Fi only by default. Headless. **Post-MVP.** | Approved 2026-12-13, post-MVP |
| `ENG.RDV` | Rendezvous | Introduces peers and relays when they cannot connect directly. Used by hubs and by the small introducer-only server for hub-less Spaces; never sees content. A role the server binary `ENG.SRV` can run. Headless. | Approved 2026-12-13 |
| `ENG.RET` | Retention & Expiry | Per-type retention property and optional per-object expiry date; peers drop copies when something expires or is deleted. Headless. | Approved 2026-12-13 |
| `ENG.CAS` | CAS Media | Content-addressed media and file storage: BLAKE3, thumbnails, lazy fetch (`crates/storage-cas`). | Adopted |
| `ENG.EXT` | Extension Host | Extension host: Wasm and IPC plugin runtime plus the plugin SDK (`crates/ext-runtime`, `crates/plugin-sdk`). Was `ENG.XRT` (Wasm/IPC Host). | Proposed rename |
| `ENG.SRH` | Vault Search | Local full-text search of the vault database, built into the binary (Tantivy, not Elasticsearch). No crate yet. | Proposed |
| `ENG.SRV` | Headless Server Node | Headless Docker / NAS server node: relay, CAS, intake, agent-ask (`apps/server-node`). | Adopted |
| `ENG.PRM` | Permissions & Sharing Data | Sharing and permissions data: a "where it's shared" property on every object plus a permissions table; works headless. Permission rules (security logic); the share dialog (UI) is `SHL.SHR`. Data half of retired `CVS.SHR`. | Approved 2026-12-14 |

### `DEV` — Dev Tooling

Development tooling that is never shipped inside the app: builds, releases, docs gates and tests. New layer, split out of `ENG`.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `DEV.OPS` | DevOps & Docs | Builds, releases, docs and Dewey gates, Windows installer. Was `ENG.OPS`. | Proposed move |
| `DEV.TST` | Smoke Tests | Smoke tests: Slint UI smoke harness, release smoke tests. Was `ENG.QAH` (Smoke QA). Also takes the example plugin `plugin-hello`, which tests use as a fixture (proposed move to `testing/`). | Proposed move |

### `TOL` — Installed Tools

Small interactive tools that plug straight into the shell (clock, timer, calculators, polls). Built on one shared tool crate; supplied by apps, plugins, connectors or hubs, and each tool records its provider. Ledger and invoicing moved to `APP`, Tempo to `PLG.TPO`.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `TOL.CLK` | Clock | Basic clock tool. | Proposed |
| `TOL.TMR` | Timer | Basic timer tool. | Proposed |
| `TOL.CLC` | Finance & Tax Calculators | Finance and tax calculators. Was `TOL.CAL`. Built in the shell today (`apps/central-shell/src/tol_cal.rs`); the code rename is a follow-up. | Proposed rename |
| `TOL.POL` | Polls | Polls and voting, meant for community hubs and supplied by the hub. Replaces `TOL.VOT` (voting folded in); may be split back out later. Also takes over `packs/pack-discourse-voting` (folded in 2026-12-13). | Proposed |

*Third-party tools are registered under `TOL` when published; none are pre-seeded. Each records the app, plugin, connector or hub that provides it.*

### `PCK` — Installed Packs

Installed packs and templates; one crate per pack. Stays small for now: planned first-party CRM and journal packs, otherwise mostly community packs published through `HUB.PCK`.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `PCK.CRM` | Sovereign CRM Pack | First-party CRM pack. No pack folder yet. | Planned |
| `PCK.JRN` | Second-Brain Journal Pack | First-party journal pack. No pack folder yet. | Planned |

*Folded in (2026-12-13): `packs/pack-discourse-voting` into `TOL.POL`, `packs/pack-freelance-ops` into `APP.LDG`, `packs/pack-community-events` into `HUB.PCK`. On hold: `packs/pack-media-library` (see the decisions section). Community packs published through `HUB.PCK` get a code from the hub when published.*

### `PLG` — Installed Plugins & Connectors

Plugins, including the connector subtype (bank, mail, calendar, hardware, MCP) and the ledger extensions. The AI is no longer a plugin: it is the `AGT` crate.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `PLG.BNK` | Bank Connect | Bank connect: ledger extension plugin, connector subtype (`plugins/finance`). Feeds `APP.LDG`. | Adopted |
| `PLG.INV` | Invoicing | Invoicing: ledger extension plugin. Replaces the withdrawn `APP.BIL` and the old `TOL.BIL` (Billbot Invoicing). | Proposed |
| `PLG.PAY` | Payroll | Payroll: ledger extension plugin. | Proposed |
| `PLG.TAX` | Tax | Tax: ledger extension plugin. | Proposed |
| `PLG.GML` | Gmail | Gmail connector. | Adopted |
| `PLG.GCL` | Google Calendar | Google Calendar connector. | Adopted |
| `PLG.NFC` | Solana-NFC Hardware | NFC hardware connector (`extensions/hw-solana-nfc`). | Adopted |
| `PLG.MED` | Media-Automation | Media automation connector: DaVinci / OBS IPC (`extensions/hw-media-automation`, a stub `src/lib.rs`). Origin: created 2026-10-22 by Cursor Agent in the headless backend workspace commit `461a398`; touched 2026-12-11 in CNTRL-F-043 (`8918bca`). | On hold |
| `PLG.ATP` | Anytype MCP | Anytype MCP connector (`extensions/conn-anytype-mcp`). | Adopted |
| `PLG.GIT` | GitHub | Full GitHub plugin: all GitHub read and write permissions and connector work (issues, pull requests, Projects, repositories), not just the Kanban. Includes the Projects Kanban bridge (`PLG.GIT.610.201`) and the `central-github-kanban` CLI (was the candidate `APP.GIT`). Plugin crate `plugins/conn-github-projects` (crate name later). | Proposed |
| `PLG.CHT` | Chat | Chat between people and with agents: channels, direct messages, threads, mentions. Agents join as participants, so agent chat and Central Talk voice dictation depend on this plugin. Plugin on top of core presence, members and notifications (#135). New. | Approved 2026-12-13 |
| `PLG.BRD` | Boards | Discussion boards and topics for a Space or hub. A plugin; hubs can install it and share it in their packs. May overlap `TOL.POL` (polls and the folded `pack-discourse-voting`). Confirmed under plugins 2026-12-13; the code is still pending approval. | Approved 2026-12-13 |
| `PLG.TPO` | Tempo | Tempo time blocking: pre-installed plugin (`plugins/tempo`, #317 / #319). Its watch (`.AND`) and phone (`.MOB`) builds use this same module code with a platform suffix. Was `TOL.TIM` (Time-Engine). | Proposed move |

### `AGT` — Agent & Agent Spaces

**Optional root crate** (optional to install), folder `agt/` at the repo root: the agent itself, formerly the plugin `PLG.AIX` (`plugins/ai`). Holds the agent runtime and Agent Spaces (command center, object view, router, run core, skills, vectors) and its companions: bring-your-own keys, voice providers, Central Talk. The old `PLG.AIX.*` slots are re-mapped into these modules in a follow-up (MAJOR).

| Module | Full name | Covers | Status |
|---|---|---|---|
| `AGT.CMD` | Agent CC Command Center | Agent CC: the global agent space, its chat and canvas. Absorbs the deprecated `APP.AGT` and, from the retired `AGT.DRW`, the drawer chrome and the object-context chat. The chat docks as a panel in an `SHL.PNL` slot (inspector lower section, or the bottom row). | Adopted |
| `AGT.PRF` | Agent Profile | Each agent's own profile (`plugins/ai/ui/agt/prf.slint`, component `AgtProfileView`): system prompt, routing and temperature, Space memory lock, tool grants, conversation thread, approval card. | Adopted, **post-MVP** |
| `AGT.RTR` | Model Router & Memory | Dual-model router, provider layer, ACP adapter, outside MCP client, one-shot CLI (`plugins/ai/src/agent/`). Lives only in the `agt` crate; nothing in core may depend on it. | Adopted |
| `AGT.BYK` | Bring-Your-Own Keys | Bring-your-own AI provider keys for the agent. Was `PLG.BYK`. | Proposed move |
| `AGT.VCE` | Voice Providers | Voice model providers: STT and TTS, including the remote speech endpoints (`PLG.AIX.610.103`, `630.104`). Was `PLG.VCE`. | Proposed move |
| `AGT.CTK` | Central Talk (retired) | Retired 2026-12-14. Agent chat reuses `PLG.CHT`; agents join the chat plugin as participants, and the voice slots are `PLG.CHT.650.101` to `650.105`. | Retired |
| `AGT.VEC` | Vector Store | Vector and semantic search for AI memory; lives with the AI (`plugins/ai/src/memory`). Was `ENG.VEC`. | Proposed move, **post-MVP** |
| `AGT.RUN` | Agent Run | Agent run core: crate manifest and registration, policy gate, rules, delegation, child-process supervisor. Receives the non-voice `PLG.AIX.*` slots. | Proposed |
| `AGT.SKL` | Skills | Agent skills; agent-only, not listed in the Marketplace. Live in the `agt/skills/` folder inside the agt crate. | Proposed |

### `APP` — Applications

Dock applications with their own lifecycle and UI surfaces (first- and third-party).

| Module | Full name | Covers | Status |
|---|---|---|---|
| `APP.LDG` | Ledger | Finance core: accounts, transactions, budgets, reports. Holds the six sub-codes of the old `TOL.LDG`, numbers unchanged (`010.201`, `110.201`, `210.201`, `220.201`, `310.101`, `510.501`). Was `TOL.LDG` (Ledger-Finance). Takes over `packs/pack-freelance-ops`. Ledger extensions are the plugins `PLG.INV`, `PLG.BNK`, `PLG.PAY`, `PLG.TAX`. Can supply its own tools. | Proposed move |
| `APP.HME` | Home Assistant | Home Assistant app: see and use the user's Home Assistant instance from Central. Implementation (embedded webview tab, iframe, or a plugin over the REST and WebSocket API) is undecided. Epic CNTRL-F-134 (#434). New. | **Proposed** (2026-12-13, awaiting Powerline) |
| `APP.BRW` | Internal Browser | Internal browser: an embedded webview so a Central tab can show a web page. Engine choice (system webview or Chromium/CEF) is undecided. Epic CNTRL-F-135 (#435). First consumer: `APP.HME`. New. `WEB` was avoided because it is the WebAssembly platform code. | **Proposed** (2026-12-13, awaiting Powerline) |

### `MKT` — Marketplace

Universal storefront for discovering and installing extensions; one tab per extension kind.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `MKT.STR` | Storefront Frame & Search | Storefront frame and search; no listings of its own. | Adopted |
| `MKT.HUB` | Hubs Tab | Hubs tab, a portal: each hub page opens with a short profile of what the hub is about, then links to its packs, plugins and tools on the other tabs. Approved 2026-12-13 (option B). | Adopted |
| `MKT.PCK` | Packs Tab | Packs tab: installed packs. | Adopted |
| `MKT.PLG` | Plugins Tab | Plugins tab: plugins including connectors. | Adopted |
| `MKT.TOL` | Tools Tab | Tools tab: tools only. | Adopted |
| `MKT.TMP` | Templates Tab | Templates tab, templates only. | Deferred |
| `MKT.APP` | Apps Tab | Apps tab: hosts the apps and the `AGT` crate (beside Ledger, `APP.LDG`); not deferred. There is no special `AGT` entry on the Plugins tab. Approved 2026-12-13. | Approved, pending promotion |

### `HUB` — Community Hub

Community hub and contributions that feed the Unified Library.

| Module | Full name | Covers | Status |
|---|---|---|---|
| `HUB.CUS` | Custom User-Hosted Hub | User-hosted community hub. The hub's profile is an Organization object required by this module, with hub fields such as topic and rules, set in the hub manifest. | Adopted |
| `HUB.HST` | Hub Host | The hub server role: holds the full chat history for its Spaces, is the source of truth, and acts as the rendezvous point (via `ENG.RDV`). An extension, not core. A role the server binary `ENG.SRV` can run. | Approved 2026-12-13 |
| `HUB.TMP` | Community Templates | Community surface templates (dashboards, canvas presets). | Proposed, post-MVP |
| `HUB.COM` | Community Types & Properties | Community-uploaded object types and properties. | Proposed |
| `HUB.SWS` | Shared Workspaces | Shared community workspaces. | Proposed |
| `HUB.PCK` | Community Packs | Community pack upload and publish. Takes over `packs/pack-community-events`. A community pack published through it gets its code from the hub when published. | Proposed |
| `HUB.LYT` | Layouts & Dashboards | Layout and dashboard product contributions. | Proposed, post-MVP |
| `HUB.TOL` | Community Tools | Community tool upload and publish. | Proposed |

## Changelog

### 2.3.0 (2026-12-25)
**MINOR.** 14 proposed codes approved and promoted: `SHL.ENT.011.077` to `011.089` and `SHL.RAL.420.001`. See `dewey.md` 2.3.0.

### 2.2.1 (2026-12-25)
**PATCH.** Inspector renamed Context Rail: `SHL.INS` → `SHL.CXR`. Pairs this file with `dewey.md` again (2.1.0 to 2.2.1). See `dewey.md` 2.2.1 (`SHL.CRL` in 3.0.0).

### 2.0.5 (2026-12-14)
**PATCH.** `CVS.SHR.*` slots renumbered to `SHL.SHR.*` and `ENG.MBR.*`. See `dewey.md` 2.0.5.

### 2.0.4 (2026-12-14)
**PATCH.** Share split (`SHL.SHR` UI, `ENG.PRM` rules), `ENG.MBR` and the Organization slot `310.206` approved. See `dewey.md` 2.0.4.

### 2.0.3 (2026-12-14)
**PATCH.** `AGT.CTK` retired in favour of `PLG.CHT` (agents join chat as participants; agent chat depends on the chat plugin); title bar slots moved to `SHL.TTL`. See `dewey.md` 2.0.3.

### 2.0.2 (2026-12-13)
**PATCH.** Crosswalk renames applied in code. See `dewey.md` 2.0.2.

### 2.0.1 (2026-12-13)
**PATCH.** Label rename only (Pepper to Central agent, Pepper HQ to Agent CC). See `dewey.md` 2.0.1.

### 2.0.0 (2026-12-13)
**MAJOR.** Promoted into `dewey.md` 2.0.0 (see its changelog). X-ID grammar and Company→Organization resolved.

### 1.0.0 (2026-12-12)

**MAJOR** (CNTRL-T-039 / PR #367): **`MKT.THB` → `MKT.HUB`**, **`MKT.TPK` → `MKT.PCK`**, **`MKT.TPL` → `MKT.PLG`** (plugins tab); **`TPL` retired**; **`MKT.TMP`** = deferred templates tab; **`HUB.TPL` → `HUB.TMP`**; **strict single-type tab scoping**; hub renames **`HUB.CTM`→`HUB.COM`**, **`HUB.WSP`→`HUB.SWS`**, **`HUB.UPK`→`HUB.PCK`**, **`HUB.UTL`→`HUB.TOL`**; **`TUL` withdrawn**. Joshua 2026-12-12. **`AGT.CTK`**, **`PLG.AIX`→`AGT`**, **`AGT.SKL`**; Marketplace §1–§2. **Reconcile with PR #372** (`0.2.1`) at merge.

### 0.3.0 (2026-12-12)

**MINOR** (CNTRL-T-039 / PR #367): **`HUB`** / **`MKT`** / **`PLG`** connector subtype; **`PLG.CHT`** Central Talk = **full plugin** (not connector); **`PLG.AIX` → `AGT` annotated** (**MAJOR** follow-up); **`AGT`** Agent CC; **`AGT.SKL`**; Joshua approvals 2026-12-12; Marketplace **§1 Connectors filter withdrawn**; **§2 unified Marketplace** (no **`MKT.EXT`**). **Reconcile with PR #372** (`0.2.1`) at merge.

### 0.2.0 (2026-12-12)

Baseline after the refactor; adds the **APP** layer (#370), semver rules, and the full proposed list (**APP**, **APP.SKL**, **AGT**, **HUB.TMP**, migration flags, manifest hooks); supersedes **`SHL.APP`**, **`MKT.SKL`**, **`AGT.SKL`**. CNTRL-T-041; overlaps PR #367.

### Pre-semver history

Historical per-topic proposal sections below predate document semver pairing with `dewey.md`.

---

## Code-reuse rule — resolutions (Joshua, 2026-12-12)

| Topic | Decision |
|---|---|
| **Templates mnemonic** | **`TPL` retired.** Storefront **`MKT.TPL.*` → `MKT.PLG.*`** (plugins tab). **`MKT.TMP` (Templates Tab)** = deferred **templates-only** tab. **`HUB.TPL.*` → `HUB.TMP.*`**. Remap: `tplRetired20261212` in `v4-remap-from-v2.yaml`. |
| **Plugins tab mnemonic** | **`MKT.PLG` (Plugins Tab)** adopted (layer **`PLG`**). Connector-subtype plugins stay on this tab (**`MKT.CNP` (retired) withdrawn**). |
| **Tools tab** | **`MKT.TOL` (Tools Tab) adopted** (Joshua 2026-12-12). **`MKT.TTL` (Tools Tab (old)) retired #213** → **`MKT.TOL` (Tools Tab) reinstated**; Tools chip **removed** from **`MKT.PLG.110.101`**. Remap: `mktTtlToTolReinstated20261212`. |
| **Aligned (no change)** | **`PCK` / `HUB.PCK` (Community Packs) / `MKT.PCK` (Packs Tab)**; **`LYT` / `HUB.LYT` (Layouts & Dashboards)**; **`HUB.COM` (Community Types & Properties)** (not COM layer). |

---

## Marketplace tab decisions — Approved by Joshua (Powerline), 2026-12-12

Recorded from Powerline review of PR #367. **Five type tabs (Joshua 2026-12-12):** **`MKT.HUB`**, **`MKT.PCK`**, **`MKT.TMP`** *(deferred)*, **`MKT.PLG`**, **`MKT.TOL`**, plus **`MKT.STR`** frame. **`TPL`** retired; **`MKT.TOL`** reinstated (#213 Tools chip undone). Strict scoping audit below.

### 1. Connectors storefront filter (withdrawn)

**Withdrawn by Joshua (Powerline), 2026-12-12.** There is **no Connectors filter chip** on the Plugins tab — connector-subtype plugins are **listed with other plugins** on **`MKT.PLG`**.

**Still in force:** **`MKT.CNP`** is **withdrawn** as a separate Connectors tab/module (see Superseded table). **Connectors remain a subtype of plugins under `PLG`**, not a separate extension type. Connector-subtype modules: **`PLG.BNK`**, **`PLG.GML`**, **`PLG.GCL`**, **`PLG.NFC`**, **`PLG.MED`**, **`PLG.ATP`**, proposed **`PLG.GIT`**, and the proposed ledger extensions **`PLG.INV`**, **`PLG.PAY`**, **`PLG.TAX`**. *Superseded 2026-12-13 (Plugins batch):* the AI and its companions (**`AGT.BYK`**, **`AGT.VCE`**, **`PLG.CHT`**) are no longer plugins; they live in the optional **`AGT`** crate. See **Plugins batch decisions**.

### 2. Unified Marketplace (plugins alongside all extensions)

**Revised by Joshua (Powerline), 2026-12-12.** There is **no** separate Extensions view or tab and **no** proposed **`MKT.EXT`** module. **Plugins** (including connector-subtype **`PLG.*`**) surface **directly in the Marketplace** alongside tools, apps, community hubs, templates, packs, layouts, and dashboards — the same universal storefront, not a special tab or view.

**Extensions** (umbrella, Marketplace): plugins (connectors included), tools, apps, community hubs, templates, packs, layouts, and dashboards. **Skills are not extensions on the Marketplace** — agent-only under **`AGT.SKL`** in **Agent CC** (`AGT`); see §4.

> **Direction approved:** plugins surface in the unified Marketplace alongside other extension types; the dedicated **`MKT.PLG`** tab is **adopted** with **strict single-type** contents (Joshua 2026-12-12).

*Supersedes (2026-12-12, withdrawn):* conditional Plugin tab / general Extensions view (**`MKT.EXT`**) when the catalog is small — see conflict note in PR history; **do not implement `MKT.EXT`.**

### 3. Templates tab deferred

**Approved by Joshua (Powerline), 2026-12-12.** *Verbatim:* Templates tab deferred until template volume crowds the storefront. **`MKT.TMP`** — **templates-only** tab — is **deferred** (not withdrawn). Until it ships, docs may mention **`MKT.HUB`** / **`MKT.PCK`** as *interim discovery* paths; **strict tab scoping** forbids non-template install rows on those tabs when template UX lands on **`MKT.TMP`**. *Formerly `MKT.HCT`.*

### 4. Skills are agent-only

**Approved by Joshua (Powerline), 2026-12-12.** *Verbatim:* Skills are agent-only. They belong with the agent runtime under **`AGT`**, not as a Marketplace tab or a Marketplace Apps section. They surface in the Agents app (Agent CC) instead. **`AGT.SKL`** **(proposed)** replaces **`APP.SKL`**. Skills are **not** listed on **`MKT.*`**; catalogue/install UI lives under **`AGT.*`** (Agent CC).

### 5. Central AI (`PLG.AIX`) → Agent CC app (`AGT`)

> **Superseded in part (2026-12-13, Plugins batch):** `PLG.AIX` becomes the optional `AGT` crate itself, and `PLG.BYK`, `PLG.VCE`, `PLG.CTK` are now `AGT.BYK`, `AGT.VCE`, `AGT.CTK`. The old `PLG.AIX.*` to `AGT.*` plan below is replaced by a re-map into the `AGT` modules. Text below is kept as history.

**Approved by Joshua (Powerline), 2026-12-12.** Central AI is **not** a connector-type plugin. It moves to the **`APP`** layer as **Agent CC / Central agent** (**`AGT`**, epic [#369](https://github.com/PoweredUpLabs/Central/issues/369)). Companion **connector-subtype** plugins: **`AGT.BYK`** (BYO AI keys), **`AGT.VCE`** (voice model providers). Companion **full plugin** (not connector subtype): **`PLG.CHT`** **Central Talk** — own GUI surfaces, backend server binaries, dedicated plugin crate; **binary distribution** alongside the crate **(proposed)** — see extension guide §1.9.

**This PR (docs only):** **`PLG.AIX.*` codes, `plg_aix_*` tests, `plugins/ai` crate unchanged.** Annotate in `dewey.md`; **no** `subtype: connector` on AIX in YAML.

### 6. Central Talk (`PLG.CHT`) — full plugin companion

> **Superseded in part (2026-12-13, Plugins batch):** `PLG.AIX` becomes the optional `AGT` crate itself, and `PLG.BYK`, `PLG.VCE`, `PLG.CTK` are now `AGT.BYK`, `AGT.VCE`, `AGT.CTK`. The old `PLG.AIX.*` to `AGT.*` plan below is replaced by a re-map into the `AGT` modules. Text below is kept as history.

**Approved by Joshua (Powerline), 2026-12-12.** **Central Talk** is a **standalone `PLG` plugin** companion to **Agent CC** (`AGT`), **not** a connector-subtype plugin. It has its **own GUI**, **backend binaries** (voice/talk server), **plugin crate**, and **`MKT.PLG`** install card. Marketplace/host **MUST** support **per-platform binary artifacts** **(proposed)** — **`binary_distribution`** in extension guide §1.9.

**`PLG.AIX` → migration candidates (docs only, no code moves in PR #367):** these adopted **`PLG.AIX.*`** slots **likely move** to **`PLG.CHT`** (Central Talk plugin), not **`AGT`**, in the MAJOR migration:

| Current code (adopted, unchanged today) | Likely target module | Notes |
|---|---|---|
| `PLG.AIX.610.103.COR` | **`AGT.CTK` (Central Talk)** **(candidate)** | Remote STT (`POST /v1/audio/transcriptions`) |
| `PLG.AIX.630.104.COR` | **`AGT.CTK` (Central Talk)** **(candidate)** | Remote TTS (`POST /v1/audio/speech`) |
| `PLG.AIX.650.101.COR` | **`PLG.CHT` (Central Talk)** **(candidate)** | Voice turn loop (STT → agent → TTS) |
| `PLG.AIX.650.102.COR` | **`PLG.CHT` (Central Talk)** **(candidate)** | Barge-in |
| `PLG.AIX.650.103.COR` | **`PLG.CHT` (Central Talk)** **(candidate)** | Voice grantees / STT-TTS enablement |
| `PLG.AIX.650.104.COR` | **`PLG.CHT` (Central Talk)** **(candidate)** | Live turn loop (mock HTTP) |
| `PLG.AIX.650.105.COR` | **`PLG.CHT` (Central Talk)** **(candidate)** | Live turn blocked when grantee disabled |

Remaining **`PLG.AIX.*`** (manifest, agent policy, rules, delegate, child supervisor, …) **candidates for `AGT`** — full **`PLG.AIX.*` → `AGT.*` / `PLG.CHT.*` map** drafted in follow-up PR.

### Migration plan (code moves — not this PR)

| Item | Action | Semver |
|---|---|---|
| **`PLG.AIX.*` → `AGT.*`** | Draft full slot mapping in follow-up PR | **MAJOR** at promotion (next major, e.g. **1.0.0** on `dewey.md`) |
| Agent CC companion modules | `AGT.BYK` (Bring-Your-Own Keys), `AGT.VCE` (Voice Providers), `PLG.CHT` (Central Talk, plus binaries), all inside the optional `AGT` crate | MINOR/MAJOR per slot |

### Deferred `MKT` modules (not withdrawn)

| Code | Meaning | Source |
|---|---|---|
| `MKT.TMP` (Templates Tab) | Dedicated **templates-only** tab (`HUB.TMP` (Community Templates) listings, layout products when typed as templates) | **Deferred**. *Formerly `MKT.HCT`.* |
| `MKT.APP` (Apps Tab) | **Apps-only** tab (`APP.*`) | **Proposed** only. |

### 7. Tools tab reinstated (`MKT.TOL`)

**Approved by Joshua (Powerline), 2026-12-12.** Add **`MKT.TOL`** — **tools-only** Marketplace tab. **Remove** the **Tools** chip from **`MKT.PLG.110.101`**. Listings with manifest **`category = tools`** install on **`MKT.TOL`**. *Note:* **`MKT.TTL` retired #213** (folded into Plugins Tools chip); **`MKT.TOL` reinstated as dedicated tab (Joshua 2026-12-12).*

---

## Strict tab scoping audit (Joshua, 2026-12-12)

**Rule:** each **`MKT.<MMM>`** type tab lists **one extension kind** only. **Resolved:** Tools chip → **`MKT.TOL`** (§7). Remaining violations documented for Joshua.

### Extension kinds with **no** adopted Marketplace tab today

| Kind | Layer / module | Notes |
|---|---|---|
| **App** | **`APP.*` (proposed)** | **`MKT.APP` (proposed)** only. |
| **Skill** | **`AGT.SKL` (proposed)** | Agent CC only — **not** on **`MKT.*`**. |
| **Layout / dashboard product** | **`HUB.LYT` (proposed)** | No tab; future **`MKT.TMP` (Templates Tab)** and/or pack paths. |
| **Extension catch-all** | **`extensions/<id>/`**, **`hw-*`** | Local / pack dep. until listed. |
| **Unified Library browse** | **`CVS.SCM` (proposed)** | Settings **Types & Properties** — not **`MKT`**. |
| **Community template (atomic)** | **`HUB.TMP` (proposed)** | No **`MKT.TMP` (Templates Tab)** UI yet. |

### Violations (product UI / registry)

#### 1. `MKT.PLG.110.101` — **Community hubs** category chip

- **Codes:** `MKT.PLG.110.101.DSK` (chip `community-hubs`); `Category::CommunityHubs`.
- **Files:** `plugins.slint`; `crates/plugin-sdk/src/manifest.rs`; `plugin-sdk` tests.
- **Issue:** Hub-themed **plugin** category on **`MKT.PLG`** — blurs **`MKT.HUB`** (hub join) vs hub-labelled plugins.
- **Options:** (A) Drop chip; hub join only on **`MKT.HUB`**. (B) Rename chip to a plugin-only label (e.g. “Hub connectors”) if entries are **`PLG.*`**. (C) Move hub-join plugins to **`MKT.HUB`** as a subsection *(violates strict hubs-only unless redefined)*.

#### 2. `MKT.PCK.210.203` — pack offer UI on **Plugins** / **Tools** tabs

- **Codes:** `MKT.PCK.210.203.DSK` (`offer:` / `confirm:` accessible values).
- **Files:** `plugins.slint`, `tools.slint`; `marketplace_plugins.rs`, `marketplace_tools.rs`; `mkt_pck_210_203.rs`.
- **Issue:** **Pack** install confirmation renders on **`MKT.PLG`** / **`MKT.TOL`** (cross-type chrome; Dewey prefix **`MKT.PCK`**).
- **Options:** (A) Move offer modal to **`MKT.PCK`** tab or global **`MKT.STR`** frame. (B) Re-home Dewey to **`MKT.PLG.210.2xx`** / **`MKT.TOL.210.2xx`**. (C) Silent auto-install required packs without pack-themed UI.

#### 3. Documentation vs strict **hubs-only** (`MKT.HUB`)

- **Codes:** `MKT.HUB.210.201.DSK` scope text; extension guide §8.1 rows for templates/packs/tools **publish** on **`MKT.HUB`**.
- **Files:** `docs/taxonomy/dewey.md`; `docs/developers/sdk/extension-types.md` §8.1.
- **Issue:** Aspirational **multi-type hub publish** conflicts with **hubs-only** tab rule for shopper UI.
- **Options:** (A) Hub tab = join/browse **hub host** only; all publishes go to type tabs. (B) **`MKT.HUB`** = hub **portal** with deep links to **`MKT.TMP`/`PCK`/`TOL`** installs *(frame, not mixed lists)*. (C) Defer strict scoping for hub **publish** until hub product ships.

---

## Pending proposals (master list)

Every row is **(proposed)** until Powerline approves and the code moves into `dewey.md`. Source = work item / PR that introduced the proposal.

| Code | Source | One-line meaning |
|---|---|---|
| `APP` (Applications) | #370, CNTRL-T-041 | **LLL layer** — first- and third-party **applications** with own lifecycle and UI surfaces (dock, taskbar, Wear OS, phone). |
| `APP.AGT` (Agent CC) | #369, CNTRL-F-083; AGT batch | **Deprecated 2026-12-13** — everything moves into the `AGT` layer; the Agent CC command center is `AGT.CMD`. |
| `PLG.AIX` (Central AI Plugin) → `AGT` (Agent CC) | #369, PR #367 | **Migration plan** — `PLG.AIX.*` slot map to `AGT.*` drafted in follow-up; **MAJOR** at promotion. Codes unchanged this PR — **Approved by Joshua (Powerline), 2026-12-12**. |
| `AGT.BYK` (Bring-Your-Own Keys) | #369, PR #367; Plugins batch | **MMM (proposed)** — bring-your-own AI provider keys, inside the optional `AGT` crate. Was `PLG.BYK` (connector subtype). *Powerline decision.* |
| `AGT.VCE` (Voice Providers) | #369, PR #367; Plugins batch | **MMM (proposed)** — voice model providers (STT/TTS), inside the optional `AGT` crate. Was `PLG.VCE` (connector subtype). *Powerline decision.* |
| `AGT.CTK` (Central Talk, **retired 2026-12-14**, now `PLG.CHT`) | #369, PR #367; Plugins batch | **MMM (proposed)** — **Central Talk**: GUI, backend binaries, binary distribution (`binary_distribution`), inside the optional `AGT` crate. Was `PLG.CTK`. **Approved by Joshua (Powerline), 2026-12-12** as a companion; moved under `AGT` 2026-12-13. |
| `APP.AGT.210.201.DSK` | #369, PR #367; AGT batch | **Deprecated** — Agent CC command center / hub canvas surface slot; now `AGT.CMD.210.209.DSK` (210.201 is already taken in `AGT.CMD`). |
| `AGT.SKL` (Skills) | #366, PR #367 | **MMM (proposed)** — agent **Skill** extension artifacts on **`AGT`** layer (agent runtime). **Approved by Joshua (Powerline), 2026-12-12** — not a Marketplace listing. |
| `AGT.SKL.210.201.DSK` | #366, PR #367 | Skill detail + enable in **Agent CC** (`AGT.*`) — pre-install summary **(proposed)**. |
| `APP.HST.*` | #370, PR #367 | **Dropped 2026-12-13** — the shell is core (`SHL`), not a dock app. |
| `APP.SRV.*` | #370, PR #367 | **Dropped 2026-12-13** — the server is core (`ENG.SRV`), not a dock app. |
| `APP.GIT.*` | #370, PR #367 | **Moved 2026-12-13** to the plugin `PLG.GIT` (GitHub). |
| `APP.TIM.*` | #366, PR #367 | **Retired candidate (2026-12-13)** — folded into the plugin `PLG.TPO`; watch and phone builds are platform suffixes (`.AND`, `.MOB`), not modules. |
| `HUB.TMP` (Community Templates) | #366, PR #367 | **MMM module** — Community **surface template** families under hubs. |
| `HUB.TMP.DSH.110.201.DSK` | #366, PR #367 | Community dashboard / bento layout publish slot. |
| `HUB.TMP.CVS.110.201.DSK` | #366, PR #367 | Cross-module Zone 4 canvas preset bundle slot. |
| `HUB.COM` (Community Types & Properties) | #366, PR #367 | **MMM (proposed)** — community-uploaded **object types & properties**; intake → Unified Library (`lib:*`). *Powerline decision.* Formerly proposed as `HUB.CTM` (renamed by Joshua, 2026-12-12). `HUB.COM` (Community Types & Properties) is a HUB module, not the withdrawn COM layer; there is still no COM layer. |
| `HUB.SWS` (Shared Workspaces) | #366, PR #367 | **MMM (proposed)** — **shared community workspaces**. *Powerline decision.* Formerly proposed as `HUB.WSP` (renamed by Joshua, 2026-12-12). Collision check: no `HUB.SWS` (Shared Workspaces) or other `*.SWS` MMM in `v4-modules.yaml` or adopted codes (historical `HUB.SUB` remap only). |
| `HUB.PCK` (Community Packs) | #366, PR #367 | **MMM (proposed)** — **community pack upload/publish**; bundled types/properties → Library; installed runtime stays **`PCK`/`MKT.PCK` (Packs Tab)**. *Powerline decision.* Formerly proposed as `HUB.UPK` (renamed per code-reuse rule, Joshua 2026-12-12). |
| `HUB.LYT` (Layouts & Dashboards) | #366, PR #367 | **MMM (proposed)** — **layout/dashboard product** contributions (e.g. CRM/budgeting layout packs bundling templates, schema, layout). *Powerline decision.* Distinct from atomic **`HUB.TMP` (Community Templates)** singles. |
| `HUB.TOL` (Community Tools) | #366, PR #367 | **MMM (proposed)** — **community tool upload/publish**; installed runtime **`TOL`**; install **`MKT.TOL` (Tools Tab)**. Formerly `HUB.UTL`. **`TUL` withdrawn**. |
| Unified Library HUB intake | #366, PR #367 | All **`HUB`** contributions (templates, objects, properties, packs, layouts, tools) **MUST** normalize to **`lib:type:*` / `lib:prop:*`** (§9 extension guide). |
| `MKT.APP` (Apps Tab) | #366, PR #367 | **MMM (proposed)** — **Apps** storefront tab (`APP.*` crates only; **no Skills**). No `MKT.APP` (Apps Tab) in `v4-modules.yaml` today. |
| `MKT.PCK.210.202.DSK` | #138, #214, PR #367 | **Pending promotion.** Quick-add type pack (install/remove); implemented 🧪, missing from `dewey.md` adoption list until review. |
| `MKT.PCK.210.203.DSK` | PR #367 | **Pending promotion.** Plugin install offers dependent type packs first; implemented 🧪 (tests `mkt_pck_210_203_*`), in `dewey.md` but its home tab is under review (see the open question on the pack offer). |
| `COM` layer | #366, PR #367 | **Withdrawn** — community content uses **`HUB`**, not a separate **`COM`** layer. |
| `PLG.GIT` (GitHub Projects) | #366, PR #367 | **MMM module** — GitHub Projects connector (`conn-github-projects`; allow-list uses id today). **`subtype: connector`** when adopted — **Approved by Joshua (Powerline), 2026-12-12**. |
| `PLG.GIT.610.201.DSK` | CNTRL-T-010, `docs/roadmap.md` | GitHub Projects Kanban bridge (operator sync). |
| `PLG.TPO.410.101.AND` | #366, PR #367; TOL batch | Tempo **Wear OS** surface (`AND` platform). Was `TOL.TIM.410.101.AND`. |
| `PLG.TPO.210.201.MOB` | #366, PR #367; TOL batch | Tempo **phone** canvas surface (`MOB` platform). Was `TOL.TIM.210.201.MOB`. |
| `plugin.toml` `[[surfaces]]` | #366, PR #367 | Explicit surface declarations on Plugin/Extension hosts (product model; seams today). |
| `plugin.toml` `distribution` | #366, PR #367 | `local` \| `marketplace` \| `hub` distribution trust separation. |
| `library_id` | #366, PR #367 | Canonical `lib:type:*` / `lib:prop:*` on pack/template manifest rows (§9 unified library). |
| `SHL.ENT.010.003.ARC.DSK` | CNTRL-F-085 | **(proposed)** Archived Lucide icon SVG snapshots (`ui/icons/archived-lucide/`). |
| `packs/unified-library/registry.json` | #366, PR #367 | Versioned machine registry for canonical types/properties. |
| `ENG.SYN.240.205.COR` | CNTRL-F-080, #350 | Vault key in OS credential manager (`PartitionedSecretStore`). |
| `ENG.VLT.320.284.COR` | #198, CNTRL-F-035 | Up property (Zettelkasten parent note). |
| `ENG.VLT.320.285.COR` | #198 | Across property (related notes). |
| `ENG.VLT.320.286.COR` | #198 | Library property (library code select). |
| `ENG.VLT.320.287.COR` | #204, CNTRL-F-040 | Full width type property (`full_width`). |
| `ENG.VLT.320.288.COR` | #204 | Properties view type property (`properties_view`). |
| `ENG.VLT.320.290.COR`–`299.COR` | #141, CNTRL-F-015 | Agent run object properties (`run_agent`, …, `run_conversation`). |
| `ENG.VLT.321.201.COR` | #141 | Rule text property. |
| `ENG.VLT.321.202.COR` | #141 | Rule agent property. |
| `DEV.OPS.060.101.BLD` | #210 | Developer guide document slot (`docs/developers/README.md`). |
| `DEV.OPS.070.101.BLD` | #211 | Central promo video (TikTok / Instagram). |
| `SHL.RAL.120.201.DSK` | #122 | Space settings button beside space name. |
| `SHL.SET.080.001.DSK` | #122 | Space settings window frame. |
| `SHL.SET.080.101.DSK` | #122 | Space settings nav row. |
| `CVS.SCM.210.110.DSK` | #122 | Settings › **Types & Properties** › Object types page. Promoted in `dewey.md` 3.4.0. |
| `CVS.SCM.230.110.DSK` | #122 | Settings › **Types & Properties** › Properties page. |
| `CVS.SCM.210.120.DSK` | #122 | Type layout preview beside edit-type sidebar. |
| `CVS.SCM.210.204.DSK` | #122 | Layout settings on type. |
| `CVS.SCM.230.102.DSK` | #122 | Property name field in property sidebar. |
| `SHL.RAL.320.205.DSK` | #198 | Description show/hide switch on editing type sidebar. |
| `CVS.BLK.120.103.DSK` | #198 | Header property chip in featured row. |
| `CVS.BLK.120.301.DSK` | #198 | Header property tip popover. |
| `SHL.RAL.350.207.DSK` | #233, CNTRL-F-047 | App rail Bento rail Edit Bentos / Done control. |
| `SHL.RAL.350.102.DSK` | #233 | Widgets manage-sections control. |
| `SHL.ENT.040.201.DSK` | #351, CNTRL-F-081 | `VaultKeyField` Gaussian-blur vault key input. |
| CRATE-PER-ITEM rule | #366, PR #367 | **Normative:** one crate per marketplace-listed item; MKT browse/install only (§1.9). |

### Superseded (do not use)

| Withdrawn | Superseded by | Source |
|---|---|---|
| `SHL.APP` (module) | **`APP`** layer + per-app `APP.<MMM>` modules | #366, PR #367 |
| `MKT.SKL` (module) | **`AGT.SKL` (proposed)** | #366, PR #367; Joshua 2026-12-12 |
| `APP.SKL` (module) | **`AGT.SKL` (proposed)** | #366, PR #367; **Approved by Joshua (Powerline), 2026-12-12** |
| `MKT.CNP` (module) | **(withdrawn)** — no separate Connectors tab; list on **`MKT.PLG` (Plugins Tab)** with other plugins | #366, PR #367; decision §1 withdrawn Joshua 2026-12-12 |
| `MKT.EXT` (module) | **(withdrawn)** — unified Marketplace; no separate Extensions tab/view | #366, PR #367; decision §2 revised Joshua 2026-12-12 |
| `COM` layer | **`HUB` layer** | #366, PR #367 |
| `SHL.HST` (Window Host & Design Tokens, retired) | **`SHL.ENT`** (Vault Entry) | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.CHN` (Zone 1 Channels Rail, retired) | **`SHL.DOK`** (Dock) | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.SPC` (Zone 2 Space Sidebar, retired) | **`SHL.ARL`** (App Rail) | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.TOP` (old title bar meaning) | **`SHL.TTL`** (Title Bar); `SHL.TOP` (Top Bar) is reused for the new top bar | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.CRL` (Zone 5 Right Sidebar, retired) | **`SHL.CRL`** (Context Rail), by way of `SHL.INS` | CNTRL-T-042, #375, 2026-12-13; CNTRL-T-050, 2026-12-25 |
| `SHL.INS` (Inspector, retired) | **`SHL.CRL`** (Context Rail), same CCC.III.PPP | CNTRL-T-050, 2026-12-25 |
| `CVS.CLD` (stub, never adopted) | **`CVS.CAL`** (Calendar View) | CNTRL-T-042, #375, 2026-12-13 |
| `CVS.SHR` (Privacy & Sharing, retired) | **`ENG.PRM`** (Permissions & Sharing Data) + **`SHL.SHR`** (Share) | CNTRL-T-042, #375, 2026-12-13 |
| `CVS.PNL` (Plugin Panels, retired) | **`SHL.PNL`** (Panels) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.XRT` (Wasm/IPC Host, retired) | **`ENG.EXT`** (Extension Host) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.VEC` (Vector Store, retired) | **`AGT.VEC`** (Vector Store) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.OPS` (DevOps & Docs, retired) | **`DEV.OPS`** (DevOps & Docs) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.QAH` (Smoke QA, retired) | **`DEV.TST`** (Smoke Tests) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.CAL` (Finance & Tax Calculators, retired) | **`TOL.CLC`** (Finance & Tax Calculators) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.TIM` (Time-Engine, retired) | **`PLG.TPO`** (Tempo, pre-installed plugin) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.TIM` (candidate, retired) | **`PLG.TPO`** (Tempo); watch and phone are platform suffixes | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.TPO` (Tempo, proposed earlier the same day, withdrawn) | **`PLG.TPO`** (Tempo); `TMP` stays reserved for templates | CNTRL-T-042, #375, 2026-12-13 |
| `APP.WOS`, `APP.PHN` (proposed earlier the same day, withdrawn) | **`PLG.TPO`** with platform suffix `.AND` / `.MOB` | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.AIX` (Central AI Plugin, retired) | **`AGT`** (the optional crate itself); old slots re-mapped later | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.BYK` (Bring-Your-Own Keys, retired) | **`AGT.BYK`** (Bring-Your-Own Keys) | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.VCE` (Voice Providers, retired) | **`AGT.VCE`** (Voice Providers) | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.CTK` (Central Talk, retired) | **`AGT.CTK`** (Central Talk) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.AGT` (Agent CC, deprecated) | **`AGT`** (Agent CC UI is `AGT.CMD`) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.AGT.210.201.DSK` (Agent CC canvas slot, deprecated) | **`AGT.CMD.210.209.DSK`** | CNTRL-T-042, #375, 2026-12-13 |
| `AGT.ARB` (CRDT Conflict Arbiter, retired) | **`SHL.CFL`** (Conflict Card) | CNTRL-T-042, #375, 2026-12-13 |
| `AGT.CTK` (Central Talk, retired) | **`PLG.CHT`** (Chat): agents join the chat plugin as participants; voice slots `650.101` to `650.105` move with it | CNTRL-T-048, 2026-12-14 |
| `SHL.TOP.100.101`, `SHL.TOP.115.101` to `115.103`, `SHL.TOP.410.101`, `SHL.TOP.410.102` (title bar slots) | **`SHL.TTL.*`** (same CCC.III.PPP) | CNTRL-T-048, 2026-12-14 |
| `AGT.DRW` (Co-Pilot Drawer, retired) | **`AGT.CTK`** (voice parts) and **`AGT.CMD`** (drawer chrome, object-context chat) | CNTRL-T-042, #375, 2026-12-13 |
| `AGT.OBJ` (Agent Object View) | **`AGT.PRF`** (Agent Profile); all `AGT.OBJ.*` sub-codes keep CCC.III.PPP | CNTRL-T-042, #375, 2026-12-13 |
| `APP.HST` (Shell App, candidate) | dropped; the shell stays core (`SHL`) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.SRV` (Server App, candidate) | dropped; the server stays core (`ENG.SRV`) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.GIT` (GitHub Kanban App, candidate) | **`PLG.GIT`** (GitHub, full plugin) | CNTRL-T-042, #375, 2026-12-13 |
| `MKT.THB`, `MKT.TPK`, `MKT.TTL`, `MKT.TPL` (the four old tab codes) | `MKT.HUB`, `MKT.PCK`, `MKT.TOL`, `MKT.PLG` (plugins) or `MKT.TMP` (templates) | PR #367, folded into one row 2026-12-13 |
| Company (type, `ENG.VLT.310.206`) | **Organization** (short form Org), same slot | CNTRL-T-042, #375, 2026-12-13 |
| `CVS.SHR.220.201.DSK` (Members list, #137) | **`ENG.MBR.220.201`** (members, data) with a Members page in Space settings (`SHL.SET`) | CNTRL-T-042, #375, 2026-12-13 (needs approval) |
| `SHL.TOP.140.101.DSK` (sync pill, old title bar code) | **`SHL.RAL.140.101.DSK`** (top right of the app rail) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.LDG` (Ledger-Finance, retired) | **`APP.LDG`** (Ledger) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.BIL` (Billbot Invoicing, retired) | **`PLG.INV`** (Invoicing) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.BIL` (proposed earlier the same day, withdrawn) | **`PLG.INV`** (Invoicing) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.VOT` (Community-Engine Voting, retired) | **`TOL.POL`** (Polls) | CNTRL-T-042, #375, 2026-12-13 |

### (proposed) `MKT` module map — extension type → source layer → storefront

**`MKT`** = universal discovery/install; **crate-per-item** §1.9 (Skills: no `MKT` listing — §4 decision). Target **0.3.0** promotion.

| Extension type | Source layer · crate | Adopted `MKT` module | Proposed / deferred / behaviour |
|---|---|---|---|
| **Hub host** | `HUB` · hub crate **(proposed; folder open)** | **`MKT.HUB` (Hubs Tab)** | — |
| **Community template** | `HUB.TMP` (Community Templates) · content CID bundle (no crate) | **`MKT.TMP` (Templates Tab) deferred**; interim docs: hub/pack paths | **`MKT.TMP` (Templates Tab)** when shipped (templates only) |
| **Layout/dashboard product** | `HUB.LYT` (Layouts & Dashboards) **(proposed)** · hub manifest | **`MKT.HUB` (Hubs Tab)**; **`MKT.PCK` (Packs Tab)** when in pack | **`MKT.TMP` (Templates Tab) deferred** |
| **Community types/properties** | `HUB.COM` (Community Types & Properties) **(proposed)** · ingest → `lib:*` | — (library browse **`CVS.SCM` (Schema, Types & Templates) proposed**) | **`MKT.HUB` (Hubs Tab)** publish path *Powerline decision*. Formerly `HUB.CTM`. |
| **Community workspace** | `HUB.SWS` (Shared Workspaces) **(proposed)** | **`MKT.HUB` (Hubs Tab)** | Formerly `HUB.WSP`. |
| **Community pack upload** | `HUB.PCK` (Community Packs) **(proposed)** → install **`PCK`** | **`MKT.HUB` (Hubs Tab)** publish; **`MKT.PCK` (Packs Tab)** install | boundary: **HUB** upload, **PCK** runtime. Formerly `HUB.UPK`. |
| **Pack (installed)** | `PCK` · `packs/pack-<id>/` | **`MKT.PCK` (Packs Tab)** | `MKT.PCK.210.201.DSK`, **`MKT.PCK.210.202.DSK` proposed list** |
| **Plugin** | `PLG` · `plugins/<name>/` | **`MKT.PLG` (Plugins Tab)** | No **`MKT.EXT` (retired)** |
| **Tool** | `TOL` · `tools/<name>/` **(proposed)** | **`MKT.TOL` (Tools Tab)** | `category = tools` registry rows |
| **Plugin (connector subtype)** | `PLG` · `plugins/*` | **`MKT.PLG` (Plugins Tab)** | Not a separate type. The AI (`PLG.AIX`) and `PLG.CHT` are no longer plugins: they are the `AGT` crate. |
| **Agent module (Central Talk)** | **`PLG.CHT` (proposed)** · inside the optional `AGT` crate | ships with `AGT` (no separate Marketplace type) | **Binary distribution** — Joshua 2026-12-12; moved under `AGT` 2026-12-13 |
| **Community tool upload** | `HUB.TOL` (Community Tools) **(proposed)** → install **`TOL`** | Publish **`MKT.HUB` (Hubs Tab)** *(scope TBD)*; install **`MKT.TOL` (Tools Tab)** | Formerly `HUB.UTL`. |
| **App** | `APP` · `apps/<name>/` | — | **`MKT.APP` (Apps Tab)** tab **(proposed)** (Apps only) |
| **Skill** | **`AGT.SKL` (Skills)** · `agt/skills/` **(proposed)** | **(not in `MKT`)** | **Agent CC** / **`AGT.*`** — Joshua 2026-12-12 |
| **Extension** (catch-all) | **OPEN** · folder `extensions/` retired (proposed) | — | Local tier / pack dep. until a **`MKT.*`** listing exists |

### (proposed) Marketplace category → layer → crate → `MKT` tab

Mirrors `extension-types.md` §1.9 and §8.1.

| Marketplace category | Layer code | Crate convention | `MKT` tab |
|---|---|---|---|
| Community hub host | **`HUB.CUS` (Custom User-Hosted Hub)** **(proposed)** | hub crate (folder open) | **`MKT.HUB` (Hubs Tab)** (hubs only — publish paths TBD) |
| Community template | **`HUB.TMP` (proposed)** | CID bundle | **`MKT.TMP` (Templates Tab) deferred** |
| Pack (installed) | **`PCK`** | `packs/pack-<id>/` | **`MKT.PCK` (Packs Tab)** |
| Plugin | **`PLG`** | `plugins/<name>/` | **`MKT.PLG` (Plugins Tab)** |
| Tool | **`TOL`** | `tools/<name>/` **(proposed)** | **`MKT.TOL` (Tools Tab)** |
| Plugin (connector subtype) | **`PLG`** | `plugins/*` | **`MKT.PLG` (Plugins Tab)** |
| Central Talk (agent module) | **`PLG.CHT` (proposed)** | inside the `agt/` crate **(proposed)** | ships with `AGT` |
| Skill | **`AGT.SKL` (Skills) proposed** | `agt/skills/` **(proposed)** | **(not in `MKT`)** — **`AGT` (Agent CC)** / Agent CC |
| App | **`APP` proposed** (#370) | `apps/<name>/` | **`MKT.APP` (Apps Tab) proposed** |
| Extension (catch-all) | **OPEN (Powerline decision)** | folder retired; `hw-*` moves to `plugins/` (proposed) | Local / **`MKT.*`** when listed |

---

## Proposed: core vs extensions scaffold

**Status: (proposed)** — CNTRL-T-042 / issue [#375](https://github.com/PoweredUpLabs/Central/issues/375). Docs only: `dewey.md`, the YAML registries and all code are untouched, and nothing here is adopted until **Powerline** approves it. Stub codes below are **(proposed)** and unbuilt unless a "today" column says otherwise.

### The rule

> **If Central runs without it, it is an extension.** Everything else is core.

### Core (the Central app)

Core is what the Central app needs to start, open a vault and show objects. It ships with the app, not through the Marketplace.

| Part | Layer / module | Today | Notes |
|---|---|---|---|
| Shell (dock, app rail, title bar, top bar, context rail, vault entry, settings, Bentos, start menu, tutorial, panels, share button) | `SHL.*` | Adopted, with the module changes in **SHL module decisions** below | `apps/central-shell`. |
| Canvas (blocks, dashboards, query views, schema, views) | `CVS.*` | Adopted | `CVS.BLK` (Block Editor), `CVS.DSH` (Dashboard Canvas), `CVS.QRY` (Query Views Engine), `CVS.SCM` (Schema, Types & Templates), plus the views below. Panels moved to `SHL.PNL` (Panels) and sharing split into `ENG.PRM` (Permissions & Sharing Data) and `SHL.SHR` (Share); see **CVS module decisions**. |
| **Views**: table, Kanban, calendar, grid, graph | `CVS.TBL` (Table View), `CVS.KAN` (Kanban View), `CVS.CAL` (Calendar View), `CVS.GRD` (Grid View), `CVS.GPH` (Graph View) **(proposed)** | Not built as modules | See the view stubs below. |
| Engines: vault, objects, types, properties | `ENG.VLT` (Vault Core) | Adopted | Objects, types and properties are already `ENG.VLT.3xx` codes (`crates/db-core`). No new module proposed. |
| Engines: sync | `ENG.SYN` (P2P Sync & UCAN) | Adopted | `crates/db-sync`. |
| Engines: sharing and permissions data | `ENG.PRM` (Permissions & Sharing Data) **(proposed)** | Not built as a module | Data half of the retired `CVS.SHR` (Privacy & Sharing, retired); works headless. See **CVS module decisions**. |
| Engines: media and file storage, extension host, local search | `ENG.CAS` (CAS Media), `ENG.EXT` (Extension Host), `ENG.SRH` (Vault Search) **(proposed)** | `CAS` adopted; `EXT` renamed from `ENG.XRT`; `SRH` not built | Supporting engines, stay core. The vector store moved out to `AGT.VEC` (AI memory). |
| Shell binary | `apps/central-shell` hosts every `SHL.*` module | Adopted | Its old window-host code `SHL.HST` (Window Host & Design Tokens, retired) is now `SHL.ENT` (vault entry); the binary itself has no module code in this proposal. |
| Server | `ENG.SRV` (Headless Server Node) | Adopted | `apps/server-node`. |

**Resolved 2026-12-13:** `APP.HST` and `APP.SRV` are dropped; the shell and the server stay core. `APP.GIT` moves to the plugin `PLG.GIT`.

### SHL module decisions (2026-12-13)

**(proposed)** Breaking renames are accepted for this batch. The CCC and III codes under each module are assigned later; existing numbers carry over unchanged (for example `SHL.HST.040.201` becomes `SHL.ENT.040.201`). Every existing reference in this file was updated to the new module.

| Decision | Old | New | Meaning |
|---|---|---|---|
| Rename | `SHL.HST` (Window Host & Design Tokens, retired) | `SHL.ENT` (Vault Entry) | Vault entry |
| New (stub) | — | `SHL.TUT` (Tutorial) **(proposed)** | Tutorial / getting started |
| Rename | `SHL.CHN` (Zone 1 Channels Rail, retired) | `SHL.DOK` (Dock) | Dock |
| Rename | `SHL.SPC` (Zone 2 Space Sidebar, retired) | `SHL.ARL` (App Rail) | App rail |
| Rename | old `SHL.TOP` (Title Bar, old meaning) | `SHL.TTL` (Title Bar) | Title bar: the Central menu and the tab bar |
| New, reuses a retired code | — | `SHL.TOP` (Top Bar) **(proposed)** | The new top bar (the shell now has two bars: title bar `SHL.TTL`, top bar `SHL.TOP`) |
| Rename | `SHL.CRL` (Zone 5 Right Sidebar, retired) | `SHL.INS` (Inspector) | Inspector: the right sidebar and anything that pops out of it |
| New (stub) | — | `SHL.BNT` (Bento) **(proposed)** | Bentos defined once and reused by the app rail, context rail, dashboards and other layouts; replaces retired `SHL.WGT` |
| Unchanged | `SHL.SET` (Settings & Vault Admin) | `SHL.SET` (Settings & Vault Admin) | Settings |
| New (stub) | — | `SHL.STM` (Start Menu) **(proposed)** | Start menu |
| Unchanged | `MKT.STR` (Storefront Frame & Search) | `MKT.STR` (Storefront Frame & Search) | Store (storefront frame and search) |
| Canvas | `CVS.DSH` (Dashboard Canvas), `CVS.QRY` (Query Views Engine) | `CVS.DSH` (Dashboard Canvas), `CVS.QRY` (Query Views Engine) | Dashboards and query views live in Canvas. Both are already `CVS` in this file and the registry, so no code changes. |
| Move | `SHL.PNL` (Panels) | `SHL.PNL` (Panels) | Layout panels and slots (see **CVS module decisions**) |
| Split | `CVS.SHR` (Privacy & Sharing, retired) | `ENG.PRM` (Permissions & Sharing Data) + `SHL.SHR` (Share) | Sharing data (engine) and the share button (shell); see **CVS module decisions** |

**Reuse hazard:** `SHL.TOP` now means a different thing. Until the old references are migrated, every `SHL.TOP.*` code in `dewey.md`, the YAML registries, tests and Slint accessible labels still means the **title bar**. The migration should rename those to `SHL.TTL.*` first, then assign the new `SHL.TOP.*` codes.

### CVS module decisions (2026-12-13)

**(proposed)** Breaking changes are accepted for this batch. CCC and III codes are assigned later; existing numbers carry over (for example `CVS.PNL.010.001` becomes `SHL.BNT.050.001`). Every existing reference in this file was updated.

| Decision | Old | New | Meaning |
|---|---|---|---|
| Stays | `CVS.BLK` (Block Editor) | `CVS.BLK` (Block Editor) | Block editor |
| Rename (stub) | `CVS.CLD` (stub, never adopted) **(proposed)** | `CVS.CAL` (Calendar View) **(proposed)** | Calendar view |
| Retired, split | `CVS.SHR` (Privacy & Sharing, retired) | `ENG.PRM` (Permissions & Sharing Data) **(proposed)** | Sharing and permissions **data**: a "where it's shared" property on every object, plus a permissions table. Works headless (no UI). |
| | | `SHL.SHR` (Share) **(proposed)** | The share **button**, with two functions: share out, and view/edit permissions. |
| Move | `CVS.PNL` (Plugin Panels, retired) | `SHL.PNL` (Panels) | Layout panels and slots that things are pinned to: context rail side, bottom row, dashboard areas. Bentos (`SHL.BNT` **(proposed)**) and plugin views draw inside them. |
| Stay | `CVS.SCM` (Schema, Types & Templates), `CVS.TBL` (Table View), `CVS.KAN` (Kanban View), `CVS.GRD` (Grid View), `CVS.GPH` (Graph View), `CVS.DSH` (Dashboard Canvas), `CVS.QRY` (Query Views Engine) | unchanged | Schema, table, Kanban, grid, graph, dashboards, query views |

**Adopted codes affected:** `CVS.SHR` and `CVS.PNL` are adopted modules (`v4-modules.yaml`, `dewey.md`); `CVS.CLD` was only a stub in this file. The `CVS.PNL.*` plugin panel and setup modal rows in this file are now `SHL.PNL.*`; the old `CVS.SHR.*` Shared Data row now points at `ENG.PRM`.

**Migration hazard:** until `dewey.md`, `v4-modules.yaml`, the other YAML registries, tests and Slint accessible labels are migrated, every `CVS.PNL.*` and `CVS.SHR.*` code there still means the **old** module. `CVS.SHR.*` has no one-to-one target: each existing code must be sorted into `ENG.PRM` (data) or `SHL.SHR` (button and permissions UI). `CVS.CLD` was never adopted, so nothing outside this file uses it. Migrate before assigning new numbers under `SHL.PNL`, `SHL.SHR` or `ENG.PRM`.

**Mnemonic note (resolved in the ENG batch):** `CVS.CAL` no longer shares `CAL` with another module; calculators moved to `TOL.CLC`.

### ENG module decisions (2026-12-13)

**(proposed)** Breaking changes are accepted for this batch. The `ENG` layer name is kept. CCC and III codes are assigned later; existing numbers carry over (for example `ENG.XRT.010.101` becomes `ENG.EXT.010.101`). Every existing reference in this file was updated.

| Decision | Old | New | Meaning |
|---|---|---|---|
| Kept | `ENG.VLT`, `ENG.SYN`, `ENG.CAS`, `ENG.SRV` | unchanged | Vault Core, P2P Sync & UCAN, CAS Media (content-addressed media and file storage), Headless Server Node |
| Kept (proposed) | `ENG.PRM` | unchanged | Permissions & Sharing Data |
| Rename | `ENG.XRT` (Wasm/IPC Host, retired) | `ENG.EXT` (Extension Host) | Extension host: Wasm/IPC plugin runtime plus the plugin SDK |
| New | — | `ENG.SRH` (Vault Search) **(proposed)** | Local full-text search of the vault database, in-binary (Tantivy, not Elasticsearch) |
| Move | `ENG.VEC` (Vector Store, retired) | `AGT.VEC` (Vector Store) | Vector and semantic search for AI memory; lives with the AI. `AGT` is its own top-level layer |
| New layer | — | `DEV` (Dev Tooling) **(proposed)** | Dev tooling, split out of `ENG`; never shipped in the app |
| Move | `ENG.OPS` (DevOps & Docs, retired) | `DEV.OPS` (DevOps & Docs) | Builds, releases, docs gates, Windows installer |
| Move | `ENG.QAH` (Smoke QA, retired) | `DEV.TST` (Smoke Tests) | Smoke tests |
| Rename (Tools batch item, done here) | `TOL.CAL` (Finance & Tax Calculators, retired) | `TOL.CLC` (Finance & Tax Calculators) | Frees `CAL` for `CVS.CAL` (calendar view) |

**Adopted codes affected:** `ENG.XRT`, `ENG.VEC`, `ENG.OPS`, `ENG.QAH` and `TOL.CAL` are adopted modules in `v4-modules.yaml` and `dewey.md`. `ENG.SRH` and the `DEV` layer are new.

**Migration hazard:** until `dewey.md`, `v4-modules.yaml`, `v4-layers.yaml`, the remap file, tests and Slint accessible labels are migrated, `ENG.XRT.*`, `ENG.VEC.*`, `ENG.OPS.*`, `ENG.QAH.*` and `TOL.CAL.*` there still mean the **old** modules. Test names embed the Dewey id (for example `eng_xrt_010_101_*`), so the tests must be renamed together with the codes. `DEV` also needs a row in `v4-layers.yaml` and the `dewey.md` layer list before any `DEV.*` address is used. The Dewey validator (`DEV.OPS.010.101`) and the undocumented-allowlist (`docs/testing/dewey-undocumented-allowlist.txt`) will flag the old and new codes until both sides move.

### TOL module decisions (2026-12-13)

**(proposed)** Breaking changes are accepted for this batch. CCC and III codes are assigned later; existing numbers carry over (for example `TOL.LDG.510.501` becomes `APP.LDG.510.501`). Every existing reference in this file was updated.

**Definitions** (also in the Legend):

- **Bento**: a view that only shows something (clock face, unpaid-invoices list, dashboard tile). Lives in the shell (`SHL.BNT` **(proposed)**; retired module `SHL.WGT`).
- **Tool**: interactive; takes input or changes data (timer, add entry, poll). Built on one shared tool crate, supplied by apps, plugins, connectors or hubs; each tool records what provides it. The shell shows tools inside Bentos.
- **`TOL`**: small tools that plug straight into the shell.

| Decision | Old | New | Meaning |
|---|---|---|---|
| Retired | `TOL.TIM` (Time-Engine, retired) | `PLG.TPO` (Tempo) | Tempo becomes a pre-installed plugin (`plugins/tempo`, #317 / #319) |
| Folded in | candidate `APP.TIM` (Tempo App) and `TOL.TIM.410.101.AND`, `TOL.TIM.210.201.MOB` | `PLG.TPO.410.101.AND`, `PLG.TPO.210.201.MOB` | Watch and phone builds are `PLG.TPO` plus a platform suffix; no `APP` module. Platform lives only in the PPP tail. |
| New | — | `TOL.CLK` (Clock) **(proposed)** | Basic clock tool |
| New | — | `TOL.TMR` (Timer) **(proposed)** | Basic timer tool |
| Stays | `TOL.CLC` (Finance & Tax Calculators) | unchanged | Built in the shell today; the code rename from `tol_cal` is a follow-up |
| Move | `TOL.LDG` (Ledger-Finance, retired) | `APP.LDG` (Ledger) | Ledger / finance app; can supply its own tools |
| Move, then replaced | `TOL.BIL` (Billbot Invoicing, retired) | `APP.BIL` (withdrawn the same day) → `PLG.INV` (Invoicing) | See **Packs and ledger decisions** |
| Retired, merged | `TOL.VOT` (Community-Engine Voting, retired) | `TOL.POL` (Polls) **(proposed)** | Polls with voting folded in; for community hubs, supplied by the hub. May be split back out later. Clears the naming clash with `HUB.COM`. |
| Note | — | third-party tools | Registered under `TOL` when published; none pre-seeded |

**Mnemonic (resolved 2026-12-13):** Tempo is `PLG.TPO`; `TMP` stays reserved for templates (`MKT.TMP`, `HUB.TMP`). **Platform rule:** platform lives only in the PPP tail suffix, so Tempo's watch and phone builds are `PLG.TPO` plus `.AND` / `.MOB`, never separate modules.

**Adopted codes affected:** `TOL.LDG`, `TOL.BIL`, `TOL.TIM` and `TOL.VOT` are adopted in `v4-modules.yaml` and `dewey.md` (with 📋 status); `TOL.CAL`/`TOL.CLC` was handled in the ENG batch. `APP.TIM` was only a candidate.

**Migration hazards (old refs and built folders):**

- **Codes:** until `dewey.md`, `v4-modules.yaml`, the remap file and the Slint labels move, `TOL.LDG.*`, `TOL.BIL.*`, `TOL.TIM.*` and `TOL.VOT.*` still mean the **old** modules.
- **Test names embed the Dewey id and must be renamed with the codes:** `tol_ldg.rs` and `tol_bil.rs` (own crates), and in `apps/central-shell/tests`: `tol_ldg_510_501`, `tol_tim_110_201`, `tol_tim_210_201`, `tol_tim_310_101`, `tol_tim_350_201`, `tol_cal_310_201`, plus the `agt_mkt_tol` target.
- **Built folders and shell files:** `extensions/tool-ledger-finance` becomes the app `APP.LDG` and `extensions/tool-billbot` becomes the plugin `PLG.INV`; `extensions/tool-time-engine` (a stub) is replaced by `plugins/tempo`; `extensions/tool-community-engine` (a stub) backs `TOL.POL`; the shell holds `ui/tol-tim.slint`, `ui/tol-cal.slint`, `src/tol_cal.rs` and `src/tol_tools.rs`. None of these moves is part of this PR.
- **Shared tool crate:** the one crate tools are built on does not exist yet and has no name; the "provider" record per tool is a manifest change that needs its own proposal.
- **Voting overlap (resolved in the Packs batch):** `packs/pack-discourse-voting` is folded into `TOL.POL`.

### Packs and ledger decisions (2026-12-13)

**(proposed)** Breaking changes are accepted. Packs stay small for now: mostly community packs. CCC and III codes are assigned later.

| # | Decision | Detail |
|---|---|---|
| 1 | Fold `packs/pack-discourse-voting` into `TOL.POL` | Polls and voting are one tool, supplied by the hub. |
| 2 | Fold `packs/pack-freelance-ops` into `APP.LDG` | Freelance operations belong to the finance core. |
| 3 | Fold `packs/pack-community-events` into `HUB.PCK` | A community pack, published through the hub. |
| 4 | On hold: `packs/pack-media-library` and `PLG.MED` | Origins below. `ENG.CAS` stays the built-in base for the media library. |
| 5 | `APP.LDG` is the finance core | Accounts, transactions, budgets, reports. Ledger extensions are plugins: `PLG.INV` invoicing (replaces `APP.BIL`), `PLG.BNK` bank connect, `PLG.PAY` payroll, `PLG.TAX` tax. There is **no `PLG.REM`**. A future email plugin gets a small connector into the ledger (not a module yet). |
| 6 | Keep `PCK.CRM` and `PCK.JRN` as **planned** packs | No pack folder exists for either. |
| 7 | Rule: community packs published through `HUB.PCK` get a code from the hub when published | The hub assigns the code; none are pre-seeded. |
| 8 | Every code needs a status in one tracker | A project board for codes, so broken parts are easy to find, test and fix. Proposed; the tracker is not built. |

**Origins of the on-hold items (from git history):**

- `packs/pack-media-library`: added 2026-12-11 by Claude in `c25ea3a`, CNTRL-F-012 "Quick-add type packs from the Marketplace" (`MKT.TPK.210.202`, issue #138). It is a type pack (books and movies, with author, genre and a favorite mark), not media tooling.
- `PLG.MED` / `extensions/hw-media-automation`: created 2026-10-22 by Cursor Agent in `461a398` "Implement Phases 1-7 headless Rust backend workspace"; only a stub `src/lib.rs`; last touched 2026-12-11 in the CNTRL-F-043 WIP commit `8918bca`. It is DaVinci / OBS IPC (`PLG.MED.610.201`), so it does **not** overlap with the media library pack, which I wrongly suggested earlier.

**Superseded:** `APP.BIL` (proposed in the TOL batch, withdrawn) is replaced by `PLG.INV`.

**Migration hazards:** the registry service and hub-ID assignment are not designed here; `SHL.HST` leftovers in code and tests are tracked in #425.

### Plugins batch decisions (2026-12-13)

**(proposed)** Breaking changes are accepted. CCC and III codes are assigned later.

**1. AGT is an optional root crate.** `AGT` is optional to install. `PLG.AIX` (the Central AI plugin, `plugins/ai`) becomes the `AGT` crate itself and is retired as a plugin code; its `PLG.AIX.*` slots (and `plg_aix_*` tests) are re-mapped into the `AGT` modules in a follow-up (MAJOR). The voice slots already listed as candidates go to `AGT.CTK`. The three companions move in:

| Old | New | Meaning |
|---|---|---|
| `PLG.AIX` (Central AI Plugin, retired) | `AGT` (the crate itself) | The agent, optional to install |
| `PLG.BYK` (Bring-Your-Own Keys, retired) | `AGT.BYK` (Bring-Your-Own Keys) | Bring-your-own AI provider keys |
| `PLG.VCE` (Voice Providers, retired) | `AGT.VCE` (Voice Providers) | STT and TTS providers |
| `PLG.CTK` (Central Talk, retired) | `AGT.CTK` (Central Talk) | Voice and talk companion with its own GUI and backend binaries |

`AGT` is deprecated by the AGT batch (below); the Agent CC UI is `AGT.CMD`.

**2. Folder plan (proposed; no folder moves in this PR).** Merge `plugins/` and `extensions/` into one `plugins/` folder; tool crates go to a new `tools/` folder; every optional crate lives in a folder named for its layer (`plugins/`, `tools/`, `packs/`, `apps/`); retire `extensions/`.

| Today | Proposed home | Layer / code |
|---|---|---|
| `plugins/ai` | `agt/` at the repo root (the `AGT` crate) | `AGT` |
| `plugins/finance` | stays `plugins/finance` | `PLG.BNK` |
| `plugins/hello` | `testing/` (see item 3) | `DEV.TST` |
| `extensions/conn-anytype-mcp` | `plugins/conn-anytype-mcp` | `PLG.ATP` |
| `extensions/conn-github-projects` | `plugins/conn-github-projects` | `PLG.GIT` |
| `extensions/hw-solana-nfc` | `plugins/hw-solana-nfc` | `PLG.NFC` |
| `extensions/hw-media-automation` | `plugins/hw-media-automation` (on hold) | `PLG.MED` |
| `extensions/tool-billbot` | a plugin under `plugins/` | `PLG.INV` |
| `extensions/tool-time-engine` (stub) | `plugins/tempo` | `PLG.TPO` |
| `extensions/tool-ledger-finance` | `apps/` (crate name later) | `APP.LDG` |
| `extensions/tool-community-engine` (stub) | `tools/` | `TOL.POL` |
| new clock, timer, calculators | `tools/` | `TOL.CLK`, `TOL.TMR`, `TOL.CLC` |
| `packs/pack-*` | stays `packs/` | `PCK` |
| `apps/central-shell`, `apps/server-node` | stay `apps/` (core binaries share the folder with optional apps) | `SHL`, `ENG.SRV` |

Open: the folder for hub crates (`HUB` is not in the four layer folders). Decided in the AGT batch: `AGT` lives in `agt/` at the repo root, skills in `agt/skills/`.

**3. `plugins/hello` (checked).** A test does use it, so it is moved under `DEV.TST` rather than deleted. Uses found on this branch: shell tests `mkt_plg_210_101`, `mkt_plg_310_101`, `mkt_plg_910_101`, `mkt_tol_210_101` and `tests/common/plugins.rs`; the shell's own `plugins.rs` tests; `crates/plugin-sdk/tests/eng_xrt_010.rs`, `eng_xrt_510.rs` and `fixtures/hello.toml`; the `plugin-hello` shell feature; and docs (`AGENTS.md`, `extension-types.md`). Plan: move the crate to `testing/` (a root `testing/` folder already holds `fixtures/`) and keep its plugin id `central-plugin-hello`, so manifests and test assertions do not change; only the Cargo path does.

**Migration hazards:** `Cargo.toml` workspace members and `[workspace.dependencies]` paths, `Cargo.lock`, `packaging/`, `scripts/`, CI workflows, the plugin layout gate (`DEV.OPS.080.101`, today it checks `plugins/*` only and must cover `tools/`, `packs/`, `apps/`), `AGENTS.md` crate table, `extension-types.md` §1.9 and §8, and the `MKT` registry paths all name `extensions/` or `plugins/ai` today. Old `PLG.AIX.*`, `PLG.BYK.*`, `PLG.VCE.*`, `PLG.CTK.*` codes in `dewey.md` and the YAML still mean the old modules until migrated; test names embed them (`plg_aix_*`).

### AGT batch decisions (2026-12-13)

**(proposed)** Breaking changes are accepted. CCC and III numbers carry over unless noted.

**What the repo shows (checked before changing anything)**

- **`AGT.DRW` (Co-Pilot Drawer)** is the collapsible right-hand drawer of the Central Talk UI: component `AgtCentralTalkDrawer` in `plugins/ai/ui/agt/drw.slint` (its label still carries the old agent name). Collapsed it is 56px; open it takes the inspector drawer width. Its 5 sub-codes: `AGT.DRW.010.001.DSK` drawer chrome (📋), `AGT.DRW.210.501.DSK` context-aware chat grounded on the open object (📋), `AGT.DRW.110.101.DSK` focused-conversation audio badge (🧪), `AGT.DRW.150.301.DSK` voice control bar: mute, stop, interrupt, push-to-talk Alt+V (🧪), `AGT.DRW.210.502.DSK` voice turn loop UI (🧪). Tests are `plugins/ai/tests/suite/agt_drw_*`.
  - **Flag:** three of the five (110.101, 150.301, 210.502) are voice and sit next to `PLG.CHT`.
  - **Flag:** the drawer occupies the right-hand inspector area, which overlaps `SHL.INS` (inspector) and the `SHL.PNL` slots.
- **`AGT.ARB` (CRDT Conflict Arbiter)** is one UI card, `AgtConflictCard` in `plugins/ai/ui/agt/arb.slint`, and a single code `AGT.ARB.410.501.DSK` (📋): pick a winner for a `MultiValueConflict`. The test `agt_arb_410_501_conflict_pick_winner_card` builds two replicas with `db_core::ManagedDoc`, merges, and checks the card.
  - **Overlap flag:** the conflict engine is core, not AGT: `crates/db-core/src/crdt.rs` holds `merge_remote` (returns the conflicts) and `resolve_conflict`, and `dewey.md` has `ENG.VLT.390.205` for "a clash shows as a multi-value conflict". `AGT.ARB` does not replace sync arbitration; it is only a UI for it, with no AI in it. The shell also shows conflict state in `topbar/sync-pill.slint` and `status-bar.slint`. With `AGT` optional, a conflict-resolution UI should not live in an optional crate; it likely belongs to `SHL` / `CVS`. **Flagged, not changed.**

> Both flags above were resolved in the **AGT follow-up batch** below: `AGT.ARB` retired to `SHL.CFL`, `AGT.DRW` retired.

**Decisions**

| # | Decision | Detail |
|---|---|---|
| 1 | Deprecate `APP.AGT` | Everything in it moves into `AGT`. The Agent CC UI is `AGT.CMD`; the canvas slot `APP.AGT.210.201.DSK` becomes `AGT.CMD.210.209.DSK` (`AGT.CMD.210.201` to `210.208` are taken (`210.206` is background memory, `210.207` hides AI surfaces until AI is on)). |
| 2 | AGT crate folder | `agt/` at the repo root. |
| 3 | `AGT.RTR` | Lives only in the `agt` crate; nothing in core may depend on it. `dewey.md` still lists `AGT.RTR` with the core engines (§3 `COR` row and the platform-overrides row); correct on promotion. |
| 4 | `AGT.SKL` | Skills live in `agt/skills/`, inside the agt crate. |
| 5 | Re-map the old `PLG.AIX.*` slots | Table below. One new module, `AGT.RUN` (proposed). |

**`PLG.AIX.*` re-map** (`PLG.AIX` is retired; numbers carry over):

| Old slot | New slot | What it is |
|---|---|---|
| `PLG.AIX.010.101.COR` | `AGT.RUN.010.101.COR` | Manifest and registration (`plugin.toml`) |
| `PLG.AIX.510.401.COR` | `AGT.RUN.510.401.COR` | Agent policy gate: effect classes, grants, Space scope, Undo, approvals, Stop all |
| `PLG.AIX.510.501.COR` | `AGT.RUN.510.501.COR` | Rules added to every agent session |
| `PLG.AIX.510.502.COR` | `AGT.RUN.510.502.COR` | `delegate` tool and task dispatcher |
| `PLG.AIX.660.201.COR` | `AGT.RUN.660.201.COR` | Child-process supervisor (used by the ACP adapter and one-shot CLI in `AGT.RTR.210.50x`) |
| `PLG.AIX.610.103.COR` | `AGT.VCE.610.103.COR` | Remote speech-to-text |
| `PLG.AIX.630.104.COR` | `AGT.VCE.630.104.COR` | Remote text-to-speech |
| `PLG.AIX.650.101.COR` | `PLG.CHT.650.101.COR` | Voice turn loop |
| `PLG.AIX.650.102.COR` | `PLG.CHT.650.102.COR` | Barge-in |
| `PLG.AIX.650.103.COR` | `PLG.CHT.650.103.COR` | Voice grantees |
| `PLG.AIX.650.104.COR` | `PLG.CHT.650.104.COR` | Live voice turn loop |
| `PLG.AIX.650.105.COR` | `PLG.CHT.650.105.COR` | Live turn blocked when grantee disabled |

Change from the earlier candidate list: the two remote speech slots (610.103, 630.104) go to `AGT.VCE` (the providers) instead of `PLG.CHT`. `AGT.RUN` is my proposed home for the five non-voice slots; no existing AGT module fits them.

**Migration hazards:** `PLG.AIX.*` codes and the `plg_aix_*` tests, plus the `plugins/ai` folder, still carry the old names until a code PR moves them to `agt/` and renames them. The `COR` platform row in `dewey.md` also lists the retired `ENG.VEC` and `ENG.XRT`. Nothing in core may import `central-plugin-ai` today; confirm that before the move (the shell has a `plugin-ai` feature). If `AGT.ARB` later moves out of AGT, its test (`agt_arb_410_501_*`) and `arb.slint` move with it.

### AGT follow-up batch decisions (2026-12-13)

**(proposed)** Breaking changes are accepted. CCC and III numbers carry over unless noted.

1. **`AGT.ARB` retired.** The conflict card (`AgtConflictCard`) moves to the shell as the new module `SHL.CFL` (Conflict Card), at the top right of the app rail beside the sync pill. It shows only when sync cannot settle a clash itself. Sync arbitration stays in core (`crates/db-core/src/crdt.rs`, `ENG.VLT` / `ENG.SYN`). `AGT` calls the shell card when needed.
2. **The old agent name is dropped everywhere in this file.** The agent command center is **Agent CC**, `AGT.CMD`. (The old name still appears in code, UI strings and file names outside this doc; those are not changed here.)
3. **`AGT.DRW` retired.** Its voice parts move into `AGT.CTK`; the drawer chrome and the object-context chat fold into Agent CC (`AGT.CMD`).
4. **Inspector layout.** The inspector sidebar (`SHL.INS`) stays on top. The Agent CC chat docks as a panel in an `SHL.PNL` slot: by default the lower section of the inspector sidebar (slot "inspector lower"), or across the bottom row (slot "bottom row") when needed, which costs a little inspector height. This replaces the old right-hand drawer (56px collapsed, inspector drawer width open). Slot codes are assigned later.

| Old slot | New slot | What it is |
|---|---|---|
| `AGT.ARB.410.501.DSK` | `SHL.CFL.410.501.DSK` | Conflict card: pick a winner for a multi-value conflict |
| `AGT.DRW.110.101.DSK` | `AGT.CTK.110.101.DSK` | Focused-conversation audio badge |
| `AGT.DRW.150.301.DSK` | `AGT.CTK.150.301.DSK` | Voice control bar (mute, stop, interrupt, push-to-talk) |
| `AGT.DRW.210.502.DSK` | `AGT.CTK.210.502.DSK` | Voice turn loop UI |
| `AGT.DRW.010.001.DSK` | `AGT.CMD.010.001.DSK` | Agent CC chat panel chrome; its position comes from the `SHL.PNL` slot |
| `AGT.DRW.210.501.DSK` | `AGT.CMD.210.501.DSK` | Context-aware chat on the open object |

Both overlap flags from the previous batch are resolved: the drawer no longer competes with `SHL.INS`, and the conflict UI no longer sits in an optional crate.

**Migration hazards:** the tests `agt_arb_410_501_*` and `agt_drw_010_001`, `110_101`, `150_301`, `210_501`, `210_502` (`plugins/ai/tests/suite/`, listed in `plugins/ai/tests/agt.rs` and `apps/central-shell/tests/agt_mkt_tol.rs`) embed the old codes; `arb.slint` and `drw.slint` in `plugins/ai/ui/agt/` move or are reworked. The conflict card reads through `AgtBridge` today; in the shell it needs a core-side data source, and "AGT calls the shell card" needs a host call that does not exist yet (a design item, not in this PR).

### Sync pill and conflict card placement (2026-12-13)

**(proposed)** The sync pill sits at the **top right of the app rail** (`SHL.ARL`) and its conflict card (`SHL.CFL`) takes the rail's **top slot**, in flow. Neither is in the title bar (`SHL.TTL`) or the canvas top bar (`SHL.TOP`). They fold away and hide whenever the app rail hides.

| Old | New | What it is |
|---|---|---|
| `SHL.TOP.140.101.DSK` (old title bar code; `SHL.TTL.140.101.DSK` after the SHL batch) | `SHL.RAL.140.101.DSK` | Iroh P2P sync status pill |
| `SHL.CFL.410.501.DSK` | unchanged | Conflict card, top slot of the app rail, in flow |

**Check:** `SHL.RAL.140.101` is free (the old `SHL.SPC` has no `140` codes in `dewey.md`). The share trigger (`140.401`, now `SHL.SHR`) and the vault-privacy status bar item (`140.402`) are not moved by this note.

**Ambiguity to confirm:** the instruction named "the app rail (dock)". This doc uses `SHL.ARL` (App Rail, the rail for the open app) and not `SHL.DOK` (Dock, the leftmost rail of apps and channels).

**Migration hazards:** `dewey.md` and the shell tests still carry `SHL.TOP.140.101` (`shl_top_140_101.rs`, and `shl_top_140_301.rs` for the same pill); `ui/topbar/sync-pill.slint` and `set_topbar_sync_status` live in the top bar today and move with the pill. The rail needs a top-right slot that hides with the rail.

### AGT.PRF applied everywhere, and the db-core hook (2026-12-13)

**(proposed, and applied in this PR's files)** `AGT.PRF` (Agent Profile) is the base name in code, tests, UI, docs and the code tables. Sub-code numbers are unchanged: `110.401` system prompt editor, `110.402` temperature and routing, `110.403` Space memory lock, `110.404` tool grants, `210.501` persistent conversation thread, `210.502` agent-to-agent query hooks, `310.201` approval card, `110.405` credentials stay on the host, `210.503` create and bulk edit in invited Spaces. The module code in `dewey.md` and `v4-modules.yaml` is `PRF`.

**What was renamed:** `plugins/ai/ui/agt/prf.slint` (component `AgtProfileView`, labels), `workspace.slint`, `safety.slint`, comments in `policy.rs` and `assistant.rs`, the plugin tests `agt_prf_*.rs` and `plugins/ai/tests/agt.rs`, the shell tests (`agt_mkt_tol.rs`, `plugin_ai.rs`, `suite/agt_prf_210_503.rs`, `s59_roadmap_name_stubs.rs`), `dewey.md`, `v4-modules.yaml`, the `new:` side of `v4-remap-from-v2.yaml`, `roadmap.md`, `sprint-plan.md`, `extension-types.md`, `CHANGELOG.md`, `screen-inventory.md` and the kanban json files.

**Kept on purpose:** the six `old:` keys in `v4-remap-from-v2.yaml` (`DSK.AGT.OBJ.*`) are the historical v2 ids the table maps from; changing them would break the mapping. Flagged for a decision.

**db-core no longer checks any AGT code by name.** `crates/db-core/src/sprint25/mod.rs` matched `AGT.CMD.*` and `AGT.PRF.110.405` in core. It now exposes a generic hook, `Sprint25Session::register_control(SessionControl)`, and looks up registered ids after its own. The AI plugin registers its six controls through it (`plugins/ai/src/sprint25_controls.rs`, `register_agent_controls`). Core works without the plugin: an unregistered id returns the "unknown sprint 25 id" error. The agent fixture methods in core stay (they are plain session helpers with no AGT ids) and are now `pub` so the plugin can call them. The agent type itself (`system/agent`, layout `profile`) was already registered by the plugin through `TypeRegistration`, so core needed no new type hook.

**Not done:** nothing calls `register_agent_controls` yet (nothing outside `db-core` uses `Sprint25Session` today); nothing was compiled or tested; `dewey.md` and the yaml versions are not bumped (the rename is a MAJOR change under the semver rules, to be set at promotion, with Powerline's approval).

### Post-MVP marks (2026-12-13)

**(proposed)** `AGT.PRF` (Agent Profile, all sub-codes) and `AGT.VEC` (Vector Store, `ENG.VEC.210.101.COR` today) are marked **post-MVP**. In the work-item tracker this is the `[Post-MVP]` marker after the ID (see `work-item-ids.md`); no codes change.

### Apps layer decisions (2026-12-13)

**(proposed)** After the apps-layer review:

| # | Decision | Detail |
|---|---|---|
| 1 | Keep `APP.LDG` | Ledger stays the one app. The six `TOL.LDG` slots move under it, numbers unchanged: `APP.LDG.010.201` manifest and Space activation, `110.201` inject schemas, `210.201` DoubleEntryLedger view, `220.201` ReceiptInspector view, `310.101` NetWorth and Budget card, `510.501` `categorize_transactions` tool. |
| 2 | Drop `APP.HST` | The shell is core. |
| 3 | Drop `APP.SRV` | The server is core (`ENG.SRV`). |
| 4 | `APP.GIT` becomes `PLG.GIT` | A plugin, not a dev operation. Relabelled from "GitHub Projects" to **GitHub**: a full plugin covering all GitHub read and write permissions and connector work, not only the Kanban. The Kanban bridge `PLG.GIT.610.201` and the `central-github-kanban` CLI are parts of it. |
| 5 | Old v2 keys | The six `DSK.AGT.OBJ.*` `old:` keys in `v4-remap-from-v2.yaml` stay as they are. |

**Migration hazards:** `dewey.md` still lists `TOL.LDG.*` and has no `APP.*` codes; the `conn-github-projects` crate id, allow-list and the `PLG.GIT` name in code keep the old "Projects" wording until a code PR. Widening `PLG.GIT` to all GitHub permissions is a scope and permission-grant change for the plugin manifest, not decided here beyond the label.

### Multiplayer outline (2026-12-13)

**(approved by Powerline 2026-12-13; slot numbers not yet assigned)** Builds on #137 (CNTRL-F-005 "Multiplayer mode and members", `ENG.SYN.290.201`) and #135 (CNTRL-F-003 "Chat", `CVS.BLK.260.201`), both open and post-MVP. The six new modules `ENG.PRS`, `ENG.MBR`, `CVS.COE`, `SHL.NTF`, `PLG.CHT` and `PLG.BRD` are approved. Slot numbers (CCC.III) are not assigned; only the three existing numbers carry over.

**Suggested split (to weigh, not decided):** the base layer stays in core with the sync engine; chat and discussion boards sit on top as a plugin; a wiki is a shared Space on a hub, with no code of its own.

**1. Live sync, presence, co-editing (core)**

| Module | What it covers | State |
|---|---|---|
| `ENG.SYN` (existing) | Live sync of an open object between people; `ENG.SYN.290.201` Multiplayer mode (#137) carries over | existing |
| `ENG.PRS` | Presence: online state, which object someone has open, typing, cursor and selection positions | **approved 2026-12-13** |
| `CVS.COE` | Co-editing on the canvas: live cursors, selections, "who is editing" markers | **approved 2026-12-13** |
| `ENG.SYN` conflicts | Stay as decided: core settles clashes; the shell conflict card `SHL.CFL` shows only what sync cannot settle | existing / proposed |

**2. Shared Space: invite, join, roles, leave (core)**

| Step | Module | Notes |
|---|---|---|
| Members list (`CVS.SHR.220.201`, #137) | `ENG.MBR.220.201` data, with a Members page in Space settings (`SHL.SET`) | number carries over; the old `CVS.SHR` is retired |
| Invite | `ENG.MBR` data; invite dialog from the share button `SHL.SHR` | by link and by key (decided 2026-12-13); a UCAN grant |
| Join | `ENG.MBR`; accept-invite flow | shows the Space and the role before joining |
| Roles | `ENG.MBR` enforced through `ENG.PRM` | four preset roles: owner, editor, commenter, viewer; a Space owner can make custom roles by cloning a preset and toggling permissions such as edit, comment, invite, share (approved) |
| Leave and remove | `ENG.MBR` | leaving revokes grants; the person keeps nothing they cannot sync |

**3. Chat between people (plugin)**

| Module | What it covers |
|---|---|
| `PLG.CHT` (**approved**; the Space owner turns chat on or off, and if on, joining that Space installs `PLG.CHT` as a required plugin; the owner picks full history or from-join only, full by default) | Channels, direct messages, threads, mentions, reactions. The chat block `CVS.BLK.260.201` (#135) stays the canvas slot that hosts it. |
| `SHL.NTF` (**approved**) | Notification center in the shell; `PLG.CHT` and others post to it. In core so notifications work without the chat plugin. |
| `PLG.BRD` (**approved**) | Boards (discussion boards), a plugin; hubs can install it and share it in their packs. Boards owns discussion threads; `TOL.POL` owns voting only. |
| Wiki | A plain Space; no code of its own (decided 2026-12-13). |

**Flags**
- **Core or plugin:** presence, members and notifications are core because shared Spaces and sync need them with no plugin; chat and boards are plugins by the rule "if Central runs without it, it is an extension". Counter-view: if chat is the main reason to share a Space, it may need to ship by default.
- **Overlap (resolved):** Boards owns discussion threads; `TOL.POL` owns voting only.
- **Code collisions:** the code uses `CVS.SHR.220.101` (member label) and `CVS.SHR.230.201` (incoming share) in the Sprint 25 fixtures, but neither is in `dewey.md`; they move with the `CVS.SHR` retirement.
- **Decided 2026-12-13 (open items closed):** invites are by link and by key; voice: Central Talk (`PLG.CHT`) dictates into group chat on a local server, and live group voice is post-MVP; chat install: the Space owner turns chat on or off, and if on, joining that Space installs `PLG.CHT` as a required plugin; history: the owner picks full history or from-join only, full is the default.
- **Not done:** no issues or issue text changed (#137, #135 unchanged); no code touched.

### Marketplace decisions (2026-12-13)

**(proposed, approved by Powerline in chat)**

| # | Decision | Detail |
|---|---|---|
| 1 | `MKT.APP` stays | Not deferred. It hosts the `AGT` crate beside Ledger (`APP.LDG`). No special `AGT` entry on the Plugins tab. |
| 2 | `MKT.HUB` is a portal (option B) | Each hub page opens with a short profile of what the hub is about, then links to its packs, plugins and tools on the other tabs. The tab stays a frame, not a mixed list. |
| 3 | `MKT.PLG.210.201` wording | "Installed plugin" in place of "compiled-in plugin". |
| 4 | `MKT.TOL` slot order | `210.101` (tool list) before `210.201` (install). The list lives in `dewey.md`, which this PR does not edit; the reorder happens at promotion. |
| 5 | `MKT.PCK.210.202` and `210.203` | Marked pending promotion. |
| 6 | Four retired tab codes | One Superseded row. |
| 7 | `PLG.BRD` | Confirmed under plugins, labelled **Boards**; hubs can install it and share it in their packs. The code is approved (see the multiplayer outline). |

**Flags:** `MKT.APP` was "apps only"; it now also lists the `AGT` crate, which is not an `APP.*` code. Suggestion: describe the tab as "apps and the agent crate" and keep `AGT` a root crate. Hub profiles on `MKT.HUB` need a hub field for the profile text (a `HUB` manifest item, not designed here).

### Multiplayer decisions (2026-12-13)

**(approved by Powerline)** The four open multiplayer questions are closed:

| Question | Decision |
|---|---|
| Invites | By link and by key. |
| Voice | Central Talk (`PLG.CHT`) dictates into group chat on a local server. Live group voice is **post-MVP**. |
| Chat install | The Space owner turns chat on or off. If on, joining that Space installs `PLG.CHT` as a required plugin. |
| History | The owner picks full history or from-join only. Full is the default. |

**Follow-ups, decided (2026-12-13):**

| Question | Decision |
|---|---|
| Required plugins on join | Joining a Space that needs plugins shows one prompt listing what is required, with a single "install and join" button. Declining means not joining. This extends the dependency rule from packs (`MKT.PCK.210.203`) to Spaces. |
| History on a new device | Loads the last 24 hours by default, with an option for the last 7 days. Older history loads only as you scroll back, and only as far as the Space owner allows. Nothing is fetched in the background. |

**Chat caching rule (decided 2026-12-13):**

1. The hub host is the source of truth and holds the full chat history for its Spaces.
2. Each device keeps a local cache of only its window: the last 24 hours, or 7 days if chosen.
3. Scrolling back fetches older pages from the hub on demand, up to the Space owner's limit.
4. Pages scrolled past can drop out of the local cache after a size cap, so devices stay light and nothing is lost.

**No hub host (decided 2026-12-13):** in a peer-to-peer Space with no hub host, the full history stays on the owner's device, which is the source of truth. If the owner's device is offline, a member can load only what is already cached in their window. This is the **MVP behavior** (confirmed 2026-12-13).

**Peer hosting (post-MVP):** every device keeps content-addressed, signed copies of the chat chunks it has seen, so any online peer holding a chunk can serve it when the owner is offline. No blockchain. The owner's device stays the full-history anchor. A chunk that no online peer holds shows a "loads when they're back" placeholder. A hub host remains the always-on option. The open points are decided below.

**Peer hosting: consent rule (decided 2026-12-13)**
- Peer hosting is **opt-in, never on by default**.
- When you join a Space, the app explains in plain words that you would be helping host the Space.
- While it is on, a visible **"you're helping host"** indicator is shown.
- You set caps on storage and bandwidth, and you can change them or turn hosting off at any time.
- **Wi-Fi only by default:** serving runs on Wi-Fi only. Serving on a metered connection (mobile data, metered hotspots) is **off by default**, with an opt-in toggle for users with unlimited data who want to help the network.

**Peer hosting: what it is, in plain words**
- **Why it exists:** a Space needs its chat to stay reachable even when nobody runs a server 24/7. With peer hosting, the people in the Space help each other, so you get free hosting and better uptime without paying for a server.
- **What your device stores:** copies of the chat chunks it has already seen in that Space, signed so nobody can alter them, up to your storage cap.
- **What your device serves:** when someone in the same Space asks for a chunk you hold and the owner is offline, your device sends it, within your bandwidth cap.
- **What others can and can't see:** others get only chunks you already hold, and only if they are allowed in that Space. Nothing from other Spaces, and nothing you have not seen. Peers you connect to can see that your device is online (a peer-to-peer connection shows an address). Chunks are encrypted at rest on every device (see the decisions below).
- **When you turn it off:** your device stops serving at once and the indicator goes away. You keep your own cache and can still read your own history. Chunks only you held become unavailable to others until you or the owner is online again, and they show the "loads when they're back" placeholder.

**Peer hosting: decisions (2026-12-13)**

| # | Point | Decision |
|---|---|---|
| 1 | Who hosts | Only members of a Space can host its chunks. No outside helpers. |
| 2 | Encryption | Chunks are encrypted at rest on every device, so a lost device does not leak history. |
| 3 | Signing keys | One identity key per member, derived from their 12-word vault phrase. Each device gets its own sub-key signed by the identity key, so a lost device can be revoked without losing the identity. |
| 4 | Retention | Peers keep chunks they have seen for 30 days by default, adjustable within their storage cap, oldest cleared first. The owner's device keeps full history. The owner sets retention per type: notes and objects are permanent by default, chats can expire after a set time, and any object can carry an optional expiry date. When something expires or the owner deletes it, peers drop their copies. |
| 5 | Finding peers | The hub's server is the rendezvous point and relays when peers cannot connect directly. Local Wi-Fi discovery is a bonus. With no hub, a small rendezvous server only introduces peers and never sees content. |
| 6 | Chunk size | Fixed 256 KB. |

**Codes (approved 2026-12-13):** peer hosting is `ENG.SWM` (post-MVP); finding and relaying peers is `ENG.RDV`; the hub server role is `HUB.HST`; per-type retention and optional expiry are `ENG.RET`. Dropping peers' copies on expiry or delete is best effort: a device that is offline keeps its copy until it reconnects.

**Not designed here:** the prompt's code and the manifest field a Space uses to list its required plugins; the sync protocol for loading history on demand (`ENG.SYN`).

### Hub layer and peer-to-peer decisions (2026-12-13)

**(approved by Powerline)**

| # | Decision | Detail |
|---|---|---|
| 1 | New codes | `ENG.SWM` Swarm (post-MVP), `ENG.RDV` Rendezvous, `HUB.HST` Hub Host, `ENG.RET` Retention & Expiry. |
| 2 | Wiki | A plain Space, no code of its own. |
| 3 | Organization replaces Company | Short form Org, as a type (slot `ENG.VLT.310.206`). One type catalog defines every type once; packs only switch types on and mark them required. If a pack is removed while objects of that type exist, the type stays visible until those objects are gone. |
| 4 | Hub profile | An Organization, required by `HUB.CUS`, with hub fields such as topic and rules, set in the hub manifest. `MKT.HUB` shows it at the top of the hub page. |
| 5 | Hub packs and plugins | A hub pack lists required and optional plugins (for example `PLG.CHT`, `PLG.BRD`). "Install and join" installs the required ones; optional ones can be ticked on. |
| 6 | `HUB.TMP` and `HUB.LYT` | Post-MVP. |
| 7 | Third-party codes | Central runs the registry and assigns each hub a generic numbered ID when it first starts (for example `X0042`), with its packs numbered under it. Three-letter codes stay reserved for first-party. |
| 8 | `HUB.HST` | An extension, not core. |

**Clash check of the four new codes**
- `ENG.SWM`, `ENG.RDV`, `ENG.RET`: free in `dewey.md`, `v4-modules.yaml`, this doc and the code.
- `HUB.HST` (resolved 2026-12-13): the module letters `HST` were the shell's Window Host (`SHL.HST`, retired here and renamed `SHL.ENT`). `HUB.HST` stays as the code, not `HUB.HOS`. The leftover `SHL.HST` names in code and tests get cleaned up later.
- **Server overlap (resolved 2026-12-13):** `ENG.SRV` is the server binary. `ENG.RDV` and `HUB.HST` are roles it can run.
- **Grammar flag (resolved at promotion, 2026-12-13):** the module slot takes three letters (first-party) or `X` plus four digits (third-party, registry-assigned). The regex widens to `[A-Z]{3}|X\d{4}` in `dewey.md` 2.0.0 and `v4-remap-from-v2.yaml`; every existing code still matches.
- **Type flag (resolved at promotion, 2026-12-13):** `Company` is renamed `Organization` in `docs/types-and-properties/types.md`, `properties.md` and `dewey.md` (#426). The code enum `ObjectType::Company` is renamed in a follow-up.

**Migration hazards:** `docs/types-and-properties/types.md` and `dewey.md` are not edited; the registry service and hub-ID assignment are not designed here.

### Views (stub codes)

Today `CVS.QRY` is the query views engine and `CVS.DSH` the dashboard canvas. The five view kinds get their own module so each view can carry its own components. Mnemonics were checked against `v4-modules.yaml` and `dewey.md`: none is in use. The calendar view takes `CVS.CAL` (decided 2026-12-13, replacing the earlier stub `CVS.CLD`). The old clash with `TOL.CAL` is gone: calculators are now `TOL.CLC`.

| Code | Meaning |
|---|---|
| `CVS.TBL` (Table View) **(proposed)** | Table view |
| `CVS.KAN` (Kanban View) **(proposed)** | Kanban view |
| `CVS.CAL` (Calendar View) **(proposed)** | Calendar view |
| `CVS.GRD` (Grid View) **(proposed)** | Grid view |
| `CVS.GPH` (Graph View) **(proposed)** | Graph view |

### Extensions umbrella

Each extension is **its own root-level crate** (one crate per item, matching the CRATE-PER-ITEM rule above). Extensions are installed through `MKT` or ship as optional features; the core never depends on them.

| Extension | Layer | What it is | Today |
|---|---|---|---|
| Tools | `TOL` (Installed Tools) | Small interactive tools that plug straight into the shell (clock, timer, calculators, polls); built on one shared tool crate and supplied by apps, plugins, connectors or hubs | Layer adopted; `TOL.CLK`, `TOL.TMR`, `TOL.POL` proposed; `TOL.CLC` built in the shell today; crates in `extensions/tool-*` are being retired or moved (see **TOL module decisions**) |
| Packs | `PCK` (Installed Packs) | Installed packs and templates; small for now (planned `PCK.CRM`, `PCK.JRN`; otherwise community packs via `HUB.PCK`) | Layer adopted; the `packs/` folders are folded elsewhere or on hold |
| Plugins | `PLG` (Installed Plugins & Connectors) | Plugins, including **connectors** (bank, mail, calendar, NFC, media, Anytype, GitHub) plus the ledger extensions `PLG.INV`, `PLG.BNK`, `PLG.PAY`, `PLG.TAX`. The AI is no longer a plugin: it is the `AGT` crate | Adopted; `plugins/*` (and `extensions/conn-*` until moved) |
| Agent | `AGT` (Agent & Agent Spaces) | **Optional root crate** (optional to install), folder `agt/` at the repo root: the agent itself, formerly `PLG.AIX`, with its companions `AGT.BYK`, `AGT.VCE`, `PLG.CHT` and skills in `agt/skills/` | Adopted layer; the Agent CC UI is `AGT.CMD` (`APP.AGT` deprecated) |
| Apps | `APP` (Applications) | Dock applications with their own lifecycle (first- and third-party). **Inside the extensions umbrella**; candidate modules `APP.LDG` (Ledger, the finance core) and others are listed in Pending proposals | Layer adopted ([#370](https://github.com/PoweredUpLabs/Central/issues/370), CNTRL-T-041); no module adopted |
| Marketplace | `MKT` (Marketplace) | Storefront for installing extensions | Adopted |
| Hub | `HUB` (Community Hub) | Community hub and contributions | Adopted layer; most modules proposed |

**Dev tooling (`DEV`, proposed)** is neither core nor an extension: it never ships in the app. It holds `DEV.OPS` (builds, releases, docs gates, Windows installer) and `DEV.TST` (smoke tests), split out of `ENG`.

**Folded in from other work (tracked here from 2026-12-13):**

- **[#370](https://github.com/PoweredUpLabs/Central/issues/370) (CNTRL-T-041)** adds the `APP` layer. Under this scaffold `APP` sits inside the extensions umbrella (table above), not in core.
- **[PR #372](https://github.com/PoweredUpLabs/Central/pull/372) (CNTRL-T-040)** renames the AI agent to **Central agent** and Agent HQ to **Agent CC**, with a Dewey **1.0.1** PATCH (labels only, IDs unchanged). The old agent name no longer appears in this file. #372 stays open and is not merged by this proposal.

**Open points for Powerline:**

1. **AI placement (resolved 2026-12-13).** The AI is no longer a plugin: `PLG.AIX` becomes the optional `AGT` crate (folder `agt/`). `APP.AGT` is deprecated and folded into `AGT`.
2. **Root-level layout (planned 2026-12-13).** `extensions/` is retired: plugins merge into `plugins/`, tools move to `tools/`, and every optional crate lives in a folder named for its layer. See **Plugins batch decisions**.
3. **Agent runtime (resolved 2026-12-13).** `AGT.RTR` lives only in the `agt` crate; nothing in core may depend on it. The `COR` platform listing of `AGT.RTR` in `dewey.md` is to be corrected on promotion.

### Not covered by this proposal

No codes move, no crate moves, and no existing row in `dewey-proposed.md` is edited. The only edits are this section and the **Changelog** at the bottom of the file.

---

## Uncoded shared components (CNTRL-T-050)

> **Status: approved by Powerline 2026-12-25 and promoted to `dewey.md` 2.3.0 (§8.7).** Shared Slint components on `staging` that
> have no Dewey code and no match in `dewey.md` §8.5 or §8.6. The names behind `SHL.ENT.011.001–027`
> are only in Figma, so buttons, text and password fields, switches and checkboxes are assumed to be
> covered there and are not listed.

| Code | Component | Slint today | Note |
|---|---|---|---|
| `SHL.ENT.011.077.DSK` | avatar | `Avatar` (`primitives.slint`) | Check against `011.001–027` first |
| `SHL.ENT.011.078.DSK` | tag-pill | `TagPill` (`primitives.slint`) | Check against `011.001–027` first |
| `SHL.ENT.011.079.DSK` | icon-tile | `RowIcon` (`sidebar/rows.slint`), `KindIcon` (`settings-privacy.slint`) |  |
| `SHL.ENT.011.080.DSK` | empty-note | `EmptyNote` (`sidebar/rows.slint`, `inspector.slint`), `Placeholder` (`space-settings.slint`) |  |
| `SHL.ENT.011.081.DSK` | key-cap | `SettingsKey` (`settings/kit.slint`) | A keyboard key |
| `SHL.ENT.011.082.DSK` | pin-cells | `PinCells` (`settings/lock-dialog.slint`) |  |
| `SHL.ENT.011.083.DSK` | color-swatch | `Swatch` (`settings/window.slint`) |  |
| `SHL.ENT.011.084.DSK` | settings-row | `SettingsRow` (`settings/kit.slint`), `SettingRow` (`rsb/layout-widget.slint`) | Label, description and one control |
| `SHL.ENT.011.085.DSK` | settings-card | `SettingsCard` (`settings/kit.slint`), `SectionCard`, `SurfaceCard` (`plugins/ai/ui`) |  |
| `SHL.ENT.011.086.DSK` | section-title | `SettingsSection`, `SettingsPageTitle`, `SectionTitle`, `GroupTitle`, `PageTitle` |  |
| `SHL.ENT.011.087.DSK` | menu-surface | `MenuCard` (`views/view-menu.slint`) | The container the `menu/*` rows sit in |
| `SHL.ENT.011.088.DSK` | inline-note | `VaultNote`, `LockNote`, `MenuNote` |  |
| `SHL.ENT.011.089.DSK` | text-link | `VaultLink` (`onboarding/vault-kit.slint`) |  |
| `SHL.RAL.420.001.DSK` | New object menu | `CreateMenu` (`sidebar/create-menu.slint`) | The menu itself; its parts have `420.101`, `420.201`, `420.202`, `420.205` |

## Archive (historical proposal sections)

# Vault key credential manager (CNTRL-F-080)

| Proposed code | Component | What it covers | Why this slot |
|---|---|---|---|
| `ENG.SYN.240.205.COR` | `PartitionedSecretStore` (`crates/vault-keys/src/credential.rs`) | Vault key in the OS credential manager; device/PIN secrets in host state, never under vault data | `ENG.SYN.240.*` already covers secret stores in `vault-keys` tests (`240.101`–`240.204`); `205` is the next implementation slot in that family |

# Dewey codes for the nine formerly uncoded shell controls

> **Status: approved by Powerline on 2026-12-03, applied to the controls, and moved
> into `dewey.md` and `docs/sprint-plan.md` on 2026-12-10 (CNTRL-T-006).** These
> nine controls had no fitting code in `dewey.md` or `docs/sprint-plan.md`. Each
> proposal below follows the v4 grammar (`LLL.MMM.CCC.III.PPP`) and the **CCC** / **III**
> matrices in `dewey.md` §3.4, and none collides with a code already used in
> `docs/` or `apps/`.
>
> Each control's accessible-label is now its code. Historical proposal table kept below.

| Proposed code | Control (where) | What it covers | Why this slot |
|---|---|---|---|
| `SHL.DOK.130.201.DSK` | Open settings (`shell.slint`, gear button in the channel sidebar) | Settings button in the channel sidebar that opens Settings | The button sits in Zone 1; `1xx` holds rail pins and buttons (`110`, `120` are the two global pins), so `130` is the next slot. Kept out of `SHL.SET.010`–`070` and `410`, which the Figma work uses for the vault and settings screens. |
| `SHL.RAL.210.206.DSK` | New object (`space-sidebar.slint`, "+ New ‹type›") | Create an object of the type selected in the Object Types section | `220` is the Object Types section (`220.202` is "+ New Type"); `2xx` write. Kept apart from the topbar's `SHL.TTL.130.201.DSK`. |
| `SHL.RAL.210.207.DSK` | Shared data (`space-sidebar.slint`) | Sidebar link to the Shared Data ledger (was `CVS.SHR`; the sharing data is now `ENG.PRM`), with its badge count | `230` holds the sidebar nav links (`230.101`–`230.104`); next free slot. |
| `CVS.SCM.010.001.DSK` | Open types (`cvs-scm.slint`, "Types" button) | Schema & types panel frame and the button that opens it | `SCM` module; `010` region frame. `CVS.SCM` has no frame code yet. |
| `CVS.SCM.010.002.DSK` | Close library (`sprint-16.slint`) | Templates and property library overlay frame and its close button | The overlay hosts several `CVS.SCM` features (`230.101` library, `400.101` template picker), so its close belongs to the frame, not one feature. |
| `CVS.BLK.010.002.DSK` | Open editor marks (`sprint-21-editor.slint`, "Marks" button) | Editor tools surface frame and the button that opens it | The surface holds many `CVS.BLK` features (marks `210.313`, layouts `140.00x`, and more), so its opener belongs to a frame code. |
| `CVS.BLK.120.102.DSK` | Featured properties (`sprint-15-object-chrome.slint`) | Featured properties row under the title, read-only display | `120` is the properties header; `1xx` read. Placement is set by `SHL.RAL.340.101.DSK`. |
| `CVS.BLK.110.401.DSK` | Object Private / Shared toggle (`inspector.slint`) | Object-level visibility switch between private and shared | `110` is the object header (title, icon, type); `4xx` privacy. The per-property lock stays `CVS.BLK.120.401.DSK`. |
| `CVS.BLK.210.201.DSK` | To-do checkbox (`blocks.slint`) | To-do block checkbox marks the block done or not done | `210` is block editing; `2xx` write. `210.2xx` is unused (`210.3xx` is keys and other micro-interactions). |

## How each control is labelled

Sub-actions keep the existing convention: they share the code and are told apart by
`accessible-value`.

- Open settings: `SHL.DOK.130.201.DSK`, value `open`
- New object: `SHL.RAL.210.206.DSK`, value `create`
- Shared data: `SHL.RAL.210.207.DSK`, value `open`
- Open types: `CVS.SCM.010.001.DSK`, value `open`
- Close library: `CVS.SCM.010.002.DSK`, value `close`
- Open editor marks: `CVS.BLK.010.002.DSK`, value `open`. The Sprint 21 editor surface that held this button was removed on `staging` (Sprint 59), so no control carries the code now; it stays reserved for the editor tools surface.
- Featured properties: `CVS.BLK.120.102.DSK`, value is the featured line, as today
- Object visibility: `CVS.BLK.110.401.DSK`, value `private` or `shared`, as today
- To-do checkbox: `CVS.BLK.210.201.DSK`, checked state as today

# Dewey codes for the status bar

> **Status: approved by Powerline on 2026-12-04, applied to the status bar
> (`apps/central-shell/ui/status-bar.slint`), and moved into `dewey.md` and
> `docs/sprint-plan.md` on 2026-12-10 (CNTRL-T-006).** Powerline chose
> `SHL.SET.270.101.DSK` for the version, so a click opens Settings › Updates. The Team
> Library component `shell-status-bar` (Figma node 29:403, 1180×24) has one coded part,
> Sync status `SHL.RAL.140.101.DSK`, and four parts named `UNCODED`. Historical proposal
> table kept below.
>
> The whole bar goes in `SHL.TTL` (Zone 3), because the Figma component already puts its
> sync status there, so every part of the bar is found under one module.

| Code | Part (Figma layer) | What it covers | Why this slot |
|---|---|---|---|
| `SHL.TTL.020.001.DSK` | `shell-status-bar` | The 24px status strip along the bottom of the canvas | `0xx` region frame; `010.001` is the topbar's frame, so the bottom strip takes `020.001`. |
| `SHL.RAL.140.101.DSK` | Sync status (already coded) | "Synced to Deandra · 2 min ago" with its dot | Existing code; the status bar copy is told apart by value `status-bar`. |
| `SHL.TTL.140.402.DSK` | Vault privacy ("Private vault") | Shows whether the vault is private or shared | `140` is sync and sharing (`140.401` is Share); `4xx` privacy. |
| `SHL.TTL.150.101.DSK` | Agent activity ("Agent idle") | What the agent is doing now: idle, thinking, running a task | `150` is the agent (`150.201` opens the chat panel, formerly the drawer); `1xx` read. |
| `SHL.TTL.180.101.DSK` | Object stats ("412 words · 2 tasks open") | Counts for the open object | `180` is the next free group; `1xx` read. |
| `SHL.SET.270.101.DSK` | Version ("v26.12.03b2") | The running build's version; a click opens Settings › Updates | Sits with Updates (`SHL.SET.270.201.DSK` is the new-version notice); `1xx` read. Chosen over `SHL.TTL.190.101.DSK` so the click belongs to Updates. |

# New module: SHL.CRL, context rail (was SHL.INS)

> **Status: proposed 2026-12-11, waiting on Powerline's OK.** Powerline (Dec 11): the properties sidebar and editing type sidebar don't live on the canvas, so they get their own right-sidebar module, not `CVS`. Replaces the Dec 10 `CVS.BLK.130.x` / `CVS.SCM.310.x` proposals, which were never used. On OK, add `- { code: INS, name: Zone 5 Inspector (right sidebar) }` under `SHL` in `v4-modules.yaml`. Codes follow the **CCC** / **III** matrices in `dewey.md` §3.4. The dynamic properties header under the title stays `CVS.BLK.120.101` (canvas).

| Proposed code | Control | Replaces | Issue |
|---|---|---|---|
| `SHL.RAL.040.001.DSK` | Right sidebar frame (opens, closes, holds one panel) | | #122 |
| `SHL.RAL.040.301.DSK` | Properties toggle button (eye icon) and Ctrl+Shift+R | | #200 |
| `SHL.RAL.270.001.DSK` | Object properties sidebar | `CVS.BLK.130.101.DSK` | #201, #198 |
| `SHL.RAL.270.202.DSK` | Edit a property value in the sidebar | | #201 |
| `SHL.RAL.270.002.DSK` | Local section | | #202 |
| `SHL.RAL.250.001.DSK` | Editing type sidebar | `CVS.SCM.210.202.DSK` | #203, #198 |
| `SHL.RAL.250.207.DSK` | Cancel and Save the editing type sidebar | | #203 |
| `SHL.RAL.310.201.DSK` | Type name and plural name | | #203 |
| `SHL.RAL.320.001.DSK` | Layout widget | | #204 |
| `SHL.RAL.320.206.DSK` | Layout | | #204 |
| `SHL.RAL.320.202.DSK` | Header position | | #204 |
| `SHL.RAL.320.203.DSK` | Properties view | | #204 |
| `SHL.RAL.320.204.DSK` | Full width | | #204 |
| `SHL.RAL.330.201.DSK` | Templates widget | | #205 |
| `SHL.RAL.340.001.DSK` | Properties widget | | #206 |
| `SHL.RAL.340.101.DSK` | Header section | | #206 |
| `SHL.RAL.340.102.DSK` | Properties panel section | | #206 |
| `SHL.RAL.340.103.DSK` | Hidden section | | #206 |
| `SHL.RAL.340.104.DSK` | Found in objects section | | #206 |
| `SHL.RAL.340.301.DSK` | Drag a property between sections | | #206 |

Retired codes (`CVS.BLK.130.101`, `CVS.SCM.210.202`) are not reused. The PR that moves each one renames its `accessible-label`, tests and docs together.

# Dewey codes for a note's header (#198)

> **Status: proposed 2026-12-11 for CNTRL-F-035 (#198), waiting on Powerline's OK.**
> `ENG.VLT.320.284`–`286` are the next free property numbers in `properties.md`;
> `SHL.RAL.320.205` follows the four Layout widget rows (#204); `CVS.BLK.120.103`
> is the next free slot in the properties header (`120.101` is the inspector list,
> `120.102` the older read-only featured row in `sprint-15-object-chrome.slint`).
> Up, X and Library are seeded as default User properties until the owner picks
> their class (default, pack, or Up becoming Parent from #196).

| Proposed code | Control or property | What it covers | Issue |
|---|---|---|---|
| `ENG.VLT.320.284.COR` | Up | Objects (one): the note this one sits under in a Zettelkasten | #198 |
| `ENG.VLT.320.285.COR` | Across | Objects: related notes across the Zettelkasten | #198 |
| `ENG.VLT.320.286.COR` | Library | Select: the note's library code (100.1, 200.4); sorting by it keeps related notes together | #198 |
| `SHL.RAL.320.205.DSK` | Description switch | Editing type sidebar: Show or Hide the description line for every object of the type; hiding keeps each object's text. Values `show`, `hide`, with `\|selected` on the chosen one | #198 |
| `CVS.BLK.120.103.DSK` | Header property chip | One of the type's Header properties in the featured row after the type; a link opens its object, anything else opens the Properties sidebar. Value `key=shown value` | #198 |
| `CVS.BLK.120.301.DSK` | Header property tip | Hover pop-up on Up (`parent`) and Across (`across`) chips. Value `key\|tip text` | #198 |

# Dewey codes for the Layout widget's type properties (#204)

> **Status: proposed 2026-12-11 for CNTRL-F-040 (#204), waiting on Powerline's OK.**
> `ENG.VLT.320.287` and `288` are the next free property numbers in `properties.md`
> after #198's `284`–`286`. Both are set by the Layout widget (`SHL.RAL.320.204`,
> `320.203`) and stored on the type object.

| Proposed code | Property | What it covers | Issue |
|---|---|---|---|
| `ENG.VLT.320.287.COR` | Full width | Checkbox on the type: objects use the canvas's whole width instead of the 728px column; stored as `full_width` | #204 |
| `ENG.VLT.320.288.COR` | Properties view | Select on the type: the header's featured properties on one line or as a list; stored as `properties_view` | #204 |

# Dewey code for the developer guide

> **Status: proposed 2026-12-11, waiting on Powerline's OK.** `DEV.OPS.060.x` is unused in `docs/` and `apps/`.

| Proposed code | What | Issue |
|---|---|---|
| `DEV.OPS.060.101.BLD` | Developer guide, `docs/developers/README.md` (vision, philosophy, stack, architecture, Dewey lookup, Figma → Slint, plugins, issue flow) | #210 |

# Dewey code for the promo video

> **Status: proposed 2026-12-11, waiting on Powerline's OK.** `DEV.OPS.070.x` is unused.

| Proposed code | What | Issue |
|---|---|---|
| `DEV.OPS.070.101.BLD` | Central promo video for TikTok and Instagram | #211 |

# Dewey codes for types and properties settings (epic #122)

> Proposed Dec 10–11 for epic #122 and flagged to the owner. `SHL.INS` (right sidebars) is a
> proposed module, not yet in `v4-modules.yaml`; its codes match the Figma Team Library
> component `type-edit-sidebar`.

| Code | Part | What it covers |
|---|---|---|
| `SHL.RAL.120.201.DSK` | Settings button | Button beside the space name (top left) that opens space settings |
| `SHL.SET.080.001.DSK` | `space-settings-window` | Space settings window: General, Notifications, Remote storage, Bin, Removal history, Content model |
| `SHL.SET.080.101.DSK` | Nav row | One page in the space settings nav (value = page) |
| `CVS.SCM.210.110.DSK` | Object types page | User types first, then System types with a lock (promoted in `dewey.md` 3.4.0) |
| `CVS.SCM.230.110.DSK` | Properties page | User properties first, then System properties with a lock |
| `CVS.SCM.210.120.DSK` | `type-layout-preview` | Canvas preview of a type's layout beside the edit-type sidebar |
| `CVS.SCM.210.204.DSK` | Layout settings | Saved layout, header position, properties view and width of a type |
| `CVS.SCM.230.102.DSK` | Property name field | Name field in the property sidebar |
| `SHL.RAL.250.001.DSK` | `type-edit-sidebar` | Edit-type sidebar (Anytype style) |
| `SHL.RAL.310.201.DSK` | Type name and plural | Name fields in the edit-type sidebar |
| `SHL.RAL.320.206.DSK` | Layout | Basic, Profile or Task (Note layout removed) |
| `SHL.RAL.320.202.DSK` | Header position | Left, Center or Right |
| `SHL.RAL.320.203.DSK` | Properties view | Line, or List (grid of two or more columns) |
| `SHL.RAL.320.204.DSK` | Full width | Width switch |
| `SHL.RAL.340.101.DSK` | Header properties | Properties shown in the object header |

# Plugin architecture (#213)

> Approved Dec 11 (owner rule) for `CNTRL-F-045`. Each code moves into `dewey.md` in the
> PR that first uses it.

| Code | Part | What it covers |
|---|---|---|
| `ENG.EXT.010.101.COR` | `plugin.toml` | Manifest parse and validation (`crates/plugin-sdk`) |
| `ENG.EXT.010.102.COR` | Tier and category | Trust tier, category, effective tier |
| `ENG.EXT.010.201.COR` | Seams and registry | `Plugin` and seam traits, `Host`, `PluginHost`, `PermissionedHost` |
| `ENG.EXT.010.401.COR` | Compatibility | SDK SemVer check, "Needs plugin SDK x" |
| `ENG.EXT.510.501.COR` | MCP registry | Plugin MCP tools listed as `<slug>_<name>` and routed |
| `DEV.OPS.080.101.BLD` | Layout gate | `plugins/*` crates have `plugin.toml`, a shell feature and a registry line; core never depends on a plugin |
| `SHL.BNT.050.001.DSK` | Plugin panel | plugin panel host frame (value `<plugin-id>/<panel-id>`) |
| `SHL.BNT.050.201.DSK` | Panel node event | Button, input, toggle or select in a plugin panel (`@<node-id>`) |
| `SHL.TTL.020.101.DSK` | Plugin status item | Status bar slot for plugin items (`@<plugin-id>/<item-id>`) |
| `SHL.TTL.120.202.DSK` | Plugin command | Ctrl+K "Commands" section row (value `<plugin-id>/<command-id>`) |
| `SHL.SET.070.011.DSK` | Settings › Plugins nav | One plugin settings page in the nav (value `<plugin-id>/<page-id>`) |
| `SHL.SET.290.201.DSK` | Plugin setting save | Saving one plugin setting field (value `<plugin-id>/<key>`) |
| `MKT.PLG.110.101.DSK` | Category chips | Plugins tab category filter (value `chip:<category>`) |
| `MKT.PLG.210.101.DSK` | Plugin list | Plugins in catalog order (tier, then name) |
| `MKT.PLG.310.101.DSK` | Plugin card details | Tier badge, category, "Connects to" (`@<id>`) |
| `MKT.PLG.910.101.DSK` | Empty and incompatible | "No plugins yet" or "Needs plugin SDK x" |
| `MKT.PLG.210.201.DSK` | Install / Uninstall | Kept; the wording becomes "installed plugin" (was "compiled-in plugin"); the mechanism is left to the code PR |

# Dewey code for the object tab strip (CNTRL-T-021)

> **Status: approved by Powerline on 2026-12-11 (owner rule), applied to
> `apps/central-shell/ui/staging-layouts.slint` and moved into `dewey.md`.** Team
> Library components `object-tab-strip` and `object-tab`.

| Code | Part | What it covers | Why this slot |
|---|---|---|---|
| `SHL.TTL.115.101.DSK` | `object-tab-strip`, `object-tab` | The strip of open objects above the object page, each tab and its close button | Chrome that belongs with the topbar's history controls (`110.102` back and forward); `115` is free inside the `1xx` headers and toolbars range. Kept in `SHL.TTL` though it sits in Zone 4, where Anytype draws the same strip. |

Parts share the code and differ by value: the strip `strip` (role `tab-list`), each tab
`tab:<object-id>` (role `tab`, checked when active), each × `close:<object-id>` (role
`button`). The dead ‹ › arrows are not labelled; if wired they take `SHL.TTL.110.102.DSK`.

# Dewey codes for widgets-rail edit flow (CNTRL-F-047)

> **Status: proposed in #233 (2026-12-11).** Team Library targets: `widgets-edit-control`,
> `widgets-manage-sections`. Used in Slint pending Powerline approval.

| Code | Part | What it covers | Why this slot |
|---|---|---|---|
| `SHL.RAL.350.207.DSK` | `widgets-edit-control` | Edit widgets / Done on the widgets sidebar | `280` is widgets-rail chrome; `201` is the primary edit entry, like other sidebar actions |
| `SHL.RAL.350.102.DSK` | `widgets-manage-sections` | Reorder, hide, and add back widget-rail sections | `101` is the manage/list pattern inside `280` |

# Dewey code for the space switcher popover (CNTRL-T-022)

> **Status: approved by Powerline on 2026-12-11 (owner rule), applied to
> `apps/central-shell/ui/space-sidebar.slint` and moved into `dewey.md`.** Team
> Library component `space-switcher-popover`.

| Code | Part | What it covers | Why this slot |
|---|---|---|---|
| `SHL.RAL.410.101.DSK` | `space-switcher-popover` | The popover of spaces that opens from the widgets sidebar header | Popover inside the widgets sidebar; `4xx` is modals, popovers and pickers, and `410` is free. |

The header that opens it stays `SHL.RAL.020.001.DSK@switch`. Rows reuse the codes of
the actions they perform, told apart from the channel rail by the `switcher:` prefix:
each space `SHL.DOK.210.201.DSK@switcher:<space-id>` (description = space id, selected
when active) and New space `SHL.DOK.410.201.DSK@switcher:new`.

# Dewey codes for the bank setup modal (CNTRL-F-050)

> **Status: approved by Powerline on 2026-12-11** (owner's word on the call: "Mark them
> approved"), for #263. Each code moves into `dewey.md` in the PR that first uses it.
> **Moved into `dewey.md` on 2026-12-12** with the #263 PR; this table stays as the record.
> From 2026-12-11 the owner also lets codes that Claude threads pick be marked approved the
> same way; each still gets a row here first so no slot is reused.

| Code | Part | What it covers | Why this slot |
|---|---|---|---|
| `SHL.SET.420.001.DSK` | Plugin setup modal | Centred frame that dims the app behind it; value `<plugin-id>/<modal-id>;step:<n>` | `SHL.PNL` is plugin panels; `010` is the panel host and `030` is free for the modal host |
| `SHL.SET.420.201.DSK` | Setup modal footer | Back, Next, Cancel, Done (values `back`, `next`, `cancel`, `done`) | `2xx` is the write grain inside `030` |
| `PLG.BNK.410.301.DSK` | Bank login handoff | Open the provider's login in the external browser and come back to the app | Third step of the `410` connect flow, after the picker (`001`) and provider setup (`201`) |
| `PLG.BNK.410.401.DSK` | Map bank accounts | Map each bank account to a budget account (`Assets:` or `Liabilities:` path) | Last step of the `410` connect flow |
| `PLG.BNK.510.101.DSK` | Connected banks list | Each connected bank with status and last sync, per-bank Sync and Disconnect | `510` is free; `101` is the list grain |
| `PLG.BNK.510.201.DSK` | Add bank | Reopens the bank setup modal from the connected banks list | `201` is the list's add action |

# Block action menu codes (CNTRL-T-023)

> **Status: decided 2026-12-11 (Stella, recommended answer adopted).** No new code.

- `CVS.BLK.430.001.DSK` is **withdrawn** in favour of the shipped
  `CVS.BLK.180.203.DSK`. The menu shipped under `180.203` with Sprint 45 and belongs with
  its `180` editor-tools siblings. The Team Library component `block-action-menu` now
  points at `CVS.BLK.180.203.DSK`. A withdrawn code stays out of the tree.
- The Sprint 45 family (`CVS.BLK.180.201`, `180.202`, `180.203`, `180.204`, `180.301`)
  moved from the undocumented allowlist into `dewey.md`.
- Every block's drag handle reports `CVS.BLK.180.203.DSK` with its block id as value; the
  open menu frame reports `open:<block-id>`.
- Each menu item takes the code of the action it performs: Turn into
  `CVS.BLK.210.303.DSK@turn-into:<kind>`, Color and Background
  `CVS.BLK.210.313.DSK@block-color|block-background`, Duplicate
  `CVS.BLK.210.315.DSK@<block-id>`, Copy as Markdown `CVS.BLK.210.308.DSK@copy-markdown`,
  Move to object `CVS.BLK.210.307.DSK@move-to`, Move up and down
  `CVS.BLK.210.304.DSK@up|down`, Indent `CVS.BLK.210.312.DSK`, Delete
  `CVS.BLK.210.305.DSK`.

# Dewey registry refresh for the Dec 10 Figma components (CNTRL-T-025)

> **Status: 2026-12-11. Every code below is approved (owner rule, Dec 11) and is in
> `dewey.md` with its Figma component name.** No new codes. Nine codes that were in
> code and tests but not in the draft moved in, and the allowlist rows for
> `CVS.QRY.120.201` to `120.203` were removed. `DEV.OPS.010.101.BLD` pins the batch as
> `APPROVED_CNTRL_T_025_IDS`. The withdrawn block-menu code stays out of the draft and out
> of code (see CNTRL-T-023 above); `block-action-menu` is `CVS.BLK.180.203.DSK`.

| Code | Component (Team Library) | Approval | Change here |
|---|---|---|---|
| `SHL.TTL.115.101.DSK` | `object-tab-strip`, `object-tab` | Approved 2026-12-11 (CNTRL-T-021) | Checked in draft |
| `SHL.RAL.410.101.DSK` | `space-switcher-popover` | Approved 2026-12-11 (CNTRL-T-022) | Checked in draft |
| `CVS.BLK.180.203.DSK` | `block-action-menu` | Sprint 45; documented 2026-12-11 (CNTRL-T-023) | Checked in draft |
| `CVS.BLK.180.201.DSK` | slash menu (Sprint 45) | Sprint 45; documented 2026-12-11 (CNTRL-T-023) | Component name added |
| `CVS.BLK.180.202.DSK` | markdown shortcuts (Sprint 45) | Sprint 45; documented 2026-12-11 (CNTRL-T-023) | Component name added |
| `CVS.BLK.180.204.DSK` | marks toolbar (Sprint 45) | Sprint 45; documented 2026-12-11 (CNTRL-T-023) | Component name added |
| `CVS.BLK.180.301.DSK` | nested list keys (Sprint 45) | Sprint 45; documented 2026-12-11 (CNTRL-T-023) | Component name added |
| `SHL.RAL.430.002.DSK` | `new-type-dialog` | Already in draft | Component name added |
| `SHL.SET.410.001.DSK` | `lock-central-dialog` | Already in draft (2026-12-03) | Component name added |
| `SHL.SET.410.002.DSK` | `lock-central-dialog` | Already in draft (2026-12-03) | Component name added |
| `CVS.DSH.310.101.DSK` | `dashboard-slot-card` | Already in draft | Component name added |
| `CVS.DSH.310.102.DSK` | `dashboard-slot-card` | Already in draft | Component name added |
| `CVS.DSH.310.103.DSK` | `dashboard-slot-card` | Already in draft | Component name added |
| `CVS.DSH.310.104.DSK` | `dashboard-slot-card` | Already in draft | Component name added |
| `CVS.DSH.310.105.DSK` | `dashboard-slot-card` | Approved 2026-12-11 | Added to draft |
| `SHL.TTL.140.402.DSK` | `shell-status-bar` item | Approved 2026-12-04 | Component name added |
| `SHL.TTL.150.101.DSK` | `shell-status-bar` item | Approved 2026-12-04 | Component name added |
| `SHL.TTL.180.101.DSK` | `shell-status-bar` item | Approved 2026-12-04 | Component name added |
| `SHL.SET.270.101.DSK` | `shell-status-bar` item | Approved 2026-12-04 | Component name added |
| `PLG.TPO.350.201.DSK` | `shell-topbar` timer pill | Already in draft | Component name added |
| `SHL.RAL.210.205.DSK` | `widgets-sidebar` row | Already in draft | Component name added |
| `CVS.SCM.010.001.DSK` | `widgets-sidebar` row | Approved 2026-12-03 | Component name added |
| `SHL.RAL.210.006.DSK` | `widgets-sidebar` row | Approved 2026-12-11 | Added to draft; keeps its name-stub test |
| `CVS.QRY.110.204.DSK` | `view-toolbar` control | Approved 2026-12-11 | Added to draft |
| `CVS.QRY.120.201.DSK` | `view-toolbar` control | Approved 2026-12-11 | Added to draft; allowlist row removed |
| `CVS.QRY.120.202.DSK` | `view-toolbar` control | Approved 2026-12-11 | Added to draft; allowlist row removed |
| `CVS.QRY.120.203.DSK` | `view-toolbar` control | Approved 2026-12-11 | Added to draft; allowlist row removed |
| `CVS.QRY.010.202.DSK` | `view-toolbar` control | Approved 2026-12-11 | Added to draft |
| `CVS.BLK.140.002.DSK` | `object-header` | Already in draft | Component name added |
| `CVS.BLK.110.205.DSK` | `object-header` | Approved 2026-12-11 | Added to draft |
| `SHL.TTL.120.301.DSK` | Ctrl+K palette (named in #185) | Approved 2026-12-11 | Added to draft |

# Dewey codes for Agent run and Rule properties (CNTRL-F-015, #141)

> **Status: proposed 2026-12-12, waiting on Powerline.** #141's Dewey block names the
> Agent run (`ENG.VLT.310.242.COR`) and Rule (`ENG.VLT.310.243.COR`) types but not their
> properties. These take the next free `320` numbers; `320` fills at `299`, so the last two
> continue in `321` as `docs/types-and-properties/types.md` says. The rows are in
> `docs/types-and-properties/properties.md` marked "code proposed". No code or test carries them.

| Proposed code | Property (key) | Applies to |
|---|---|---|
| `ENG.VLT.320.290.COR` | Run agent (`run_agent`) | Agent run |
| `ENG.VLT.320.291.COR` | Run provider (`run_provider`) | Agent run |
| `ENG.VLT.320.292.COR` | Provider grantee (`provider_grantee`) | Agent run |
| `ENG.VLT.320.293.COR` | Run model (`run_model`) | Agent run |
| `ENG.VLT.320.294.COR` | Run status (`run_status`) | Agent run |
| `ENG.VLT.320.295.COR` | Tool calls (`tool_calls`, private) | Agent run |
| `ENG.VLT.320.296.COR` | Changed objects (`changed_objects`) | Agent run |
| `ENG.VLT.320.297.COR` | Approvals (`approvals`, private) | Agent run |
| `ENG.VLT.320.298.COR` | Tokens used (`tokens_used`) | Agent run |
| `ENG.VLT.320.299.COR` | Run conversation (`run_conversation`) | Agent run |
| `ENG.VLT.321.201.COR` | Rule text (`rule_text`) | Rule |
| `ENG.VLT.321.202.COR` | Rule agent (`rule_agent`) | Rule |

# Dewey code for phone agent ask relay (CNTRL-F-019, #145 Part B)

> **Status: approved by Powerline on 2026-12-12**, moved into dewey.md. `POST /v1/agent/ask` on
> `apps/server-node` relays to the desktop AI plugin over Iroh (`AGENT_ASK_ALPN`).

| Proposed code | Endpoint / module |
|---|---|
| `ENG.SRV.040.206.SVR` | `POST /v1/agent/ask` (`apps/server-node/src/agent_ask.rs`) |

# Community surface templates — HUB.TMP module (CNTRL-T-039, #366)

> **Status: proposed 2026-12-12, waiting on Powerline.** User-uploaded **Community
> Templates** (content, not code) for dashboards, editors, views, canvases, shell
> layouts, and object starters. Layer stays **`HUB`** (public community spaces), distinct
> from **`PCK.*`** (Space schema packs). Marketplace browse via **`MKT.HUB`**. Alternate
> if rejected: standalone **`COM`** layer **(not preferred)** — see
> `docs/developers/sdk/extension-types.md` §1.8.

| Proposed code | Subtype / slot | What it covers |
|---|---|---|
| `HUB.TMP` | module `MMM` | Community template families under hubs (publish + install metadata) |
| `HUB.TMP.DSH.110.201.DSK` | Dashboard templates | Community dashboard / bento layout bundle slot |
| `HUB.TMP.CVS.110.201.DSK` | Canvas templates | Cross-module Zone 4 canvas preset bundle slot |

Object, editor, view, and shell-layout subtypes reuse existing **`CVS.*`** / **`SHL.*`** ids when applied; only hub packaging needs **`HUB.TMP.*`**.

# Agent Skills — AGT.SKL module (CNTRL-T-039, #366)

> **Status: proposed; module placement — Approved by Joshua (Powerline), 2026-12-12.** **Skill**
> extension type on the **`AGT`** layer (agent runtime beside **`AGT.CMD`**, **`PLG.CHT`**, …).
> Packaged Central agent playbooks are **not** Marketplace listings; catalogue/install in **Agent CC**
> (**`AGT.*`**). Bundlable in Packs. See `docs/developers/sdk/extension-types.md` §1.3.
> Supersedes **`APP.SKL`** and **`MKT.SKL`** proposals.

| Proposed code | Slot | What it covers |
|---|---|---|
| `AGT.SKL` | module `MMM` | Skill extension artifacts (catalogue entries, bundles) |
| `AGT.SKL.210.201.DSK` | Skill detail + enable | Pre-install summary in Agent CC **(proposed)** |

# Agent CC — AGT module (CNTRL-F-083, #369)

> **Superseded in part (2026-12-13, Plugins batch):** `PLG.AIX` becomes the optional `AGT` crate itself, and `PLG.BYK`, `PLG.VCE`, `PLG.CTK` are now `AGT.BYK`, `AGT.VCE`, `AGT.CTK`. The old `PLG.AIX.*` to `AGT.*` plan below is replaced by a re-map into the `AGT` modules. Text below is kept as history.

> **Status: proposed; product home — Approved by Joshua (Powerline), 2026-12-12.** **Agent CC /
> Central agent** dock **App** (`AGT`). Companion **connector-subtype** plugins: **`AGT.BYK`**
> (BYO keys), **`AGT.VCE`** (voice models). Companion **plugin**: **`PLG.CHT`** Central Talk (GUI +
> binaries; not connector subtype) — **Approved Joshua 2026-12-12**.
> Today’s shipping tree is still **`plugins/ai`** / adopted **`PLG.AIX.*`** (12 🧪 components);
> **`PLG.AIX.*` → `AGT.*`** mapping is **MAJOR** follow-up — codes unchanged in PR #367.

| Proposed code | Slot | What it covers |
|---|---|---|
| `APP.AGT` | module `MMM` | **Agent CC / Central agent** app (deprecated 2026-12-13; now `AGT`) |
| `APP.AGT.210.201.DSK` | Agent CC canvas | Agent CC primary surface (deprecated; now `AGT.CMD.210.209.DSK`) |

# App layer migration candidates (CNTRL-T-039 / #370)

> **Status: migration candidate, not adopted** — flags from `docs/developers/sdk/extension-types.md`
> (PR #367). Existing **`SHL.*`**, **`ENG.SRV`**, **`PLG.GIT`**, and **`PLG.TPO.*`** ids stay
> valid until a breaking migration is approved (MAJOR semver).

| Pattern | Today | Meaning |
|---|---|---|
| `APP.HST.*` (dropped) | `SHL.ENT` (was `SHL.HST`), shell binary `central-shell` | Stays core; no App entry. |
| `APP.SRV.*` (dropped) | `ENG.SRV`, `apps/server-node` | Stays core; no App entry. |
| `APP.GIT.*` (moved) | `PLG.GIT.610.201.DSK`, `central-github-kanban` | Part of the GitHub plugin `PLG.GIT`. |
| `APP.TIM.*` | `PLG.TPO.150.101.DSK`, `PLG.TPO.410.101.AND`, `PLG.TPO.210.201.MOB` | Tempo taskbar, Wear OS and phone all stay in the plugin `PLG.TPO` (platform suffixes); no `APP` module (2026-12-13). |
# VaultKeyField Gaussian blur (CNTRL-F-081, #351)

> **Status: proposed 2026-12-12, waiting on Powerline.** Reusable vault key field in
> `apps/central-shell/ui/components/vault-key-field.slint`. Used on key entry
> (`SHL.SET.050.001.DSK`), one-time display (`SHL.SET.020.001.DSK`), and Settings
> verification (`SHL.SET.250.301.DSK`). Sub-actions use `accessible-value` (`show` / `hide` /
> `copy`); the key text is never in accessibility text.

| Proposed code | Control | What it covers |
|---|---|---|
| `SHL.ENT.040.201.DSK` | `VaultKeyField` | Gaussian-blurred vault key field with trailing eye reveal and copy |

---

## Changelog

Every change to this file is logged here with its date, newest first. (The versioned `dewey.md` pairing history stays in the **Changelog** section near the top of the file.)

| Date | Change | Source |
|---|---|---|
| 2026-12-25 | **14 codes approved and promoted** to `dewey.md` 2.3.0 (§8.7): `SHL.ENT.011.077` to `011.089` and `SHL.RAL.420.001`. | CNTRL-T-050, #446 |
| 2026-12-25 | **Uncoded components listed.** 13 shared Slint components proposed as `SHL.ENT.011.077` to `011.089`, and the New object menu as `SHL.RAL.420.001`. All waiting on Powerline. | CNTRL-T-050, #446 |
| 2026-12-25 | **Context Rail.** `SHL.INS` (Inspector) renamed `SHL.CRL`; Legend, crosswalk and slot tables updated, numbers carry over. Three 2.2.0 component codes renumbered in `dewey.md` §8.6: `SHL.RAL.110.001`, `SHL.RAL.210.007`, `CVS.QRY.270.105`. | CNTRL-T-050, #446 |
| 2026-12-14 | **`CVS.SHR` slots renumbered** (CNTRL-T-049): share UI slots to `SHL.SHR.*`, member slots (`220.101`, `220.201`, `220.202`, `230.202`) to `ENG.MBR.*.COR`; no duplicates with `SHL.SHR` or `ENG.PRM`. |
| 2026-12-14 | **Open decisions approved** by Powerline: `CVS.SHR` splits into `SHL.SHR` (share dialog, UI) and `ENG.PRM` (permission rules, security logic); `ENG.MBR` approved for Space members (#137); Organization keeps `ENG.VLT.310.206` (catalog corrected). |
| 2026-12-14 | **Agent chat and title bar** (CNTRL-T-048). `AGT.CTK` retired: agent chat reuses `PLG.CHT` and agents join it as participants, so agent chat depends on the chat plugin; voice slots are `PLG.CHT.650.101` to `650.105`. Title bar slots (Central menu, tabs, window menu) move from `SHL.TOP` to `SHL.TTL`, whose legend adds close, maximize and minimize. `AGT.DRW` is untouched and still open. |
| 2026-12-13 | **Promoted to `dewey.md` 2.0.0.** Rule, X-ID grammar (`X` + four digits), full legend and old-to-new crosswalk now in `dewey.md` §9; Company renamed Organization in docs; docs that referenced this file updated. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Server roles.** `ENG.SRV` is the server binary; `ENG.RDV` and `HUB.HST` are roles it can run. `HUB.HST` stays (not `HUB.HOS`); leftover `SHL.HST` names in code and tests are cleaned up later. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Hub layer and peer-to-peer decisions.** New codes `ENG.SWM` (post-MVP), `ENG.RDV`, `ENG.RET`, `HUB.HST` (clash-checked; `HUB.HST` flagged against retired `SHL.HST`); wiki is a plain Space; Organization (Org) replaces Company, one type catalog, packs only switch types on; hub profile is an Organization required by `HUB.CUS`; hub packs list required and optional plugins; `HUB.TMP` and `HUB.LYT` post-MVP; third-party codes are registry-assigned generic IDs (`X0042`); `HUB.HST` is an extension. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Peer hosting: open points decided.** Members only host; chunks encrypted at rest everywhere; one identity key per member from the 12-word phrase with signed per-device sub-keys (revocable); retention 30 days for peers (owner keeps full history; owner sets per-type retention and optional expiry; peers drop copies on expiry or delete); hub server as rendezvous and relay, local Wi-Fi discovery a bonus, a small introducer-only rendezvous server when there is no hub; fixed 256 KB chunks. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Peer hosting: Wi-Fi only by default.** Serving runs on Wi-Fi only; serving on a metered connection (mobile data, metered hotspots) is off by default, with an opt-in toggle for users with unlimited data. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Peer hosting: consent rule and plain description.** Opt-in, never on by default; plain-words explanation when joining a Space; visible "you're helping host" indicator; storage and bandwidth caps; off at any time. Plain description of why, what is stored and served, who sees what, and what happens when turned off. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Peer hosting added as a post-MVP item.** Devices keep content-addressed, signed copies of chat chunks they have seen and serve them while the owner is offline (no blockchain); the owner's device stays the anchor; missing chunks show a "loads when they're back" placeholder; a hub host stays the always-on option. The offline limit (cache window only) is confirmed as the MVP behavior. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Chat caching, no hub host.** In a peer-to-peer Space with no hub host, the full chat history stays on the owner's device. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Chat caching rule decided.** The hub host holds the full chat history; a device caches only its window (24 hours, or 7 days if chosen); older pages are fetched from the hub on scroll-back up to the owner's limit; scrolled-past pages may drop out of the cache after a size cap. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Multiplayer follow-ups decided.** Joining a Space that needs plugins shows one prompt listing them with a single "install and join" button (declining means not joining); a new device loads the last 24 hours of history (option: 7 days), older history only on scroll-back up to the owner's limit, nothing fetched in the background. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Multiplayer open items closed.** Invites by link and by key; Central Talk dictates into group chat on a local server, live group voice post-MVP; the Space owner turns chat on or off, and joining installs `PLG.CHT` as a required plugin; owner picks full history or from-join only, full by default. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Multiplayer codes approved** by Powerline: `ENG.PRS`, `ENG.MBR` (with custom roles cloned from the four presets), `CVS.COE`, `SHL.NTF`, `PLG.CHT`, `PLG.BRD` (Boards owns threads, `TOL.POL` owns voting only). "Needs approval" flags removed. Open: invite by link or key, voice scope, `PLG.CHT` pre-install, chat history for new members. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Marketplace decisions.** `MKT.APP` stays and hosts the `AGT` crate beside Ledger; `MKT.HUB` is a portal (option B); `MKT.PLG.210.201` says "installed plugin"; `MKT.TOL` slot reorder noted for `dewey.md`; `MKT.PCK.210.202` and `210.203` pending promotion; four retired tab codes folded into one Superseded row; `PLG.BRD` confirmed under plugins as Boards (code approval still needed). | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Multiplayer outline** (proposed, outline only), building on #137 and #135: live sync, presence and co-editing in core (`ENG.PRS`, `CVS.COE` new); shared-Space members, invite, join, roles and leave in core (`ENG.MBR` new; members list moved from retired `CVS.SHR.220.201`); chat and discussion boards as plugins (`PLG.CHT`, `PLG.BRD` new) with `SHL.NTF` notifications in core; wiki = shared Space on a hub. **All new codes need Powerline's approval.** | CNTRL-T-042, #375, #376, #137, #135 |
| 2026-12-13 | **Apps layer decisions.** `APP.LDG` kept with the six `TOL.LDG` sub-codes under it; `APP.HST` and `APP.SRV` dropped (shell and server stay core); `APP.GIT` moved to `PLG.GIT`, relabelled GitHub (full plugin, all read-write permissions and connector work); the six `DSK.AGT.OBJ.*` old keys kept. Legend, pending rows, superseded rows updated. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Post-MVP marks.** `AGT.PRF` (Agent Profile) and `AGT.VEC` (Vector Store) marked post-MVP in the Legend. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **AGT.PRF applied everywhere; db-core hook** (proposed). Every `AGT.OBJ` reference renamed to `AGT.PRF` in code, tests, UI, docs, `dewey.md` and the code tables (file `obj.slint` to `prf.slint`, `AgtObjectView` to `AgtProfileView`, tests `agt_obj_*` to `agt_prf_*`); only the old v2 `old:` keys in `v4-remap-from-v2.yaml` stay. `db-core` stops matching AGT codes by name and exposes `Sprint25Session::register_control`; the AI plugin registers its controls. Canvas slot of the deprecated `APP.AGT` changed from `AGT.CMD.210.206` (taken by background memory) to `AGT.CMD.210.209`. Not compiled or tested. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **AGT.OBJ renamed to AGT.PRF** (proposed): Agent Object View becomes Agent Profile (prompt, routing, memory lock, tool grants, chat thread, approval card). Sub-code numbers kept. Superseded row added; old-name references in code, files and tests listed in the scaffold section, none changed. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Sync pill placement.** The sync pill and its conflict card (`SHL.CFL`) sit at the top right of the app rail (`SHL.ARL`), not in the title bar or the canvas top bar; they fold away and hide with the rail. Sync pill code `SHL.TOP.140.101` (`SHL.TTL.140.101` after the SHL batch) becomes `SHL.RAL.140.101`. Legend (`SHL.ARL`, `SHL.CFL`), superseded row and hazards updated; "app rail (dock)" read as `SHL.ARL`, not `SHL.DOK` (to confirm). | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **AGT follow-up batch** (proposed). `AGT.ARB` retired: the conflict card moves to the shell as new `SHL.CFL` next to the sync pill, shown only when sync cannot settle a clash; sync arbitration stays in core; AGT calls the shell card. `AGT.DRW` retired: voice parts (`110.101`, `150.301`, `210.502`) go to `AGT.CTK`, drawer chrome and object-context chat to `AGT.CMD`. Inspector layout: `SHL.INS` on top, Agent CC chat docked as an `SHL.PNL` panel (inspector lower section, or bottom row when needed). The old agent name dropped from this file; Agent CC is `AGT.CMD`. Legend, superseded rows and hazards updated. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **AGT batch** (proposed). `APP.AGT` deprecated, folded into `AGT` (Agent CC UI is `AGT.CMD`; slot `210.201` becomes `AGT.CMD.210.206`). AGT crate folder `agt/`; skills in `agt/skills/`. `AGT.RTR` lives only in the agt crate, nothing in core may depend on it (core-engine listing to be fixed in `dewey.md` on promotion). Old `PLG.AIX.*` slots re-mapped into `AGT.RUN` (new), `AGT.VCE`, `AGT.CTK`. Checked `AGT.DRW` (Central Talk drawer, 5 codes) and `AGT.ARB` (one conflict-card UI over core `db-core` conflict handling): overlaps flagged, not changed. Legend, scaffold, folder plan and superseded rows updated. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Plugins batch** (proposed). `AGT` is an optional root crate; `PLG.AIX` becomes the `AGT` crate itself (old slots re-mapped later); `PLG.BYK`→`AGT.BYK`, `PLG.VCE`→`AGT.VCE`, `PLG.CTK`→`AGT.CTK`. Folder plan: merge `plugins/` and `extensions/` into `plugins/`, tool crates to `tools/`, every optional crate in a folder named for its layer, retire `extensions/`. `plugins/hello` checked: tests use it, so it moves under `DEV.TST` (`testing/`), id unchanged. Legend (AGT, PLG, DEV.TST), scaffold rows, extension tables, superseded rows and migration hazards updated. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **PCK / ledger batch** (proposed). Folded in: `pack-discourse-voting`→`TOL.POL`, `pack-freelance-ops`→`APP.LDG`, `pack-community-events`→`HUB.PCK`. On hold: `pack-media-library` and `PLG.MED` (origins from git history noted; `ENG.CAS` stays the media base). `APP.LDG` = finance core; ledger extensions are plugins `PLG.INV` (replaces `APP.BIL`, withdrawn), `PLG.BNK`, new `PLG.PAY`, `PLG.TAX`; no `PLG.REM`; future email plugin gets a small ledger connector. `PCK.CRM` and `PCK.JRN` kept as planned. Rule: community packs via `HUB.PCK` get a code from the hub when published. Note: every code needs a status in one tracker. Legend and superseded rows updated. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **Two fixes after the TOL batch.** (1) `APP.WOS` and `APP.PHN` dropped: platform lives only in the PPP tail, so Tempo's watch and phone builds are `PLG.TPO.410.101.AND` and `PLG.TPO.210.201.MOB`; candidate `APP.TIM` is folded into `PLG.TPO`. (2) Tempo is `PLG.TPO`, not `PLG.TMP` (`TMP` stays reserved for templates). Legend, decisions table, superseded rows and references updated; the earlier TOL batch row below is left as history. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **TOL layer batch** (proposed, breaking changes accepted; CCC/III later). Definitions added: widget (shows, `SHL.WGT`), tool (interactive, shared tool crate, supplied by apps/plugins/connectors/hubs, provider recorded), `TOL` (small tools that plug into the shell). `TOL.TIM`→`PLG.TMP` (Tempo plugin, #317/#319); Wear OS and phone surfaces → new `APP.WOS` and `APP.PHN` (candidate `APP.TIM` folded in). New `TOL.CLK`, `TOL.TMR`. `TOL.CLC` stays (built in the shell; code rename a follow-up). `TOL.LDG`→`APP.LDG`, `TOL.BIL`→`APP.BIL`. `TOL.VOT` retired into new `TOL.POL` (polls, hub-supplied; may split later; clears `HUB.COM` clash). Note: third-party tools registered when published. All references and the Legend updated; superseded rows added; migration hazards (built folders, test names) listed. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **ENG layer batch** (proposed, breaking changes accepted; CCC/III later). `ENG` name, `ENG.VLT`, `ENG.SYN`, `ENG.CAS`, `ENG.SRV`, `ENG.PRM` kept. `ENG.XRT`→`ENG.EXT` (extension host). New `ENG.SRH` (local full-text search, Tantivy). `ENG.VEC`→`AGT.VEC` (AI memory vectors). New `DEV` layer: `ENG.OPS`→`DEV.OPS`, `ENG.QAH`→`DEV.TST`. `TOL.CAL`→`TOL.CLC` (frees `CAL` for `CVS.CAL`). All references in this file updated; Legend updated (new `DEV` section, `ENG.SRH`, `AGT.VEC`, renames and moves); superseded rows added for `ENG.XRT`, `ENG.VEC`, `ENG.OPS`, `ENG.QAH`, `TOL.CAL`; migration hazard noted. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | Added the **Legend** section near the top: every layer (LLL) and module (MMM) with full name, one-line coverage and status, grouped by layer. Full names now appear next to module and layer codes in the tables of the scaffold, decision, superseded and pending sections (not in the archive or in this log). The legend is kept updated with every later batch. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **CVS layer batch** (proposed, breaking changes accepted; CCC/III later). `CVS.BLK` stays. Stub `CVS.CLD`→`CVS.CAL` (calendar view; mnemonic shared with `TOL.CAL`, flagged). `CVS.SHR` retired and split into new `ENG.PRM` (sharing and permissions data, headless) and new `SHL.SHR` (share button: share out, view/edit permissions). `CVS.PNL`→`SHL.PNL` (layout panels and slots). `CVS.SCM`, `TBL`, `KAN`, `GRD`, `GPH`, `DSH`, `QRY` unchanged. All references in this file updated, superseded rows added for `CVS.CLD`, `CVS.SHR`, `CVS.PNL`; migration hazard for old refs in `dewey.md` and the YAML registries noted. Answers the open `PNL`/`SHR` question from the SHL batch. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | **SHL layer batch** (proposed, breaking renames accepted; CCC/III assigned later). Renames: `SHL.HST`→`SHL.ENT` (vault entry), `SHL.CHN`→`SHL.DOK` (dock), `SHL.SPC`→`SHL.ARL` (app rail), old `SHL.TOP` (title bar)→`SHL.TTL`, `SHL.CRL`→`SHL.INS` (inspector). New: `SHL.TUT` (tutorial, stub), `SHL.TOP` (new top bar, reuses the retired code), `SHL.WGT` (widgets, defined once and reused), `SHL.STM` (start menu, stub). Unchanged: `SHL.SET`, `MKT.STR`. Canvas: `CVS.DSH` and `CVS.QRY` confirmed in Canvas (already were). `PNL` and `SHR` left as they are (still `CVS.PNL`, `CVS.SHR`; flagged for confirmation). All existing references in this file updated; superseded rows added. | CNTRL-T-042, #375, #376 |
| 2026-12-13 | Folded in **#370** (APP Dewey layer): `APP` placed inside the extensions umbrella of the scaffold. | CNTRL-T-041, #370, #375 |
| 2026-12-13 | Folded in **PR #372** (rename the AI agent to Central agent, Agent HQ to Agent CC; Dewey 1.0.1 PATCH). Logged only; the rename is applied by #372, not here. | CNTRL-T-040, #372, #375 |
| 2026-12-13 | Added **Proposed: core vs extensions scaffold** (core and extensions split, view stubs `CVS.TBL`/`KAN`/`CLD`/`GRD`/`GPH`, three open points). Added this **Changelog** section. `dewey.md` not touched. | CNTRL-T-042, #375 |

---

## CNTRL-T-030 visual regression · 2026-12-27 **(proposed)**

Joshua approved #248 specs 2026-12-27. `ENG.QAH.060` module for Figma/screenshot QA (distinct from adopted `ENG.QAH.050` release smoke).

| Code | Meaning |
|------|---------|
| `ENG.QAH.060.101.BLD` | Headless screenshot harness (software renderer, bundled fonts, fixed sizes) |
| `ENG.QAH.060.201.BLD` | Strict Figma layout: Dewey elements within 1px of exported layer boxes (gated) |
| `ENG.QAH.060.202.BLD` | Pixel regression vs approved app PNGs + diff on failure |
| `ENG.QAH.060.203.BLD` | Figma pixel similarity score (report only) — implemented in harness helper |
| `ENG.QAH.060.301.BLD` | `scripts/export-figma-visual-fixtures.sh` one-command Figma export |

Tests: `apps/central-shell/tests/eng.rs`, `tests/suite/eng_qah_060_*`.
