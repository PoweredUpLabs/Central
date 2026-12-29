//! Sprint 57 — wire `TemplatesUiBridge` ↔ `UiIntent::Template`.

use crate::{
    sync_rows, CentralShell, CentralUiBridge, TemplatesUiBridge, UiTemplateCard,
    UiTemplatePickerRow,
};
use db_core::BLANK_TEMPLATE_START;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use ui_bridge::{
    refresh_picker, Cover as TemplateCover, Prefill, TemplateIntent, TemplatePickerRow,
    TemplatesSession, UiIntent, UiViewportSnapshot,
};

pub fn publish_templates_session(window: &CentralShell, snapshot: &UiViewportSnapshot) {
    publish_session(window, &snapshot.templates_session);
    let bridge = window.global::<TemplatesUiBridge>();
    bridge.set_type_templates(sync_rows(
        bridge.get_type_templates(),
        snapshot
            .ui_type_templates
            .iter()
            .map(to_slint_template)
            .collect(),
        |left, right| left.id == right.id,
    ));
    let open = snapshot
        .active_object_card
        .as_ref()
        .filter(|card| card.id == snapshot.template_picker_object_id);
    bridge.set_inline_type_key(open.map_or("", |card| card.type_key.as_str()).into());
    bridge.set_inline_object_id(open.map_or("", |card| card.id.as_str()).into());
}

pub(crate) fn to_slint_template(card: &ui_bridge::UiTemplateCard) -> UiTemplateCard {
    UiTemplateCard {
        id: card.id.as_str().into(),
        name: card.name.as_str().into(),
        target_type: card.target_type.as_str().into(),
        block_preview: card.block_preview.as_str().into(),
    }
}

/// The inline picker's cards (`CVS.SCM.400.101`): the type's templates, then Blank
/// (`CVS.SCM.400.102`), each kept while its name holds `query`.
pub fn picker_cards(
    templates: impl Iterator<Item = UiTemplateCard>,
    type_key: &str,
    query: &str,
) -> Vec<UiTemplateCard> {
    let query = query.trim().to_lowercase();
    let blank = UiTemplateCard {
        id: BLANK_TEMPLATE_START.into(),
        name: "Blank".into(),
        target_type: type_key.into(),
        block_preview: SharedString::new(),
    };
    templates
        .filter(|card| card.target_type == type_key)
        .chain([blank])
        .filter(|card| card.name.to_lowercase().contains(&query))
        .collect()
}

pub fn publish_picker_rows(window: &CentralShell, rows: &[TemplatePickerRow]) {
    let mapped = rows
        .iter()
        .map(|row| UiTemplatePickerRow {
            id: SharedString::from(row.id.as_str()),
            label: SharedString::from(row.label.as_str()),
            editable: row.editable,
            inherited_name: SharedString::from(row.inherited_name.as_str()),
            locked: row.locked,
        })
        .collect::<Vec<_>>();
    window
        .global::<TemplatesUiBridge>()
        .set_picker_rows(ModelRc::new(VecModel::from(mapped)));
}

pub fn wire_templates_ui(window: &CentralShell, intent_tx: tokio::sync::mpsc::Sender<UiIntent>) {
    let bridge = window.global::<TemplatesUiBridge>();

    bridge.on_cards_for(|templates, type_key, query| {
        ModelRc::new(VecModel::from(picker_cards(
            templates.iter(),
            &type_key,
            &query,
        )))
    });
    {
        let tx = intent_tx.clone();
        bridge.on_start_from(move |object_id, template_id| {
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::StartFrom {
                object_id: object_id.to_string(),
                template_id: template_id.to_string(),
            }));
        });
    }
    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_new_for_type(move |type_key| {
            let Some(win) = weak.upgrade() else { return };
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::NewForType {
                space_id: win.global::<CentralUiBridge>().get_active_space_id().into(),
                type_key: type_key.to_string(),
            }));
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_refresh_picker(move || {
            // Intent-channel path refreshes from the next snapshot publish.
            let _ = weak.upgrade();
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_pick_template(move |template_id| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<TemplatesUiBridge>();
            bridge.set_selected_template_id(template_id.clone());
            let object_id = bridge.get_chrome_object_id().to_string();
            if !object_id.is_empty() {
                let _ = tx.try_send(UiIntent::Template(TemplateIntent::SwitchUntilEdit {
                    object_id,
                    template_id: template_id.to_string(),
                }));
            }
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_set_default(move |template_id| {
            let Some(win) = weak.upgrade() else { return };
            let type_id = win.global::<TemplatesUiBridge>().get_type_id().to_string();
            let template_id = template_id.to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::SetDefault {
                type_id,
                template_id: if template_id.is_empty() {
                    None
                } else {
                    Some(template_id)
                },
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_lock_template(move |locked| {
            let Some(win) = weak.upgrade() else { return };
            let template_id = win
                .global::<TemplatesUiBridge>()
                .get_selected_template_id()
                .to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::Lock {
                template_id,
                locked,
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_save_editor_body(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<TemplatesUiBridge>();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::EditBody {
                template_id: bridge.get_selected_template_id().to_string(),
                body: bridge.get_editor_body().to_string(),
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_save_editor_label(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<TemplatesUiBridge>();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::SetLabel {
                template_id: bridge.get_selected_template_id().to_string(),
                label: bridge.get_editor_label().to_string(),
                inherited_name: bridge.get_inherited_name().to_string(),
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        bridge.on_use_as_template(move |object_id, label| {
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::CreateFromObject {
                object_id: object_id.to_string(),
                label: label.to_string(),
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_duplicate_template(move || {
            let Some(win) = weak.upgrade() else { return };
            let template_id = win
                .global::<TemplatesUiBridge>()
                .get_selected_template_id()
                .to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::Duplicate {
                template_id,
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_switch_until_edit(move |template_id| {
            let Some(win) = weak.upgrade() else { return };
            let object_id = win
                .global::<TemplatesUiBridge>()
                .get_chrome_object_id()
                .to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::SwitchUntilEdit {
                object_id,
                template_id: template_id.to_string(),
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_mark_user_edit(move || {
            let Some(win) = weak.upgrade() else { return };
            let object_id = win
                .global::<TemplatesUiBridge>()
                .get_chrome_object_id()
                .to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::MarkUserEdit {
                object_id,
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_set_view_template(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<TemplatesUiBridge>();
            let prefill = Prefill::parse(&bridge.get_view_prefill());
            let template_raw = bridge.get_view_template_id().to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::SetViewTemplate {
                owner_id: bridge.get_view_owner_id().to_string(),
                view_id: bridge.get_view_id().to_string(),
                template_id: if template_raw.is_empty() {
                    None
                } else {
                    Some(template_raw)
                },
                prefill_name: prefill,
            }));
        });
    }

    {
        let tx = intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_apply_chrome(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<TemplatesUiBridge>();
            let focal = bridge.get_chrome_focal().to_string();
            let (focal_x, focal_y) = TemplateCover::parse_focal(&focal);
            let cover_source = bridge.get_chrome_cover().to_string();
            let cover = if cover_source.is_empty() {
                None
            } else {
                Some(TemplateCover {
                    source: cover_source,
                    focal_x,
                    focal_y,
                })
            };
            let icon = bridge.get_chrome_icon().to_string();
            let description = bridge.get_chrome_description().to_string();
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::ApplyChrome {
                object_id: bridge.get_chrome_object_id().to_string(),
                icon: if icon.is_empty() { None } else { Some(icon) },
                cover,
                description: if description.is_empty() {
                    None
                } else {
                    Some(description)
                },
                full_width: bridge.get_chrome_full_width(),
            }));
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_open_picker(move || {
            if let Some(win) = weak.upgrade() {
                win.global::<TemplatesUiBridge>().set_picker_open(true);
            }
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_open_editor(move || {
            if let Some(win) = weak.upgrade() {
                win.global::<TemplatesUiBridge>().set_editor_open(true);
            }
        });
    }
}

/// Direct vault wiring for headless / suite tests (no intent channel).
pub fn wire_templates_vault(
    window: &CentralShell,
    vault: std::sync::Arc<std::sync::Mutex<db_core::VaultManager>>,
) {
    let bridge = window.global::<TemplatesUiBridge>();

    let refresh = {
        let vault = vault.clone();
        let weak = window.as_weak();
        move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            if let Ok(rows) = refresh_picker(&vault, &mut session) {
                publish_session(&win, &session);
                publish_picker_rows(&win, &rows);
            }
        }
    };

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        let refresh = refresh.clone();
        bridge.on_refresh_picker(move || {
            refresh();
            let _ = (&vault, &weak);
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_pick_template(move |template_id| {
            let Some(win) = weak.upgrade() else { return };
            win.global::<TemplatesUiBridge>()
                .set_selected_template_id(template_id.clone());
            let mut session = session_from_bridge(&win);
            session.selected_template_id = template_id.to_string();
            let vault = vault.lock().expect("vault");
            let _ = ui_bridge::refresh_editor(&vault, &mut session);
            publish_session(&win, &session);
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_lock_template(move |locked| {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::Lock {
                template_id: session.selected_template_id.clone(),
                locked,
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
            if let Ok(rows) = refresh_picker(&vault, &mut session) {
                publish_picker_rows(&win, &rows);
            }
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_save_editor_body(move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::EditBody {
                template_id: session.selected_template_id.clone(),
                body: session.editor_body.clone(),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_save_editor_label(move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::SetLabel {
                template_id: session.selected_template_id.clone(),
                label: session.editor_label.clone(),
                inherited_name: session.inherited_name.clone(),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
            if let Ok(rows) = refresh_picker(&vault, &mut session) {
                publish_picker_rows(&win, &rows);
            }
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_use_as_template(move |object_id, label| {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::CreateFromObject {
                object_id: object_id.to_string(),
                label: label.to_string(),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
            if let Ok(rows) = refresh_picker(&vault, &mut session) {
                publish_picker_rows(&win, &rows);
            }
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_duplicate_template(move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::Duplicate {
                template_id: session.selected_template_id.clone(),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
            if let Ok(rows) = refresh_picker(&vault, &mut session) {
                publish_picker_rows(&win, &rows);
            }
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_switch_until_edit(move |template_id| {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::SwitchUntilEdit {
                object_id: session.chrome_object_id.clone(),
                template_id: template_id.to_string(),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_mark_user_edit(move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let intent = TemplateIntent::MarkUserEdit {
                object_id: session.chrome_object_id.clone(),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_set_view_template(move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let bridge = win.global::<TemplatesUiBridge>();
            let vault = vault.lock().expect("vault");
            let template_raw = bridge.get_view_template_id().to_string();
            let intent = TemplateIntent::SetViewTemplate {
                owner_id: bridge.get_view_owner_id().to_string(),
                view_id: bridge.get_view_id().to_string(),
                template_id: if template_raw.is_empty() {
                    None
                } else {
                    Some(template_raw)
                },
                prefill_name: Prefill::parse(&bridge.get_view_prefill()),
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        bridge.on_apply_chrome(move || {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let focal = TemplateCover::parse_focal(&session.chrome_focal);
            let cover = if session.chrome_cover.is_empty() {
                None
            } else {
                Some(TemplateCover {
                    source: session.chrome_cover.clone(),
                    focal_x: focal.0,
                    focal_y: focal.1,
                })
            };
            let intent = TemplateIntent::ApplyChrome {
                object_id: session.chrome_object_id.clone(),
                icon: if session.chrome_icon.is_empty() {
                    None
                } else {
                    Some(session.chrome_icon.clone())
                },
                cover,
                description: if session.chrome_description.is_empty() {
                    None
                } else {
                    Some(session.chrome_description.clone())
                },
                full_width: session.chrome_full_width,
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_set_default(move |template_id| {
            let Some(win) = weak.upgrade() else { return };
            let mut session = session_from_bridge(&win);
            let vault = vault.lock().expect("vault");
            let template_id = template_id.to_string();
            let intent = TemplateIntent::SetDefault {
                type_id: session.type_id.clone(),
                template_id: if template_id.is_empty() {
                    None
                } else {
                    Some(template_id)
                },
            };
            apply_or_err(&vault, &mut session, &intent);
            publish_session(&win, &session);
        });
    }

    refresh();
}

fn apply_or_err(
    vault: &db_core::VaultManager,
    session: &mut TemplatesSession,
    intent: &TemplateIntent,
) {
    match ui_bridge::apply_template_intent(vault, session, intent) {
        Ok(()) => session.last_error.clear(),
        Err(err) => {
            session.last_error = err.to_string();
            if session.last_result.is_empty() {
                session.last_result = format!("refused:{err}");
            }
        }
    }
}

fn session_from_bridge(window: &CentralShell) -> TemplatesSession {
    let bridge = window.global::<TemplatesUiBridge>();
    TemplatesSession {
        space_id: bridge.get_space_id().to_string(),
        type_key: bridge.get_type_key().to_string(),
        type_id: bridge.get_type_id().to_string(),
        picker_digest: bridge.get_picker_digest().to_string(),
        selected_template_id: bridge.get_selected_template_id().to_string(),
        editor_body: bridge.get_editor_body().to_string(),
        editor_locked: bridge.get_editor_locked(),
        editor_label: bridge.get_editor_label().to_string(),
        inherited_name: bridge.get_inherited_name().to_string(),
        chrome_object_id: bridge.get_chrome_object_id().to_string(),
        chrome_icon: bridge.get_chrome_icon().to_string(),
        chrome_cover: bridge.get_chrome_cover().to_string(),
        chrome_focal: bridge.get_chrome_focal().to_string(),
        chrome_description: bridge.get_chrome_description().to_string(),
        chrome_full_width: bridge.get_chrome_full_width(),
        chrome_digest: bridge.get_chrome_digest().to_string(),
        view_template_digest: bridge.get_view_template_digest().to_string(),
        last_error: bridge.get_last_error().to_string(),
        last_result: bridge.get_last_result().to_string(),
    }
}

fn publish_session(window: &CentralShell, session: &TemplatesSession) {
    let bridge = window.global::<TemplatesUiBridge>();
    bridge.set_space_id(SharedString::from(session.space_id.as_str()));
    bridge.set_type_key(SharedString::from(session.type_key.as_str()));
    bridge.set_type_id(SharedString::from(session.type_id.as_str()));
    bridge.set_picker_digest(SharedString::from(session.picker_digest.as_str()));
    bridge.set_selected_template_id(SharedString::from(session.selected_template_id.as_str()));
    bridge.set_editor_body(SharedString::from(session.editor_body.as_str()));
    bridge.set_editor_locked(session.editor_locked);
    bridge.set_editor_label(SharedString::from(session.editor_label.as_str()));
    bridge.set_inherited_name(SharedString::from(session.inherited_name.as_str()));
    bridge.set_chrome_object_id(SharedString::from(session.chrome_object_id.as_str()));
    bridge.set_chrome_icon(SharedString::from(session.chrome_icon.as_str()));
    bridge.set_chrome_cover(SharedString::from(session.chrome_cover.as_str()));
    bridge.set_chrome_focal(SharedString::from(session.chrome_focal.as_str()));
    bridge.set_chrome_description(SharedString::from(session.chrome_description.as_str()));
    bridge.set_chrome_full_width(session.chrome_full_width);
    bridge.set_chrome_digest(SharedString::from(session.chrome_digest.as_str()));
    bridge.set_view_template_digest(SharedString::from(session.view_template_digest.as_str()));
    bridge.set_last_error(SharedString::from(session.last_error.as_str()));
    bridge.set_last_result(SharedString::from(session.last_result.as_str()));
}
