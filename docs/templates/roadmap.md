# Central Roadmap

> **Release:** v26.10.24  
> **Last Updated:** 2026-10-24  
> **Status:** Continuing development on `cursor/central-dev-cloud`  
> **APP code:** CT  
> **Upstream rules:** grounded-rules (read-only ingest into `docs/`; historical attribution)  
> Adapted from Grounded Rules product-repo `ROADMAP.md` template.

## Batch log

| Batch | Status | Notes |
|-------|--------|-------|
| v26.10.24b1 | 🧪 QA | Grounded Rules → Central `docs/` ingest |
| v26.10.24b2 | 🧪 QA | C1–C8 / N1 locked; Central-only rebrand; ≥10 label colors |
| v26.10.24b3 | ✅ Locked | N2–N6 closed (B/B/A/A/A) |

## Active sprint

- [x] Merge live Anytype-style vault shell to `main` (PR #1)
- [x] Ingest Grounded Rules into `docs/` with Central naming
- [x] Lock C1–C8 / N1 (pure Rust+Slint; one vault/shell; MIT; accent+palette; Central-only; Automerge+rusqlite; Visibility/Spaces; no font lock)
- [x] Close N2–N6: fleet.md later (B); `@N-####` Slint/CDP roadmap (B); no share allowlist (A); MIT/no WL (A); Slint not Tauri (A)
- [ ] Continue product work on `cursor/central-dev-cloud` (no Node/Electron paths)
- [ ] Living product checklist: [`docs/roadmap.md`](../roadmap.md)

## Roadmap (near-term)

- [ ] **User accent color** picker wired to settings/pages (token: `color-accent-primary`)
- [ ] **Label color picker** using the ≥10 basic `color-label-*` / `color-tag-*` palette for tags, cards, columns, views
- [ ] **Object-level sharing** UX for cross-space and public (ShareGrant + property visibility)
- [ ] **In-app font loader / on-the-fly font changer** (font family not locked; Figma UI MCP decides first drop-in)
