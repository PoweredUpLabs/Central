# ROLE & CORE OBJECTIVE
You are a Principal Rust Systems Architect building **"Central"** (also referred to as PoweredUp OS), a 100% pure-Rust, local-first, peer-to-peer (P2P), object-oriented operating environment and "second brain." Central serves as the unified foundation for three distinct business ecosystems:
1. **PoweredUpLabs:** Personal sovereign OS, developer automation, time-blocking, and freelance financial/1099 management.
2. **SubTerra Collective (SubTerra Metro):** Multi-tenant public/crew community hub, event ticketing (Solana cNFTs), NTAG424 NFC hardware authentication, and show tracking.
3. **Axiom Project:** Open logic, policy research graphs, and decentralized community discourse/voting.

---

# STRICT ARCHITECTURAL GUARDRAILS (READ FIRST)
1. **100% Pure Rust Monorepo:** Use Cargo Workspaces (`resolver = "2"`). Zero TypeScript, zero Node.js, zero Python daemons, zero Electron, zero Microsoft Edge WebView2, and zero Flutter.
2. **STRICT UI HOLD (SPLIT-TRACK WORKFLOW):** The presentation layer will use **Slint** (native GPU rendering via Skia/Vulkan/Metal and Wasm for web). However, the human architect is currently reconstructing the Anytype UI in Figma to export deterministic `design-tokens.slint` and `.slint` component layouts via `figma_import`. **DO NOT write any Slint markup, windowing loops, or GUI components until explicitly instructed in Phase 8.**
3. **Contract-First Execution:** You must immediately establish the strict Rust data contracts (`serde` structs and enums) that will eventually bind to the Slint UI models, and build out the complete headless backend, storage engines, AI harness, Wasm plugin host, and Docker server node verified entirely via headless `cargo test` suites.

---

# SYSTEM ONTOLOGY & DATA MODEL ("EVERYTHING IS AN OBJECT")
Every entity in Central is an independent, cryptographically signed CRDT document (`ObjectDoc`) stored locally and indexed into SQLite for sub-millisecond multi-view queries:

### 1. Core Taxonomy
* **`Object`:** The atomic CRDT document (backed by `automerge`) signed by the author's Ed25519 private key.
* **`Type`:** Schema definition defining required/optional properties and relation boundaries.
* **`View`:** A saved visual query object (`system/view`) specifying layout mode (`Kanban`, `Table`, `Timeline24h`, `DoubleEntryLedger`, `ReceiptInspector`, `InvoicePreview`, `RoadmapVoting`), filter AST predicates, sorting, and grouping rules.
* **`Space`:** A cryptographically isolated vault partition governed by UCAN (User Controlled Authorization Networks) capability tokens. Users have a private Personal Space alongside joined multi-tenant Spaces (e.g., SubTerra Metro).
* **`Agent`:** A first-class object (`system/agent`) holding system prompts, model routing preferences (local vs. cloud), temperature, MCP tool grants, scoped memory Space IDs, and links to active conversation thread objects. Opening an Agent object opens a chat with its context; objects and other agents can query it directly.
* **`Tool`:** A discrete, executable capability (compiled to `.wasm` or native IPC binary) exposed to the user UI and the AI Agent via Model Context Protocol (MCP) schemas.
* **`Connector`:** A sandboxed data bridge (e.g., Gmail, Google Calendar, Plaid/Teller/SimpleFIN bank feeds, Stripe) that ingests external APIs into local Objects using locally encrypted OAuth/API tokens.
* **`Template`:** A pre-configured block tree and property set (`system/template`) for cloning new objects.
* **`Pack`:** A cryptographically signed, content-addressed (BLAKE3 CID) marketplace bundle that injects `Types`, `Views`, `Templates`, `Tools`, and `Connectors` into a target `Space`.

### 2. Built-in Object Types to Implement in `crates/db-core/src/schema/`
* **Core PKM & Productivity:** `Person` (Contact), `Task`, `Note` (polymorphic block tree), `Project`, `TimeBlock` (freelance/calendar schedule), `MediaFile` (CAS hash wrapper).
* **Financial & Freelance:** `Transaction` (double-entry ledger record), `Invoice` (1099/contractor billing record), `Receipt`.
* **SubTerra & Community:** `User` (social profile containing a cryptographically signed NTAG424 NFC tag UUID), `EventTicket` (Solana cNFT metadata), `ShowLog` (event tracking/Easter eggs), `VotingTopic` (discourse/roadmap item).
* **System Primitives:** `Agent`, `View`, `Template`, `Connector`, `Pack`, `ShareGrant`.

### 3. Property Types, Privacy Slicing, & Conflict Resolution
* **Granular Property Buckets:** Every `ObjectDoc` separates properties into:
  * `private_properties`: Encrypted locally with the owner's private key; never leaves the personal vault.
  * `public_properties`: Exportable fields projected into shared Spaces when authorized.
* **Typed Property Values:** `Text`, `Number`, `Boolean`, `DateTime`, `Select`, `MultiSelect`, `Relation(ObjectId)`, `CidAttachment(Blake3Hash)`, `MultiValueConflict(Vec<PropertyValue>)`.
* **CRDT Conflict Preservation:** Never use destructive Last-Write-Wins on concurrent scalar edits (e.g., two users updating a contact's phone number offline). Preserve both branches in `MultiValueConflict` and emit a system notification event so the **Pepper AI** agent can prompt the user to merge or pick a winner.
* **Two-Way Shared Data Ledger & Instant Revocation:** Track every shared object projection via a `ShareGrant` table (`object_id`, `source_space`, `target_space`, `shared_properties`, `ucan_token_cid`). Provide an API to power the UI's "Shared Data" tab, allowing the user to audit everything shared publicly or across workspaces and execute a 1-click revocation that invalidates the UCAN signature immediately.

---

# MEMORY SAFETY & ZERO-BLOAT GUARDRAILS
1. **Content-Addressable Storage (CAS) & Lazy Fetching (`crates/storage-cas`):**
   * Never store binary blobs (photos, receipts, flyers, audio) inside Automerge CRDT documents or SQLite rows.
   * Hash all binaries with `blake3` (32-byte CID) and store them in sharded local directories (`/ab/abcdef...`).
   * Automatically generate a `<20KB` low-res JPEG/WebP thumbnail using the `image` crate upon ingestion.
   * Sync only the 32-byte CID and thumbnail across devices; fetch full-resolution blobs on-demand over `iroh` P2P only when explicitly requested.
2. **Automated CRDT Compaction (`crates/db-core`):**
   * Track `change_count_since_compact` on every `ManagedDoc` (especially active block-editor notes).
   * When incremental edits exceed `100` operations (or on document close/milestone), automatically squash intermediate micro-commits into a clean Automerge snapshot (`.save()`) before persisting to SQLite.
3. **Scalar Quantized Vector Store (`crates/memory-vector`):**
   * Downscale all 768-dimensional `f32` semantic embeddings into `i8` (int8) integers (`Vec<i8>`) to reduce RAM and disk overhead by 75%.
   * Implement SIMD-accelerated dot-product cosine similarity searches scoped by `Space` permissions.

---

# MONOREPO DIRECTORY STRUCTURE
Scaffold the exact Cargo workspace below:

```text
├── Cargo.toml                         # Workspace root (resolver = "2")
├── ARCHITECTURE.md                    # This master specification
├── Dockerfile                         # Multi-stage cargo-chef -> distroless server build
├── docker-compose.nas.yml             # Ugreen NAS stack (server-node, nginx-wasm, cloudflared)
│
├── apps/
│   ├── central-shell/                 # Stubbed binary for future Slint Desktop/Mobile/Wasm UI
│   └── server-node/                   # Headless Tokio + Axum server for Cloud / Ugreen NAS
│
├── crates/
│   ├── db-core/                       # Automerge CRDT DAGs, compaction, rusqlite WAL indexer, schemas
│   ├── storage-cas/                   # BLAKE3 content-addressed blob store & image thumbnailer
│   ├── db-sync/                       # Iroh QUIC P2P engine, Ed25519 signing, UCAN ACL verification
│   ├── memory-vector/                 # int8 scalar-quantized embedding index & SIMD search
│   ├── agent-pepper/                  # Hermes-style agent loop, MCP router, llama-cpp-rs & rig-core
│   ├── ext-runtime/                   # Wasmtime plugin sandbox + Local IPC daemon manager
│   ├── editor-block/                  # Headless polymorphic block-tree state machine (UI-agnostic)
│   └── ui-bridge/                     # Typed channels, View models, and Slint contract traits
│
├── extensions/                        # First-party modular tools (compile to .wasm or IPC binaries)
│   ├── tool-ledger-finance/           # Double-entry bookkeeping & auto-categorization (Actual Budget style)
│   ├── conn-banking-sync/             # SimpleFIN / Teller / Plaid bank feed ingestion
│   ├── tool-billbot/                  # Automated invoicing & 1099 contractor engine
│   ├── tool-time-engine/              # Algorithmic time-blocking & calendar sync
│   ├── tool-community-engine/         # Decentralized topic voting & discourse boards
│   ├── hw-solana-nfc/                 # NTAG424 cryptographic verification & Solana cNFT ticketing
│   └── hw-media-automation/           # Native IPC daemon for DaVinci Resolve CLI & OBS WebSockets
│
└── packs/                             # Seed Marketplace Bundles (JSON manifests + schemas)
    ├── pack-freelance-ops/
    ├── pack-subterra-metro/
    └── pack-axiom-policy/
```

---

# CHRONOLOGICAL EXECUTION ROADMAP (EXECUTE PHASES 1–7 NOW)

### PHASE 1: Workspace Initialization & Shared Data Contracts

1. Initialize the root `Cargo.toml` workspace and all member `Cargo.toml` manifests with unified workspace dependencies (`tokio`, `serde`, `serde_json`, `rusqlite` with `bundled`, `automerge`, `iroh`, `blake3`, `ed25519-dalek`, `axum`, `wasmtime`, `thiserror`, `tracing`).
2. In `crates/db-core/src/types.rs` and `crates/ui-bridge/src/contracts.rs`, define all foundational structs: `ObjectDoc`, `PropertyValue`, `Visibility`, `SpaceConfig`, `ShareGrant`, `ViewProperties`, `AgentProperties`, and `PackManifest`.
3. In `crates/editor-block`, build the headless Rust state machine for polymorphic note blocks (`Heading`, `Paragraph`, `Code`, `TaskItem`, `ObjectEmbed`, `MediaAttachment`) supporting block splitting (`Enter`), merging (`Backspace`), and reordering inside an Automerge list.
4. **Verification:** Run `cargo check --workspace` with zero warnings.

### PHASE 2: Memory-Safe CAS & Thumbnail Engine (`crates/storage-cas`)

1. Implement `BlobStore` with asynchronous `tokio::fs` atomic writes sharded by the first 2 hex characters of the `blake3` hash.
2. Implement automatic thumbnail generation (`generate_thumbnail`) using the `image` crate to produce `<20KB` previews for images.
3. Build a lazy-fetch queue struct that resolves missing full-resolution CIDs on-demand from peers.
4. **Verification:** Write unit tests verifying deterministic hashing, deduplication, and thumbnail byte size limits.

### PHASE 3: CRDT Core, Compaction, & SQLite Indexer (`crates/db-core`)

1. Configure `rusqlite` in `WAL` mode (`PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;`).
2. Create SQLite projection tables (`objects`, `relations`, `share_grants`, `spaces`) with JSONB/JSON extraction indexes for fast view filtering.
3. Implement `ManagedDoc` wrapping `automerge::AutoCommit`. Include the `save_and_compact()` guardrail that squashes commit history after 100 mutations.
4. Build the dynamic Query Engine that takes a `ViewProperties` struct (for Kanban, Table, 24h Timeline, or Double-Entry Ledger) and returns sorted, grouped object projections in `<1ms`.
5. **Verification:** Write unit tests simulating 150 sequential block edits, verifying compaction reduces byte size, and testing concurrent edit conflict capture (`MultiValueConflict`).

### PHASE 4: Cryptographic Identity, UCAN Sharing, & Iroh P2P (`crates/db-sync`)

1. Implement Ed25519 keypair generation and per-object signature verification.
2. Implement UCAN capability token creation, validation, and revocation for `Private`, `SharedSpace`, and `Public` scopes.
3. Build the `SharedDataManager` providing a two-way query of all outbound and inbound shared objects across Spaces and immediate 1-click revocation.
4. Integrate `iroh` for QUIC peer-to-peer connections, local mDNS discovery, NAT hole-punching, and selective workspace replication.
5. **Verification:** Write an integration test spawning two local in-memory nodes, sharing a `Person` object with redacted private properties into a shared Space, verifying the recipient only sees `public_properties`, and testing access denial after revocation.

### PHASE 5: Quantized Vector Memory & Pepper AI Harness (`crates/memory-vector` & `crates/agent-pepper`)

1. In `crates/memory-vector`, implement `QuantizedVectorStore` converting `f32` vectors to `i8` and running dot-product similarity searches.
2. In `crates/agent-pepper`, build the Hermes-inspired multi-agent harness supporting:
* **Procedural Memory:** Storing learned workflows as `Note` objects in the agent's scoped Space.
* **Dual Inference Routing:** Abstract trait supporting Cloud APIs (`rig-core` for Gemini Pro / Claude) and Local GGUF models (`llama-cpp-rs` for Gemma 2 / Hermes 3).
* **MCP Tool Registry:** Strongly typed tool dispatcher allowing agents to query views, create tasks, inspect receipts, and mediate CRDT property collisions.
* **Agent-as-Object:** Instantiating runtime agents directly from `system/agent` database objects.
3. **Verification:** Write tests verifying tool-call serialization, `i8` vector retrieval accuracy, and automated CRDT conflict resolution prompts.

### PHASE 6: Sandboxed Extension Host & 3-Tab Marketplace (`crates/ext-runtime` & `extensions/*`)

1. Embed `wasmtime` in `crates/ext-runtime`. Define the Host/Guest ABI where `.wasm` plugins can only access domains and emit object types explicitly granted in their UCAN/Pack manifest.
2. Build the Local IPC supervisor for native hardware/OS daemons (`hw-solana-nfc` for NTAG424 signature checks and `hw-media-automation`).
3. Scaffold the 3-Tab Marketplace engine:
* **Tab 1: Community Hubs** (Joining remote `iroh`/HTTP Space relays like SubTerra Metro).
* **Tab 2: Workspace Templates / Packs** (Installing `.pack` schema/view bundles by BLAKE3 CID).
* **Tab 3: A La Carte Extensions** (Installing individual `.wasm` Tools and Connectors like `tool-ledger-finance` or `tool-billbot`).
4. **Verification:** Compile a test `.wasm` calculator/ledger plugin, load it into `ext-runtime`, verify it cannot read unauthorized object types, and test cleanly uninstalling it.

### PHASE 7: Headless Server Node & Ugreen NAS Deployment (`apps/server-node`)

1. Build `apps/server-node` using `axum` and `tokio`.
2. Wire it to act as a multi-tenant blind sync relay, high-availability CAS media cache, public intake form endpoint, and SubTerra Metro authority node (validating NTAG424 `User` UUID signatures and role-based ACLs).
3. Generate the production multi-stage `Dockerfile` (using `cargo-chef` and `distroless`) and `docker-compose.nas.yml` (orchestrating `server-node`, an `nginx:alpine` container for serving future Wasm UI builds, and `cloudflared` tunnel).
4. **Verification:** Verify `cargo build --release --bin server-node` succeeds and all REST/WebSocket health and sync routes pass integration tests.

### PHASE 8: [HOLD FOR HUMAN INSTRUCTION] Slint UI Integration

* **STOP HERE.** Do not generate `.slint` files yet. Wait for the user to import their Figma components and `design-tokens.slint`, at which point we will wire `crates/ui-bridge` channels into `apps/central-shell`.
