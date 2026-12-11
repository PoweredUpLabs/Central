//! Host glue for Settings › Privacy & sharing (`SHL.SET.070.012`, #218).
//!
//! The page asks `ui_bridge::privacy` for its view model and sends switches back as
//! `PrivacyIntent`s. Single-object switches act at once with a 5 s Undo toast; big
//! switch-offs (a whole grantee, a Space- or type-wide grant, a member, a public
//! page) open the confirm first (`CVS.SHR.420.401`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{AccessState, GranteeKind, VaultManager};
use slint::{ComponentHandle, Global, ModelRc, SharedString, Timer, VecModel};
use ui_bridge::privacy::{
    apply_privacy_intent, needs_confirm, project_privacy, PrivacyFilter, PrivacyIntent,
    PrivacyProjection, PrivacyView, PRIVACY_PAGE_SIZE,
};

use crate::{
    CentralShell, PrivacyActivityItem, PrivacyChipRow, PrivacyDetailItem, PrivacyGranteeItem,
    PrivacyInboundItem, PrivacyTableItem, SettingsPrivacyBridge, SettingsPrivacyHost,
};

/// How long the Undo toast stays (decision 18).
const UNDO_SECS: u64 = 5;

struct Slot {
    vault: Arc<Mutex<VaultManager>>,
    filter: PrivacyFilter,
    /// Waiting on the confirm dialog.
    pending: Option<PrivacyIntent>,
    undo: Option<PrivacyIntent>,
    toast_timer: Timer,
    /// Device-local file that remembers Simple or Table.
    view_file: Option<PathBuf>,
    /// Last projection (for toggles that need the row's current state).
    last: PrivacyProjection,
}

/// Wire the standalone page used by acceptance tests: a fresh vault with an API key
/// ("Claude", Public remote), a note, a Space share and a second Space.
pub fn wire_settings_privacy_host(window: &SettingsPrivacyHost) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let vault = VaultManager::init_or_load(dir.path()).map_err(|e| e.to_string())?;
    seed_fixture(&vault)?;
    std::mem::forget(dir);
    wire(window, Arc::new(Mutex::new(vault)), None);
    Ok(())
}

/// Wire the standalone page on an empty vault (empty state).
pub fn wire_settings_privacy_host_empty(window: &SettingsPrivacyHost) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let vault = VaultManager::init_or_load(dir.path()).map_err(|e| e.to_string())?;
    std::mem::forget(dir);
    wire(window, Arc::new(Mutex::new(vault)), None);
    Ok(())
}

/// Wire the page onto the live shell's settings window.
pub fn wire_settings_privacy_shell(window: &CentralShell, vault: Arc<Mutex<VaultManager>>) {
    let view_file = vault.lock().ok().map(|v| v.data_dir().join("privacy-view"));
    wire(window, vault, view_file);
}

fn seed_fixture(vault: &VaultManager) -> Result<(), String> {
    let err = |e: db_core::VaultError| e.to_string();
    let home = vault.list_spaces().map_err(err)?[0].space_id.clone();
    let note = vault
        .create_object(&home, db_core::ObjectType::Note, "Trip plans", None)
        .map_err(err)?;
    vault
        .create_object(&home, db_core::ObjectType::Task, "Book flights", None)
        .map_err(err)?;
    vault
        .create_local_api_key_with_grant(
            std::slice::from_ref(&home),
            db_core::LocalApiKeyAccess::ReadWrite,
            &db_core::LocalApiKeyGrant {
                label: Some("Claude".into()),
                ..db_core::LocalApiKeyGrant::default()
            },
        )
        .map_err(err)?;
    let other = vault.create_space("Family", true).map_err(err)?;
    vault
        .create_share_grant(&note.id, &other.space_id)
        .map_err(err)?;
    vault.reconcile_access_ledger().map_err(err)?;
    Ok(())
}

fn wire<W>(window: &W, vault: Arc<Mutex<VaultManager>>, view_file: Option<PathBuf>)
where
    W: ComponentHandle + 'static,
    for<'a> SettingsPrivacyBridge<'a>: Global<'a, W>,
{
    let mut filter = PrivacyFilter {
        state: AccessState::All,
        ..PrivacyFilter::default()
    };
    if let Some(saved) = view_file
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
    {
        filter.view = PrivacyView::parse(&saved);
    }
    let slot = Rc::new(RefCell::new(Slot {
        vault,
        filter,
        pending: None,
        undo: None,
        toast_timer: Timer::default(),
        view_file,
        last: PrivacyProjection::default(),
    }));
    refresh(window, &slot);

    let bridge = window.global::<SettingsPrivacyBridge>();
    macro_rules! on {
        ($setter:ident, |$s:ident, $w:ident $(, $arg:ident : $ty:ty)*| $body:block) => {{
            let slot = slot.clone();
            let weak = window.as_weak();
            bridge.$setter(move |$($arg: $ty),*| {
                let Some($w) = weak.upgrade() else { return };
                let $s = &slot;
                $body
            });
        }};
    }

    on!(on_set_view, |s, w, view: SharedString| {
        let view = PrivacyView::parse(&view);
        {
            let mut st = s.borrow_mut();
            st.filter.view = view;
            st.filter.page = 0;
            if matches!(view, PrivacyView::Simple | PrivacyView::Table) {
                if let Some(path) = &st.view_file {
                    let _ = std::fs::write(path, view.as_str());
                }
            }
        }
        refresh(&w, s);
    });
    on!(on_pick_kind, |s, w, kind: SharedString| {
        {
            let mut st = s.borrow_mut();
            st.filter.kind = GranteeKind::parse(&kind);
            st.filter.page = 0;
        }
        refresh(&w, s);
    });
    on!(on_open_grantee, |s, w, key: SharedString| {
        s.borrow_mut().filter.detail = Some(key.to_string());
        refresh(&w, s);
    });
    on!(on_close_detail, |s, w| {
        s.borrow_mut().filter.detail = None;
        refresh(&w, s);
    });
    on!(on_toggle_grantee, |s, w, key: SharedString| {
        let on = s
            .borrow()
            .last
            .grantees
            .iter()
            .find(|g| g.key == key.as_str())
            .is_some_and(|g| g.on);
        let intent = if on {
            PrivacyIntent::RevokeGrantee {
                grantee_key: key.to_string(),
            }
        } else {
            PrivacyIntent::RestoreGrantee {
                grantee_key: key.to_string(),
            }
        };
        run(&w, s, intent);
    });
    on!(on_turn_off_everything, |s, w, key: SharedString| {
        run(
            &w,
            s,
            PrivacyIntent::RevokeGrantee {
                grantee_key: key.to_string(),
            },
        );
    });
    on!(on_toggle_grant, |s, w, grant_id: SharedString| {
        let on = s
            .borrow()
            .last
            .detail_rows
            .iter()
            .find(|d| d.grant_id == grant_id.as_str())
            .is_some_and(|d| d.on);
        let grant_id = grant_id.to_string();
        let intent = if on {
            PrivacyIntent::RevokeGrant { grant_id }
        } else {
            PrivacyIntent::RestoreGrant { grant_id }
        };
        run(&w, s, intent);
    });
    on!(on_toggle_private, |s, w, key: SharedString| {
        let on = s
            .borrow()
            .last
            .detail
            .as_ref()
            .is_some_and(|d| d.private_on);
        run(
            &w,
            s,
            PrivacyIntent::SetPrivateRule {
                grantee_key: key.to_string(),
                on: !on,
            },
        );
    });
    on!(
        on_toggle_row,
        |s, w, grant_id: SharedString, object_id: SharedString| {
            let on = s
                .borrow()
                .last
                .table
                .iter()
                .find(|r| r.grant_id == grant_id.as_str() && r.object_id == object_id.as_str())
                .is_some_and(|r| r.on);
            let (grant_id, object_id) = (grant_id.to_string(), object_id.to_string());
            let intent = if on {
                PrivacyIntent::ExcludeObject {
                    grant_id,
                    object_id,
                }
            } else {
                PrivacyIntent::RestoreObject {
                    grant_id,
                    object_id,
                }
            };
            run(&w, s, intent);
        }
    );
    on!(on_confirm_accept, |s, w| {
        let pending = s.borrow_mut().pending.take();
        w.global::<SettingsPrivacyBridge>().set_confirm_open(false);
        if let Some(intent) = pending {
            apply(&w, s, intent);
        }
    });
    on!(on_confirm_cancel, |s, w| {
        s.borrow_mut().pending = None;
        w.global::<SettingsPrivacyBridge>().set_confirm_open(false);
    });
    on!(on_undo, |s, w| {
        let undo = s.borrow_mut().undo.take();
        s.borrow().toast_timer.stop();
        w.global::<SettingsPrivacyBridge>().set_toast_open(false);
        if let Some(intent) = undo {
            apply(&w, s, intent);
            // The undo itself needs no second toast.
            s.borrow_mut().undo = None;
            w.global::<SettingsPrivacyBridge>().set_toast_open(false);
        }
    });
    on!(on_set_search, |s, w, text: SharedString| {
        {
            let mut st = s.borrow_mut();
            st.filter.text = text.to_string();
            st.filter.page = 0;
        }
        refresh(&w, s);
    });
    on!(on_set_sort, |s, w, column: SharedString| {
        {
            let mut st = s.borrow_mut();
            st.filter.sort = if st.filter.sort == column.as_str() {
                format!("-{column}")
            } else {
                column.to_string()
            };
        }
        refresh(&w, s);
    });
    on!(on_set_state, |s, w, state: SharedString| {
        {
            let mut st = s.borrow_mut();
            st.filter.state = match state.as_str() {
                "on" => AccessState::On,
                "off" => AccessState::Off,
                _ => AccessState::All,
            };
            st.filter.page = 0;
        }
        refresh(&w, s);
    });
    on!(on_toggle_group_by_space, |s, w| {
        {
            let mut st = s.borrow_mut();
            st.filter.group_by_space = !st.filter.group_by_space;
            st.filter.page = 0;
        }
        refresh(&w, s);
    });
    on!(on_next_page, |s, w| {
        {
            let mut st = s.borrow_mut();
            if (st.filter.page + 1) * PRIVACY_PAGE_SIZE < st.last.table_total {
                st.filter.page += 1;
            }
        }
        refresh(&w, s);
    });
    on!(on_open_for_space, |s, w, space_id: SharedString| {
        {
            let mut st = s.borrow_mut();
            st.filter.space_id = (!space_id.is_empty()).then(|| space_id.to_string());
            st.filter.object_id = None;
            st.filter.detail = None;
            st.filter.page = 0;
        }
        refresh(&w, s);
    });
    on!(on_open_for_object, |s, w, object_id: SharedString| {
        {
            let mut st = s.borrow_mut();
            st.filter.object_id = (!object_id.is_empty()).then(|| object_id.to_string());
            st.filter.space_id = None;
            st.filter.detail = None;
            st.filter.page = 0;
            st.filter.view = PrivacyView::Table;
        }
        refresh(&w, s);
    });
    on!(on_clear_space, |s, w| {
        s.borrow_mut().filter.space_id = None;
        refresh(&w, s);
    });
    on!(on_prev_page, |s, w| {
        {
            let mut st = s.borrow_mut();
            st.filter.page = st.filter.page.saturating_sub(1);
        }
        refresh(&w, s);
    });
}

/// A switch: confirm first when the blast radius is large, otherwise act at once.
fn run<W>(window: &W, slot: &Rc<RefCell<Slot>>, intent: PrivacyIntent)
where
    W: ComponentHandle + 'static,
    for<'a> SettingsPrivacyBridge<'a>: Global<'a, W>,
{
    let confirm = {
        let st = slot.borrow();
        let vault = st.vault.lock().ok();
        vault.is_some_and(|v| needs_confirm(&v, &intent))
    };
    if !confirm {
        apply(window, slot, intent);
        return;
    }
    let (title, body) = confirm_text(&slot.borrow(), &intent);
    slot.borrow_mut().pending = Some(intent);
    let bridge = window.global::<SettingsPrivacyBridge>();
    bridge.set_confirm_title(title.into());
    bridge.set_confirm_body(body.into());
    bridge.set_confirm_button("Turn off".into());
    bridge.set_confirm_open(true);
}

fn confirm_text(st: &Slot, intent: &PrivacyIntent) -> (String, String) {
    let tail = "Turning this off stops new access. It can't remove copies already sent.";
    match intent {
        PrivacyIntent::RevokeGrantee { grantee_key } => {
            let label = st
                .last
                .grantees
                .iter()
                .chain(st.last.detail.iter())
                .find(|g| &g.key == grantee_key)
                .map(|g| g.label.clone())
                .unwrap_or_else(|| "this grantee".into());
            (
                format!("Turn off everything for {label}?"),
                format!("{label} loses access to every Space, type and object you gave it. {tail}"),
            )
        }
        PrivacyIntent::RevokeGrant { grant_id } => {
            let title = st
                .last
                .detail_rows
                .iter()
                .find(|d| &d.grant_id == grant_id)
                .map(|d| format!("{} {}", d.scope, d.title))
                .unwrap_or_else(|| "this grant".into());
            (
                format!("Turn off {title}?"),
                format!("Everything it covers stops being shared. A shared Space or a published page has to be shared again to come back. {tail}"),
            )
        }
        _ => (
            "Turn this off?".into(),
            format!("It can't be switched back on here; share it again instead. {tail}"),
        ),
    }
}

fn apply<W>(window: &W, slot: &Rc<RefCell<Slot>>, intent: PrivacyIntent)
where
    W: ComponentHandle + 'static,
    for<'a> SettingsPrivacyBridge<'a>: Global<'a, W>,
{
    let result = {
        let st = slot.borrow();
        let vault = st.vault.lock().map_err(|e| e.to_string());
        vault.and_then(|v| apply_privacy_intent(&v, &intent))
    };
    let bridge = window.global::<SettingsPrivacyBridge>();
    match result {
        Ok(outcome) => {
            bridge.set_error(SharedString::new());
            let has_undo = outcome.undo.is_some()
                && matches!(
                    intent,
                    PrivacyIntent::ExcludeObject { .. } | PrivacyIntent::RevokeGrant { .. }
                );
            slot.borrow_mut().undo = if has_undo { outcome.undo } else { None };
            bridge.set_toast_text(outcome.message.into());
            bridge.set_toast_undo(has_undo);
            bridge.set_toast_open(true);
            let weak = window.as_weak();
            let s = slot.clone();
            slot.borrow().toast_timer.start(
                slint::TimerMode::SingleShot,
                Duration::from_secs(UNDO_SECS),
                move || {
                    s.borrow_mut().undo = None;
                    if let Some(w) = weak.upgrade() {
                        w.global::<SettingsPrivacyBridge>().set_toast_open(false);
                    }
                },
            );
        }
        Err(e) => bridge.set_error(e.into()),
    }
    refresh(window, slot);
}

fn refresh<W>(window: &W, slot: &Rc<RefCell<Slot>>)
where
    W: ComponentHandle,
    for<'a> SettingsPrivacyBridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<SettingsPrivacyBridge>();
    let filter = slot.borrow().filter.clone();
    let projection = {
        let st = slot.borrow();
        let vault = st.vault.lock().map_err(|e| e.to_string());
        vault.and_then(|v| project_privacy(&v, &filter))
    };
    let p = match projection {
        Ok(p) => p,
        Err(e) => {
            bridge.set_error(e.into());
            return;
        }
    };
    bridge.set_view(filter.view.as_str().into());
    let space_name = filter.space_id.as_ref().map(|id| {
        slot.borrow()
            .vault
            .lock()
            .ok()
            .and_then(|v| v.list_spaces().ok())
            .and_then(|spaces| spaces.into_iter().find(|s| &s.space_id == id))
            .map(|s| s.name)
            .unwrap_or_else(|| id.clone())
    });
    bridge.set_space_filter(space_name.unwrap_or_default().into());
    bridge.set_selected_kind(filter.kind.map(|k| k.as_str()).unwrap_or("").into());
    bridge.set_total_grantees(p.chips.iter().map(|c| c.count as i32).sum());
    bridge.set_chips(model(p.chips.iter().map(|c| PrivacyChipRow {
        kind: c.kind.as_str().into(),
        label: c.label.as_str().into(),
        count: c.count as i32,
        selected: c.selected,
    })));
    bridge.set_grantees(model(p.grantees.iter().map(grantee_item)));
    bridge.set_empty(p.empty);
    bridge.set_detail_open(p.detail.is_some());
    bridge.set_detail(p.detail.as_ref().map(grantee_item).unwrap_or_default());
    bridge.set_detail_rows(model(p.detail_rows.iter().map(|d| PrivacyDetailItem {
        grant_id: d.grant_id.as_str().into(),
        scope: d.scope.as_str().into(),
        title: d.title.as_str().into(),
        access: d.access.as_str().into(),
        on: d.on,
        can_restore: d.can_restore,
    })));
    bridge.set_table(model(p.table.iter().map(|r| PrivacyTableItem {
        grant_id: r.grant_id.as_str().into(),
        object_id: r.object_id.as_str().into(),
        object: r.object.as_str().into(),
        type_name: r.type_name.as_str().into(),
        space: r.space.as_str().into(),
        grantee: r.grantee.as_str().into(),
        kind_tier: r.kind_tier.as_str().into(),
        access: r.access.as_str().into(),
        private: r.private.as_str().into(),
        since: r.since.as_str().into(),
        last_used: r.last_used.as_str().into(),
        on: r.on,
        switchable: r.switchable,
        space_header: r.space_header,
    })));
    let start = filter.page * PRIVACY_PAGE_SIZE;
    let end = (start + p.table.len()).min(p.table_total);
    bridge.set_table_total(p.table_total as i32);
    bridge.set_page_label(
        if p.table_total == 0 {
            "No rows".to_string()
        } else {
            format!("{}–{} of {}", start + 1, end, p.table_total)
        }
        .into(),
    );
    bridge.set_has_prev(filter.page > 0);
    bridge.set_has_next(end < p.table_total);
    bridge.set_group_by_space(filter.group_by_space);
    bridge.set_sort(filter.sort.as_str().into());
    bridge.set_state(
        match filter.state {
            AccessState::On => "on",
            AccessState::Off => "off",
            AccessState::All => "all",
        }
        .into(),
    );
    bridge.set_inbound(model(p.inbound.iter().map(|r| PrivacyInboundItem {
        grant_id: r.grant_id.as_str().into(),
        object: r.object.as_str().into(),
        from_space: r.from_space.as_str().into(),
        to_space: r.to_space.as_str().into(),
        since: r.since.as_str().into(),
    })));
    bridge.set_activity(model(p.activity.iter().map(|r| PrivacyActivityItem {
        at: r.at.as_str().into(),
        who: r.who.as_str().into(),
        action: r.action.as_str().into(),
        what: r.what.as_str().into(),
    })));
    slot.borrow_mut().last = p;
}

fn grantee_item(g: &ui_bridge::privacy::PrivacyGranteeRow) -> PrivacyGranteeItem {
    PrivacyGranteeItem {
        key: g.key.as_str().into(),
        kind: g.kind.as_str().into(),
        kind_label: g.kind_label.as_str().into(),
        label: g.label.as_str().into(),
        tier: g.tier.as_str().into(),
        reach: g.reach.as_str().into(),
        on: g.on,
        private_line: g.private_line.as_str().into(),
        private_on: g.private_on,
        private_switchable: g.private_switchable,
        first_of_kind: g.first_of_kind,
    }
}

fn model<T: Clone + 'static>(items: impl Iterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items.collect::<Vec<_>>()))
}
