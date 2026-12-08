//! Sprint 15 object chrome bindings. The Slint file owns the widgets.
//! Vault reads stay on `VaultManager::query_objects`.

use crate::{CentralWin11Shell, Sprint15Chrome};
use db_core::ChromeView;
use slint::{ComponentHandle, SharedString};
use ui_bridge::UiIntent;

pub fn bind_chrome_view(chrome: &Sprint15Chrome, view: &ChromeView) {
    chrome.set_layout_catalog(SharedString::from(view.layout_catalog.as_str()));
    chrome.set_settings_line(SharedString::from(view.settings_line.as_str()));
    chrome.set_placements(SharedString::from(view.placements.as_str()));
    chrome.set_defaults_line(SharedString::from(view.defaults_line.as_str()));
    chrome.set_layout_choice_line(SharedString::from(view.layout_choice_line.as_str()));
    chrome.set_featured_line(SharedString::from(view.featured_line.as_str()));
    chrome.set_sidebar_groups(SharedString::from(view.sidebar_groups.as_str()));
    chrome.set_menu_actions(SharedString::from(view.menu_actions.as_str()));
    chrome.set_allow_open_layout(view.allow_open_layout);
    chrome.set_allow_duplicate(view.allow_duplicate);
    chrome.set_allow_copy_link(view.allow_copy_link);
    chrome.set_allow_save_template(view.allow_save_template);
    chrome.set_allow_publish(view.allow_publish);
    chrome.set_allow_history(view.allow_history);
    chrome.set_allow_restore(view.allow_restore);
    chrome.set_stable_link(SharedString::from(view.stable_link.as_str()));
    chrome.set_duplicate_proof(SharedString::from(view.duplicate_proof.as_str()));
    chrome.set_template_proof(SharedString::from(view.template_proof.as_str()));
    chrome.set_publish_proof(SharedString::from(view.publish_proof.as_str()));
    chrome.set_history_line(SharedString::from(view.history_line.as_str()));
    chrome.set_restore_proof(SharedString::from(view.restore_proof.as_str()));
    chrome.set_create_line(SharedString::from(view.create_line.as_str()));
    chrome.set_cover_line(SharedString::from(view.cover_line.as_str()));
}

pub fn chrome_payload(action: &str, chrome: &Sprint15Chrome) -> String {
    match action {
        "create" => serde_json::json!({
            "attempt": chrome.get_create_attempt().to_string(),
            "type_key": chrome.get_pending_type().to_string(),
            "template_id": chrome.get_pending_template().to_string(),
            "title": "Untitled",
        })
        .to_string(),
        "save-settings" => serde_json::json!({
            "type_key": chrome.get_focus_type().to_string(),
            "draft": chrome.get_settings_draft().to_string(),
        })
        .to_string(),
        "assign-zones" => serde_json::json!({
            "type_key": chrome.get_focus_type().to_string(),
            "draft": chrome.get_placement_draft().to_string(),
        })
        .to_string(),
        "set-defaults" => serde_json::json!({
            "type_key": chrome.get_focus_type().to_string(),
            "draft": chrome.get_defaults_draft().to_string(),
        })
        .to_string(),
        "choose-layout" => serde_json::json!({
            "layout": chrome.get_layout_draft().to_string(),
        })
        .to_string(),
        "set-cover" => serde_json::json!({
            "source": chrome.get_cover_draft().to_string(),
            "focal": chrome.get_focal_draft().to_string(),
        })
        .to_string(),
        _ => "{}".to_string(),
    }
}

pub fn wire_sprint15_callbacks(
    window: &CentralWin11Shell,
    intent_tx: tokio::sync::mpsc::Sender<UiIntent>,
) {
    let chrome = window.global::<Sprint15Chrome>();
    let tx = intent_tx.clone();
    let weak = window.as_weak();
    chrome.on_refresh(move || {
        let Some(win) = weak.upgrade() else { return };
        let payload = chrome_payload("refresh", &win.global::<Sprint15Chrome>());
        let _ = tx.try_send(UiIntent::ObjectChrome {
            action: "refresh".to_string(),
            payload,
        });
    });
    bind_named(&chrome, window, &intent_tx, "commit_create", "create");
    bind_named(
        &chrome,
        window,
        &intent_tx,
        "save_settings",
        "save-settings",
    );
    bind_named(&chrome, window, &intent_tx, "assign_zones", "assign-zones");
    bind_named(&chrome, window, &intent_tx, "set_defaults", "set-defaults");
    bind_named(
        &chrome,
        window,
        &intent_tx,
        "choose_layout",
        "choose-layout",
    );
    bind_named(&chrome, window, &intent_tx, "duplicate", "duplicate");
    bind_named(&chrome, window, &intent_tx, "copy_link", "copy-link");
    bind_named(
        &chrome,
        window,
        &intent_tx,
        "save_template",
        "save-template",
    );
    bind_named(&chrome, window, &intent_tx, "publish", "publish");
    bind_named(&chrome, window, &intent_tx, "restore", "restore");
    bind_named(&chrome, window, &intent_tx, "set_cover", "set-cover");
}

fn bind_named(
    chrome: &Sprint15Chrome,
    window: &CentralWin11Shell,
    intent_tx: &tokio::sync::mpsc::Sender<UiIntent>,
    slot: &str,
    action: &'static str,
) {
    let tx = intent_tx.clone();
    let weak = window.as_weak();
    let send = move || {
        let Some(win) = weak.upgrade() else { return };
        let payload = chrome_payload(action, &win.global::<Sprint15Chrome>());
        let _ = tx.try_send(UiIntent::ObjectChrome {
            action: action.to_string(),
            payload,
        });
    };
    match slot {
        "commit_create" => chrome.on_commit_create(send),
        "save_settings" => chrome.on_save_settings(send),
        "assign_zones" => chrome.on_assign_zones(send),
        "set_defaults" => chrome.on_set_defaults(send),
        "choose_layout" => chrome.on_choose_layout(send),
        "duplicate" => chrome.on_duplicate(send),
        "copy_link" => chrome.on_copy_link(send),
        "save_template" => chrome.on_save_template(send),
        "publish" => chrome.on_publish(send),
        "restore" => chrome.on_restore(send),
        "set_cover" => chrome.on_set_cover(send),
        _ => {}
    }
}
