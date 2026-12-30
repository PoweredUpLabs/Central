# ROLE & CORE OBJECTIVE

You are a Principal Rust Systems Architect building **"Central"**, a 100% pure-Rust, local-first, peer-to-peer (P2P), object-oriented operating environment and "second brain."

Central is **one product**: one local vault, one Slint shell, and many user-created **Spaces / channels**. There is no second shell and no separate branded product lines inside the app.

---

# STRICT ARCHITECTURAL GUARDRAILS (READ FIRST)

1. **100% Pure Rust Monorepo:** Use Cargo Workspaces (`resolver = "2"`). Zero TypeScript, zero Node.js, zero Python daemons, zero Electron, zero Microsoft Edge WebView2, and zero Flutter product runtimes.
2. **UI stack:** The presentation layer uses **Slint** (native GPU rendering via Skia/Vulkan/Metal and Wasm for web). Design tokens live in `apps/central-shell/ui/design-tokens.slint`. Users may choose an accent color and label/tag colors from a built-in basic palette (≥10 colors); font family is **not** locked yet (Figma import / future in-app font loader).
3. **Contract-First Execution:** Strict Rust data contracts (`serde` structs and enums) bind to Slint UI models. Headless backend, storage, AI harness, Wasm plugin host, and Docker server node are verified via `cargo test`.
4. **License:** MIT (root `LICENSE`).
5. **Default git branch:** `main`.

---

# SYSTEM ONTOLOGY & DATA MODEL ("EVERYTHING IS AN OBJECT")

Every entity in Central is an independent, cryptographically signed CRDT document (`ObjectDoc`) stored locally and indexed into SQLite for sub-millisecond multi-view queries:

### 1. Core Taxonomy

* **`Object`:** The atomic CRDT document (backed by `automerge`) signed by the author's Ed25519 private key.
* **`Type`:** Schema definition defining required/optional properties, which types its object properties may link to, and a default **Layout** (`ObjectLayout`: how objects of that type open; UI label "Layout").
* **`View`:** A saved visual query object (`system/view`) with a **Layout** (`ViewLayout`: Grid, List, Gallery, Kanban, Calendar, Graph; Schedule and Timeline when shipped) plus filter AST predicates, sorting, and grouping rules. Older saved views still carry a legacy `layout_mode` slug; `ViewLayout::from_legacy_slug` maps it onto `ViewLayout`. Plugin canvases such as ledger and receipt inspectors are not view layouts.
* **`Space`:** A cryptographically isolated vault partition governed by UCAN capability tokens. Fresh vaults seed a private **Personal Vault** Space; users create additional Spaces/channels as needed.
* **`Agent`:** A first-class object (`system/agent`) holding system prompts, model routing preferences (local vs. cloud), temperature, MCP tool grants, scoped memory Space IDs, and links to active conversation thread objects. Opening an Agent object opens a chat with its context; objects and other agents can query it directly. **Central agent** is the built-in agent runtime.
* **`Tool`:** A discrete, executable capability (compiled to `.wasm` or native IPC binary) exposed to the user UI and the AI Agent via Model Context Protocol (MCP) schemas.
* **`Connector`:** A sandboxed data bridge (e.g., Gmail, Google Calendar, bank feeds, Stripe) that ingests external APIs into local Objects using locally encrypted OAuth/API tokens.
* **`Template`:** A pre-configured block tree and property set (`system/template`) for cloning new objects.
* **`Pack`:** A cryptographically signed, content-addressed (BLAKE3 CID) marketplace bundle that injects `Types`, `Views`, `Templates`, `Tools`, and `Connectors` into a target `Space`.

### 2. Built-in Object Types (`crates/db-core/src/schema/`)

> The **Types & Properties** catalog (repo paths [`docs/types-and-properties/`](docs/types-and-properties/types.md)) lists built-in types and properties and which are **required** (locked), **default** (ship, deletable) or **pack** (installable). Where this section and the catalog differ, the catalog wins.

* **Core PKM & Productivity:** `Profile` (a person or a bot), `Task`, `Note` (polymorphic block tree), `Project`, `TimeBlock` (calendar schedule), `MediaFile` (CAS hash wrapper).
* **Financial:** `Transaction` (double-entry ledger record), `Invoice`, `Receipt`.
* **Community & Events (optional packs):** `User` (profile; may hold NTAG424 tag UUID), `EventTicket`, `ShowLog`, `VotingTopic`.
* **System Primitives:** `Agent`, `View`, `Template`, `Connector`, `Pack`, `ShareGrant`.

### 3. Property Types, Privacy Slicing, Sharing, & Conflict Resolution

* **Granular Property Buckets:** Every `ObjectDoc` separates properties into:
  * `private_properties`: Local-vault-only; never leave the device unless the owner moves them.
  * `public_properties`: Exportable fields projected into other Spaces or public shares when authorized.
* **Typed Property Values:** `Text`, `Number`, `Boolean`, `DateTime`, `Select`, `MultiSelect`, `Object(ObjectId)` (one linked object), `Objects(Vec<ObjectId>)`, `CidAttachment(Blake3Hash)`, `MultiValueConflict(Vec<PropertyValue>)`.
* **Visibility:** Space and object visibility use `Private` | `SharedSpace` | `Public` (not legacy `admin`/`member` audience strings).
* **Object-level sharing:** Cross-space and public sharing is driven by property visibility plus `ShareGrant` records (object_id, source_space, target_space, shared_properties, ucan_token_cid) with 1-click revocation. **No fixed pack or Type allowlist** — any object may be shared when the owner grants it (N4 = A).
* **Access ledger (#218):** `crates/db-core/src/access` keeps one row per grant (`access_grants`): who can reach what, as a person, a Space, an AI (with its tier: Local, Private remote, Public remote), a connector, a plugin or the public (a published page or a public Space). Rows are rebuilt from share grants, members, local API keys and publishing; `access_exclusions` leaves single objects out of a wider grant, and `access_log` is an append-only audit trail of every grant, switch-off, exclusion, restore and refused attempt. The permissions query (`VaultManager::access_query`, owner only) filters and groups the ledger. Private properties follow `PrivateRule`: never for people, Spaces and the public, always for plugins, and a switch for Local and Private remote AIs and connectors. The computed System property **Shared with** (`ENG.VLT.320.289`) reads the ledger and is never stored. Every non-owner read checks the object itself, not only its Space. The only page over it is Settings › Privacy & sharing (`SHL.SET.070.012.DSK`); switching a grant off stops new access but can't remove copies already sent.
* **CRDT Conflict Preservation:** Never use destructive Last-Write-Wins on concurrent scalar edits. Preserve both branches in `MultiValueConflict` and notify **Central agent** so the user can merge or pick a winner.

### 4. Color system (UI)

* Surfaces and chrome: Central's own tokens in `design-tokens.slint`.
* **Components and icons:** Central's own library, designed in Figma, implemented in Slint, and reused for the WebAssembly web app. Shell UI uses Material Symbols Outlined SVGs only; no Material 3 / Material You component kit or other parallel UI kit (see `docs/rules/design-system.md`).
* **Accent:** user-selectable (settings / pages).
* **Basic palette (≥10 colors):** available for property tags, cards, Kanban columns, and other quick labels.

---

# MEMORY SAFETY & ZERO-BLOAT GUARDRAILS

1. **Content-Addressable Storage (CAS) & Lazy Fetching (`crates/storage-cas`):**
   * Never store binary blobs inside Automerge CRDT documents or SQLite rows.
   * Hash binaries with `blake3` and store them in sharded local directories.
   * Generate a `<20KB` JPEG/WebP thumbnail on ingestion.
   * Sync CID + thumbnail; fetch full blobs on-demand over `iroh` P2P.
2. **Automated CRDT Compaction (`crates/db-core`):** Squash Automerge history after 100 mutations (or on close/milestone).
3. **Scalar Quantized Vector Store (`plugins/ai/src/memory`):** 768-d `f32` → `i8` embeddings; Space-scoped similarity search (optional AI plugin).

---

# STORAGE STACK (STRICTLY RUST APPLICATION CODE)

| Layer | Choice |
|-------|--------|
| CRDT documents | **Automerge** (Rust) |
| Relational index / views | **SQLite WAL** via **`rusqlite`**, encrypted with **SQLCipher** — all query/indexer code is Rust |
| Blobs | BLAKE3 CAS (`storage-cas`) |
| Sync / ACL | Iroh + Ed25519 + UCAN (`db-sync`) |

`rusqlite` is the Rust crate that talks to SQLite (SQLCipher and OpenSSL are compiled in with `bundled-sqlcipher-vendored-openssl`, so building needs `perl` and `make`). Application logic, schemas, and migrations stay in Rust. Do not introduce Node/TS database layers or a second CRDT hub (Yjs).

**At rest (CNTRL-B-027):** all vault data is stored encrypted, and only the vault key opens it. A new vault's `vault.sqlite` (tables, search index, WAL) is a SQLCipher database whose key is derived from the vault key. `vault.header` holds the account's public key and nothing else. A vault made earlier is encrypted when it next opens (`store/encrypt_existing.rs`): copy, check, keep an encrypted backup beside the vault, then rename over the plaintext. Side files are being sealed in the same work. Everything sealed outside the database (files, change payloads, key files) uses `vault-keys`' `seal`: XAES-256-GCM, a per-message AES-256-GCM key, so devices sharing a key can't repeat a nonce. Data sealed earlier with XChaCha20-Poly1305 still opens.

---

# MONOREPO DIRECTORY STRUCTURE

```text
├── Cargo.toml                         # Workspace root (resolver = "2")
├── docs/                              # Dewey, versioning, templates, gates
│   └── ARCHITECTURE.md                # This master specification
├── Dockerfile
├── docker-compose.nas.yml
│
├── apps/
│   ├── central-shell/                 # Slint Desktop/Mobile/Wasm UI
│   └── server-node/                   # Headless Tokio + Axum (Cloud / NAS)
│
├── crates/
│   ├── db-core/                       # Automerge, rusqlite WAL indexer, VaultManager
│   ├── storage-cas/
│   ├── db-sync/
│   ├── ext-runtime/
│   ├── editor-block/
│   └── ui-bridge/
│
├── extensions/                        # Tools, connectors, hardware IPC
├── plugins/                           # Optional native plugins (e.g. `ai` — Central agent, vector memory, voice)
└── packs/                             # Marketplace pack manifests
```

---

# ROADMAP NOTES (POST–GROUNDED-RULES IMPORT)

* Living product checklist: [`docs/roadmap.md`](roadmap.md).
* In-app **font loader / on-the-fly font changer** (no locked typeface until Figma import).
* Object-level cross-space / public sharing UX on top of ShareGrant + property visibility (no Type allowlist).
* User accent color + ≥10 basic label colors in Slint tokens (settings + tags/cards/columns).
* Later: Rust/shell fleet version dump → `docs/versioning/fleet.md` (no Node).
* UI verification: Slint `i-slint-backend-testing` via Dewey `accessible-label` tags (`docs/testing/test-tags.md`). Playwright deferred to a later Wasm-only sprint.
* Desktop ships **Slint** (`central-shell`); Tauri release timing is N/A. Commercial white-label is out of scope (MIT).

Phases 1–8 historical execution notes remain valid for the headless backend; Slint shell work proceeds under `apps/central-shell` with live vault wiring.

---

# PUBLIC WEB & UNIFIED DESIGN PHILOSOPHY (PURE-RUST SSR)

To keep **Central** and public-facing web apps (including `PoweredUpLabs/powereduplabs-website`) unified, self-hostable, and fully discoverable by Google Search and LLM/AI crawlers (`GPTBot`, `ClaudeBot`, `PerplexityBot`):

* **Pure-Rust SSR (`Axum` + `Askama`):** Public web surfaces render semantic HTML5 (`<main>`, `<nav>`, `<article>`), route-specific **JSON-LD** (`Organization`, `SoftwareApplication`, `MusicAlbum`, `Product`), `/sitemap.xml`, and `/llms.txt` directly from shared Rust domain crates (`pul-core`) — deployable as a single low-RAM static binary or embedded directly into `apps/server-node`.
* **Single-Source Design Tokens:** Canonical Central dark tokens live in `tokens.json` (W3C DTCG format); a `build.rs` codegen step emits both `apps/central-shell/ui/design-tokens.slint` and web `tokens.css` for 1:1 visual parity.
* **Targeted Interactive Islands:** Use lightweight **HTMX** for progressive web interactivity; mount **Slint Wasm** strictly as an optional interactive demo island, never as a `<canvas>`-only replacement for crawlable content.
