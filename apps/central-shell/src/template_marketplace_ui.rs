//! Template Share / marketplace publish UI (#1137) — honest coming-soon notices (Option C).

use crate::{CentralShell, CentralUiBridge};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use tokio::sync::mpsc::Sender;
use ui_bridge::UiIntent;

const COMING_SOON: &str = "Coming soon — Central Network marketplace publishing is not wired yet.";
const COMING_SOON_JOIN: &str = "Coming soon — joining Central Network is not wired yet.";
const COMING_SOON_INVITE: &str = "Coming soon — sharing invites are not wired yet.";

pub fn wire_template_marketplace_ui(window: &CentralShell, _intent_tx: Sender<UiIntent>) {
    let bridge = window.global::<CentralUiBridge>();

    {
        let weak = window.as_weak();
        bridge.on_template_publish_submit(move || {
            let Some(win) = weak.upgrade() else { return };
            show_notice(&win, COMING_SOON);
            let b = win.global::<CentralUiBridge>();
            b.set_template_publish_dialog_open(false);
            b.set_template_share_open(false);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_publish_update(move || {
            let Some(win) = weak.upgrade() else { return };
            show_notice(&win, COMING_SOON);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_publish_unpublish(move || {
            let Some(win) = weak.upgrade() else { return };
            show_notice(&win, COMING_SOON);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_central_network_join_submit(move || {
            let Some(win) = weak.upgrade() else { return };
            show_notice(&win, COMING_SOON_JOIN);
            let b = win.global::<CentralUiBridge>();
            b.set_template_join_network_open(false);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_flow_notice_dismiss(move || {
            if let Some(win) = weak.upgrade() {
                win.global::<CentralUiBridge>()
                    .set_template_flow_notice_open(false);
            }
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_publish_add_suggested_tag(move |tag| {
            let Some(win) = weak.upgrade() else { return };
            add_tag(&win, tag.as_ref());
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_publish_remove_selected_tag(move |tag| {
            let Some(win) = weak.upgrade() else { return };
            remove_tag(&win, tag.as_ref());
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_publish_create_tag_from_draft(move || {
            let Some(win) = weak.upgrade() else { return };
            let draft = win
                .global::<CentralUiBridge>()
                .get_template_publish_tag_draft()
                .to_string();
            add_tag(&win, draft.trim());
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_central_network_username_changed(move |username| {
            let Some(win) = weak.upgrade() else { return };
            let trimmed = username.trim().trim_start_matches('@');
            let status = if trimmed.is_empty() {
                ""
            } else if trimmed.len() < 3
                || trimmed.len() > 32
                || !trimmed
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                "invalid"
            } else if trimmed.eq_ignore_ascii_case("taken") {
                "taken"
            } else {
                "available"
            };
            win.global::<CentralUiBridge>()
                .set_central_network_username_status(SharedString::from(status));
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_share_invite_submit(move || {
            let Some(win) = weak.upgrade() else { return };
            show_notice(&win, COMING_SOON_INVITE);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_template_share_open_permissions(move || {
            let Some(win) = weak.upgrade() else { return };
            let shell = win.global::<CentralUiBridge>();
            shell.set_object_properties_open(true);
            shell.set_active_shared_with_popover_open(true);
        });
    }
}

fn show_notice(window: &CentralShell, message: &str) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_template_flow_notice_text(SharedString::from(message));
    bridge.set_template_flow_notice_open(true);
}

fn add_tag(window: &CentralShell, raw: &str) {
    let tag = raw.trim();
    if tag.is_empty() {
        return;
    }
    let bridge = window.global::<CentralUiBridge>();
    let mut selected = string_list(bridge.get_template_publish_selected_tags());
    if selected.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
        bridge.set_template_publish_tag_draft(SharedString::new());
        return;
    }
    let mut suggested = string_list(bridge.get_template_publish_suggested_tags());
    suggested.retain(|t| !t.eq_ignore_ascii_case(tag));
    selected.push(tag.to_string());
    bridge.set_template_publish_selected_tags(to_string_model(&selected));
    bridge.set_template_publish_suggested_tags(to_string_model(&suggested));
    bridge.set_template_publish_tag_draft(SharedString::new());
}

fn remove_tag(window: &CentralShell, raw: &str) {
    let tag = raw.trim();
    let bridge = window.global::<CentralUiBridge>();
    let mut selected = string_list(bridge.get_template_publish_selected_tags());
    selected.retain(|t| !t.eq_ignore_ascii_case(tag));
    bridge.set_template_publish_selected_tags(to_string_model(&selected));
}

fn string_list(model: ModelRc<SharedString>) -> Vec<String> {
    (0..model.row_count())
        .filter_map(|row| model.row_data(row).map(|s| s.to_string()))
        .collect()
}

fn to_string_model(tags: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        tags.iter()
            .map(|t| SharedString::from(t.as_str()))
            .collect::<Vec<_>>(),
    ))
}
