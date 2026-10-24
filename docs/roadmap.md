# Central product roadmap

Living checklist for **Central** (one vault, one Slint shell, many Spaces / channels).
Items below are planned work — mark them done as they land. Font family stays unlocked until Figma UI MCP; an in-app font loader belongs under Shell → Settings when we schedule it.

## 1. Shell

### 1.1 Settings

- [ ] User accent color picker (settings / pages → `color-accent-primary`)
- [ ] Label / tag color picker from the ≥10 basic palette (`color-label-*`)
- [ ] Vault admin: reset / wipe, identity display, data-dir clarity
- [ ] In-app font loader / on-the-fly font changer (roadmap; no locked family yet)
- [ ] Privacy & sharing defaults for new Spaces

### 1.2 Objects

- [ ] Create / open / delete objects from live vault
- [ ] Object-level ShareGrant UX (cross-space and public)
- [ ] Property visibility editor (private vs public buckets)
- [ ] Conflict resolution UI for `MultiValueConflict` (Pepper assist)

### 1.3 Properties

- [ ] Typed property editors (Text, Number, Select, MultiSelect, Relation, DateTime, …)
- [ ] Multi-select / tag chips using label palette colors
- [ ] Relation picker across Spaces when ShareGrant allows

### 1.4 Templates

- [ ] Browse / apply `system/template` clones into the active Space
- [ ] Author and save templates from an existing object

## 2. Channels Sidebar

- [ ] List user Spaces / channels from vault (Personal Vault + created)
- [ ] Create / rename / archive Space
- [ ] Space visibility badge (`Private` | `SharedSpace` | `Public`)
- [ ] Join / leave remote Space via relay when sync is ready

## 3. Space Sidebar

- [ ] Type list with object counts for the active Space
- [ ] Favorites / recent objects
- [ ] Saved Views entry points (Kanban, Table, Timeline, …)
- [ ] “+ New Object” for the selected Type

## 4. Topbar

- [ ] Breadcrumb: Space → Type / View → Object
- [ ] Global search
- [ ] Sync health indicator
- [ ] Quick actions (new object, share, settings)

## 5. Block Editor

- [ ] Slash commands (`/h1`, `/todo`, `/code`, `/embed`, …)
- [ ] Enter split / backspace merge for blocks
- [ ] Embeds and CID attachments via CAS
- [ ] Collaborative presence when multi-device sync is live

## 6. Extensions

### 6.1 Tools

- [ ] Extension Library UI (install / revoke Wasm or IPC tools)
- [ ] Pepper MCP tool grants scoped per Agent
- [ ] BillBot / ledger / time-engine surfaces as optional tools

### 6.2 Packs

- [ ] Install Pack into a Space (types, views, templates, tools)
- [ ] Marketplace isolation: pack works against an empty Space
- [ ] Ship / refresh `pack-freelance-ops`, `pack-community-events`, `pack-discourse-voting`

### 6.3 Plug-ins

- [ ] Connector auth flows (OAuth / API tokens encrypted locally)
- [ ] Hardware plug-ins (NTAG424 challenge-response gate)
- [ ] Anytype MCP connector polish for local import

## 7. QA / smoke harness

- [ ] Future **Slint / CDP** smoke harness (no Playwright / Node)
- [ ] Adopt a UI feature-tag convention (`@N-####` or equivalent) so roadmap
      items can be grepped for selective UI runs (N3 = B)

---

## More to come

Add sections here as product surfaces grow (e.g. sync/P2P, Pepper chat,
mobile/Wasm shell). Keep branding **Central-only**. Desktop shipping path is
**Slint** (`central-shell` / Win11 gnu exe); Tauri release timing is N/A (N6 = A).
