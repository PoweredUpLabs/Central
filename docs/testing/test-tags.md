# Test-tag convention ↔ Dewey v4 IDs

> Locked with Sprint 0. Promotion still requires **passing Rust test + review**.

## UI (Slint)

Every control under test sets:

```slint
accessible-role: button; // or text / … as appropriate
accessible-label: "SHL.SET.220.101.DSK"; // full Dewey v4 ID
```

Tests locate it with the Slint testing backend (see `apps/central-shell/tests/shell_ui_smoke.rs`):

```rust
i_slint_backend_testing::init_integration_test_with_system_time();
// spawn_local + ElementHandle::find_by_accessible_label(&window, "SHL.SET.220.101.DSK")
// then single_click / assert state; quit_event_loop + run_event_loop
```

Prefer putting `accessible-role` / `accessible-label` on the interactive `TouchArea` (or std-widget) that receives the click.

| Rule | Detail |
|------|--------|
| Label value | Exact Dewey v4 ID: `<LLL>.<MMM>.<CCC>.<III>.<PPP>[-NNN]` (digits in the ID; **CCC**/**III** are segment names) |
| One primary control | Prefer a single interactive element per ID (entry control) |
| Human text | Visible `text:` stays user-facing; do **not** put the Dewey ID in visible copy |
| `@dewey` comments | Deferred to a later sprint — tags are `accessible-label` / test names only for now |
| Every control | Every clickable `TouchArea` and every `TextInput` under `ui/` carries a Dewey `accessible-label` (with an `accessible-role`), on itself or on its parent element. `dev_ops_010_101` fails on one without, and on a phrase used as a label (`"Bin type " + id`). A backdrop that only closes what is in front takes `// dewey-exempt: <reason>` on the line above (#185) |
| Shared codes | Controls of one feature share its code and differ by `accessible-value`. Tests pick one with the `dewey_select` grammar: `CODE@value`, `CODE@prefix*`, `CODE@!a@!b*` (drop those), `CODE#role` |

## Engines (non-UI crates)

No Slint labels. Map IDs via test module path + name:

```rust
/// Dewey: `ENG.VLT.010.001.COR`
#[test]
fn eng_vlt_010_001_vault_bootstrap() { /* … */ }
```

Optional: keep a one-line `// dewey: ENG.VLT.010.001.COR` above the test until `@dewey` annotations are introduced.

## Build requirement

`ElementHandle` needs Slint compiler debug info. `apps/central-shell/build.rs` enables it for non-release profiles; for release test builds set `SLINT_EMIT_DEBUG_INFO=1`.

## Local checks

Workspace gate: the local checks in [`docs/testing/local-checks.md`](local-checks.md), which run the engines and then `central-shell` with `SLINT_EMIT_DEBUG_INFO=1`.  
A feature ID may leave the roadmap only when its Rust test is green on that gate and the PR is reviewed.

## Deferred

Playwright (or browser e2e) is **out of Sprint 0–14 native gates**. It may land later for the **WebAssembly** build only and does not replace these Rust tags.
