//! Sprint 51 — wire `SidebarUiBridge` ↔ `UiIntent::Sidebar`.

use crate::{
    CentralShell, CentralUiBridge, SidebarUiBridge, UiSidebarBentoRow, UiSidebarLinkRow,
    UiSidebarSectionSlot, UiSidebarTypeRow,
};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use ui_bridge::{sidebar::SpaceHome, SidebarIntent, SidebarSession, UiIntent, UiViewportSnapshot};

pub fn publish_sidebar_session(window: &CentralShell, snapshot: &UiViewportSnapshot) {
    let session = &snapshot.sidebar_session;
    let bridge = window.global::<SidebarUiBridge>();
    bridge.set_space_id(SharedString::from(session.space_id.as_str()));
    bridge.set_home_label(SharedString::from(session.home_label.as_str()));
    bridge.set_show_empty_types(session.show_empty_types);
    bridge.set_create_menu_open(session.create_menu_open);
    bridge.set_create_search(SharedString::from(session.create_search.as_str()));
    bridge.set_create_type_key(SharedString::from(session.create_type_key.as_str()));
    bridge.set_create_template_id(SharedString::from(session.create_template_id.as_str()));
    bridge.set_create_result_id(SharedString::from(session.create_result_id.as_str()));
    bridge.set_create_used_template(session.create_used_template);
    bridge.set_create_digest(SharedString::from(create_digest(session)));
    bridge.set_bin_open(session.bin_open);
    bridge.set_bin_selected_csv(SharedString::from(session.bin_selected_csv.as_str()));
    bridge.set_bin_digest(SharedString::from(session.bin_digest.as_str()));
    bridge.set_types_digest(SharedString::from(session.types_digest.as_str()));
    bridge.set_pins_csv(SharedString::from(session.pins_csv.as_str()));
    bridge.set_favorites_csv(SharedString::from(session.favorites_csv.as_str()));
    bridge.set_recent_csv(SharedString::from(session.recent_csv.as_str()));
    bridge.set_bentos_digest(SharedString::from(session.bentos_digest.as_str()));
    bridge.set_bento_kinds_digest(SharedString::from(session.bento_kinds_digest.as_str()));
    bridge.set_opened_bento(SharedString::from(session.opened_bento.as_str()));
    bridge.set_sidebar_mode(SharedString::from(session.sidebar_mode.as_str()));
    bridge.set_delete_confirm_open(session.delete_confirm_open);
    bridge.set_delete_space_result(SharedString::from(session.delete_space_result.as_str()));
    bridge.set_drop_digest(SharedString::from(session.drop_digest.as_str()));
    bridge.set_default_type_key(SharedString::from(session.default_type_key.as_str()));
    bridge.set_last_error(SharedString::from(session.last_error.as_str()));
    bridge.set_bentos_edit_open(session.bentos_edit_open);
    bridge.set_sections_digest(SharedString::from(session.sections_digest.as_str()));
    bridge.set_section_drag_armed(-1);
    bridge.set_bento_drag_armed(-1);

    let section_slots = session
        .section_slots
        .iter()
        .map(|slot| UiSidebarSectionSlot {
            id: SharedString::from(slot.id.as_str()),
            title: SharedString::from(slot.title.as_str()),
            visible: slot.visible,
        })
        .collect::<Vec<_>>();
    bridge.set_section_slots(ModelRc::new(VecModel::from(section_slots)));

    let hidden_sections = session
        .hidden_sections
        .iter()
        .map(|slot| UiSidebarSectionSlot {
            id: SharedString::from(slot.id.as_str()),
            title: SharedString::from(slot.title.as_str()),
            visible: slot.visible,
        })
        .collect::<Vec<_>>();
    bridge.set_hidden_sections(ModelRc::new(VecModel::from(hidden_sections)));

    // Keep sprint-19 bridge properties in sync for rebound tests that still read them.
    let central = window.global::<CentralUiBridge>();
    central.set_s19_sidebar_mode(SharedString::from(session.sidebar_mode.as_str()));
    if !session.opened_bento.is_empty() {
        central.set_s19_opened(SharedString::from(session.opened_bento.as_str()));
    } else {
        central.set_s19_opened(SharedString::from(session.bento_kinds_digest.as_str()));
    }

    let create_types = snapshot
        .ui_object_types
        .iter()
        .filter(|t| {
            session.create_search.is_empty()
                || t.name
                    .to_ascii_lowercase()
                    .contains(&session.create_search.to_ascii_lowercase())
                || t.key
                    .to_ascii_lowercase()
                    .contains(&session.create_search.to_ascii_lowercase())
        })
        .map(|t| UiSidebarTypeRow {
            key: SharedString::from(t.key.as_str()),
            name: SharedString::from(t.name.as_str()),
            count: t.object_count,
            empty: t.object_count == 0,
        })
        .collect::<Vec<_>>();
    bridge.set_create_types(ModelRc::new(VecModel::from(create_types)));

    let visible_types = snapshot
        .ui_object_types
        .iter()
        .map(|t| UiSidebarTypeRow {
            key: SharedString::from(t.key.as_str()),
            name: SharedString::from(t.name.as_str()),
            count: t.object_count,
            empty: t.object_count == 0,
        })
        .collect::<Vec<_>>();
    bridge.set_visible_types(ModelRc::new(VecModel::from(visible_types)));

    // The Bin page: its rows come from the vault, then the page's own search, filter and sort.
    crate::bin_view::publish_bin_source(window, snapshot);

    let pins = pin_rows(snapshot);
    bridge.set_pins(ModelRc::new(VecModel::from(pins)));

    let favorites = snapshot
        .ui_space_favorites
        .iter()
        .map(|row| UiSidebarLinkRow {
            id: SharedString::from(row.id.as_str()),
            title: SharedString::from(row.title.as_str()),
            detail: SharedString::from(row.detail.as_str()),
            when: SharedString::new(),
            selected: false,
        })
        .collect::<Vec<_>>();
    bridge.set_favorites(ModelRc::new(VecModel::from(favorites)));

    let recent = snapshot
        .sidebar
        .recently_edited
        .iter()
        .map(|row| UiSidebarLinkRow {
            id: SharedString::from(row.object_id.as_str()),
            title: SharedString::from(row.title.as_str()),
            detail: SharedString::from(""),
            when: SharedString::new(),
            selected: false,
        })
        .collect::<Vec<_>>();
    bridge.set_recent(ModelRc::new(VecModel::from(recent)));

    let bentos = snapshot
        .sprint19_bentos
        .iter()
        .map(|row| UiSidebarBentoRow {
            id: SharedString::from(row.id.as_str()),
            title: SharedString::from(row.title.as_str()),
            kind: SharedString::from(row.detail.as_str()),
            target_id: SharedString::from(""),
        })
        .collect::<Vec<_>>();
    bridge.set_bentos(ModelRc::new(VecModel::from(bentos)));
}

fn create_digest(session: &SidebarSession) -> String {
    format!(
        "type:{}|template:{}|used:{}|id:{}",
        session.create_type_key,
        session.create_template_id,
        if session.create_used_template { 1 } else { 0 },
        session.create_result_id
    )
}

fn pin_rows(snapshot: &UiViewportSnapshot) -> Vec<UiSidebarLinkRow> {
    snapshot
        .sidebar
        .recently_edited
        .iter()
        .filter(|row| {
            snapshot
                .sidebar_session
                .pins_csv
                .split(',')
                .any(|title| title == row.title)
        })
        .map(|row| UiSidebarLinkRow {
            id: SharedString::from(row.object_id.as_str()),
            title: SharedString::from(row.title.as_str()),
            detail: SharedString::from("pin"),
            when: SharedString::new(),
            selected: false,
        })
        .collect()
}

/// Up and Down on a left rail row: moves the focus to the previous or next Tab stop,
/// the way Shift+Tab and Tab do.
pub fn step_focus(window: &CentralShell, direction: i32) {
    use slint::platform::{Key, WindowEvent};
    let shift: SharedString = Key::Shift.into();
    let tab: SharedString = Key::Tab.into();
    let win = window.window();
    if direction < 0 {
        win.dispatch_event(WindowEvent::KeyPressed {
            text: shift.clone(),
        });
    }
    win.dispatch_event(WindowEvent::KeyPressed { text: tab.clone() });
    win.dispatch_event(WindowEvent::KeyReleased { text: tab });
    if direction < 0 {
        win.dispatch_event(WindowEvent::KeyReleased { text: shift });
    }
}

pub fn wire_sidebar_ui(window: &CentralShell, intent_tx: tokio::sync::mpsc::Sender<UiIntent>) {
    let bridge = window.global::<SidebarUiBridge>();

    {
        let weak = window.as_weak();
        bridge.on_focus_step(move |direction| {
            if let Some(win) = weak.upgrade() {
                step_focus(&win, direction);
            }
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_open_create_menu(move || {
            if let Some(win) = weak.upgrade() {
                let sb = win.global::<SidebarUiBridge>();
                sb.set_create_row_menu_key(SharedString::new());
                sb.set_create_menu_open(true);
            }
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetCreateSearch {
                query: String::new(),
            }));
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_close_create_menu(move || {
            if let Some(win) = weak.upgrade() {
                let sb = win.global::<SidebarUiBridge>();
                sb.set_create_row_menu_key(SharedString::new());
                sb.set_create_menu_open(false);
            }
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_set_default_type(move |type_key| {
            let space_id = weak
                .upgrade()
                .map(|win| {
                    let sb = win.global::<SidebarUiBridge>();
                    sb.set_create_row_menu_key(SharedString::new());
                    let sid = sb.get_space_id().to_string();
                    if sid.is_empty() {
                        win.global::<crate::CentralUiBridge>()
                            .get_active_space_id()
                            .to_string()
                    } else {
                        sid
                    }
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "space-personal-vault".into());
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetDefaultType {
                space_id,
                type_key: type_key.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_set_create_search(move |query| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetCreateSearch {
                query: query.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_create_object(move |type_key, template_id| {
            let template = template_id.to_string();
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::CreateObject {
                type_id: type_key.to_string(),
                template_id: if template.is_empty() {
                    None
                } else {
                    Some(template)
                },
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_set_home(move |kind, object_id| {
            let space_id = weak
                .upgrade()
                .map(|win| win.global::<SidebarUiBridge>().get_space_id().to_string())
                .unwrap_or_else(|| "space-personal-vault".into());
            let home = match kind.as_str() {
                "page" => SpaceHome::Page(object_id.to_string()),
                "collection" => SpaceHome::Collection(object_id.to_string()),
                _ => SpaceHome::LastOpened,
            };
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetHome { space_id, home }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_cycle_home(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let label = win.global::<SidebarUiBridge>().get_home_label().to_string();
            let space_id = win.global::<SidebarUiBridge>().get_space_id().to_string();
            let next = if label.starts_with("home:page:") {
                SpaceHome::LastOpened
            } else if label.starts_with("home:collection:") {
                SpaceHome::LastOpened
            } else if label.contains("last_opened") {
                // Prefer first recent page if any.
                let recent = win.global::<CentralUiBridge>().get_recent_objects();
                if let Some(row) = recent.row_data(0) {
                    SpaceHome::Page(row.id.to_string())
                } else {
                    SpaceHome::LastOpened
                }
            } else {
                SpaceHome::LastOpened
            };
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetHome {
                space_id,
                home: next,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_toggle_show_empty_types(move || {
            let show = weak
                .upgrade()
                .map(|win| !win.global::<SidebarUiBridge>().get_show_empty_types())
                .unwrap_or(true);
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetShowEmptyTypes { show }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_toggle_pin(move |object_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::TogglePin {
                object_id: object_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_toggle_favorite(move |object_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::ToggleFavorite {
                object_id: object_id.to_string(),
            }));
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_bin_view_changed(move || {
            if let Some(win) = weak.upgrade() {
                crate::bin_view::apply(&win);
            }
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_open_bin(move || {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::OpenBin));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_close_bin(move || {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::CloseBin));
        });
    }
    {
        // Empty bin: purge every row the Bin page shows.
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_purge_bin_all(move || {
            let ids = weak
                .upgrade()
                .map(|win| {
                    win.global::<SidebarUiBridge>()
                        .get_bin_rows()
                        .iter()
                        .map(|row| row.id.to_string())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if !ids.is_empty() {
                let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::PurgeFromBin { ids }));
            }
        });
    }
    {
        // Select all ticks every row on the page: with a search or filter on, only those rows.
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_select_all_bin(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let bridge = win.global::<SidebarUiBridge>();
            if !crate::bin_view::narrowed(&bridge) {
                let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SelectAllBin));
                return;
            }
            let rows: Vec<_> = bridge.get_bin_rows().iter().collect();
            let all_ticked = rows.iter().all(|row| row.selected);
            for row in rows.iter().filter(|row| row.selected == all_ticked) {
                let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::ToggleBinSelection {
                    object_id: row.id.to_string(),
                }));
            }
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_toggle_bin_row(move |object_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::ToggleBinSelection {
                object_id: object_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_restore_selected_bin(move || {
            // Only the ticked rows that are on the page, so a search never acts on hidden rows.
            let ids = weak
                .upgrade()
                .map(|win| crate::bin_view::ticked_ids(&win))
                .unwrap_or_default();
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::RestoreFromBin { ids }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_purge_selected_bin(move || {
            // Only the ticked rows that are on the page, so a search never acts on hidden rows.
            let ids = weak
                .upgrade()
                .map(|win| crate::bin_view::ticked_ids(&win))
                .unwrap_or_default();
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::PurgeFromBin { ids }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_restore_bin_one(move |object_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::RestoreFromBin {
                ids: vec![object_id.to_string()],
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_purge_bin_one(move |object_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::PurgeFromBin {
                ids: vec![object_id.to_string()],
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_set_sidebar_mode(move |mode| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetSidebarMode {
                mode: mode.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_open_bento(move |bento_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::OpenBento {
                bento_id: bento_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_bento_from_open(move || {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::BentoFromOpenObject));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_bento_from_drop(move |object_id| {
            let id = object_id.to_string();
            if id.is_empty() {
                return;
            }
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::BentoFromDrop {
                object_id: id,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_cycle_bento_layout(move |bento_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::CycleBentoLayout {
                bento_id: bento_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_set_bento_layout(move |bento_id, kind| {
            let Some(kind) = ui_bridge::sidebar::BentoKind::parse(&kind) else {
                return;
            };
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetBentoLayout {
                bento_id: bento_id.to_string(),
                kind,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_remove_bento(move |bento_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::RemoveBento {
                id: bento_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_toggle_bentos_edit(move || {
            let open = weak
                .upgrade()
                .map(|win| !win.global::<SidebarUiBridge>().get_bentos_edit_open())
                .unwrap_or(true);
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetBentosEditOpen { open }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_close_bentos_edit(move || {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetBentosEditOpen {
                open: false,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_move_sidebar_section(move |source_id, target_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::MoveSidebarSection {
                source_id: source_id.to_string(),
                target_id: target_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_set_section_hidden(move |section_id, hidden| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetSidebarSectionHidden {
                section_id: section_id.to_string(),
                hidden,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_set_rail_type_shown(move |type_key, shown| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::SetRailTypeShown {
                type_key: type_key.to_string(),
                shown,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_move_sidebar_bento(move |source_id, target_id| {
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::MoveSidebarBento {
                source_id: source_id.to_string(),
                target_id: target_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_request_delete_space(move || {
            let space_id = weak
                .upgrade()
                .map(|win| win.global::<SidebarUiBridge>().get_space_id().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "space-personal-vault".into());
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::DeleteSpace {
                space_id,
                confirm: false,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_confirm_delete_space(move |typed_name| {
            let space_id = weak
                .upgrade()
                .map(|win| win.global::<SidebarUiBridge>().get_space_id().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "space-personal-vault".into());
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::DeleteSpaceNamed {
                space_id,
                typed_name: typed_name.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_drop_blocks(move |target_object_id, block_ids_csv| {
            let ids = block_ids_csv
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>();
            let _ = tx.try_send(UiIntent::Sidebar(SidebarIntent::DropBlocks {
                target_object_id: target_object_id.to_string(),
                block_ids: ids,
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_open_object(move |object_id| {
            let _ = tx.try_send(UiIntent::OpenObject {
                object_id: object_id.to_string(),
            });
        });
    }
    {
        let tx = intent_tx.clone();
        bridge.on_select_type(move |type_key| {
            let _ = tx.try_send(UiIntent::SelectTypeSet {
                type_key: type_key.to_string(),
            });
        });
    }
    // SHL.CFL.410.501.DSK — Space rail conflict card pick, defer, and apply.
    {
        let weak = window.as_weak();
        bridge.on_conflict_pick(move |index| {
            if let Some(win) = weak.upgrade() {
                win.global::<SidebarUiBridge>()
                    .set_conflict_selected_branch(index);
            }
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_conflict_defer(move || {
            if let Some(win) = weak.upgrade() {
                win.global::<SidebarUiBridge>().set_conflict_open(false);
            }
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_conflict_apply(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let sb = win.global::<SidebarUiBridge>();
            let selected = sb.get_conflict_selected_branch();
            let chosen = match selected {
                0 => {
                    let raw = sb.get_conflict_branch_0_value().to_string();
                    if raw.is_empty() {
                        sb.get_conflict_branch_0().to_string()
                    } else {
                        raw
                    }
                }
                1 => {
                    let raw = sb.get_conflict_branch_1_value().to_string();
                    if raw.is_empty() {
                        sb.get_conflict_branch_1().to_string()
                    } else {
                        raw
                    }
                }
                _ => return,
            };
            let obj_id = sb.get_conflict_object_id().to_string();
            let prop_key = sb.get_conflict_property_key().to_string();
            if !obj_id.is_empty() && !prop_key.is_empty() {
                let _ = tx.try_send(UiIntent::UpdateObjectProperty {
                    object_id: obj_id,
                    prop_key,
                    prop_type: sb.get_conflict_property_type().to_string(),
                    value: chosen,
                    is_public: sb.get_conflict_is_public(),
                });
            }
            sb.set_conflict_open(false);
        });
    }
}
