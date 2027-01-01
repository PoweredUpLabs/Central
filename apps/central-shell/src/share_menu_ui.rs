//! Home Share menu B (#1135) — copy link and honest coming-soon notices.

use crate::{CentralShell, CentralUiBridge};
use slint::{ComponentHandle, SharedString};

const COMING_SOON_MATRIX: &str =
    "Coming soon — changing permission cells in this dialog is not wired yet.";
const COMING_SOON_INVITE: &str =
    "Coming soon — sharing with a person from Set permissions is not wired yet.";

pub fn wire_share_menu_ui(window: &CentralShell) {
    let bridge = window.global::<CentralUiBridge>();

    {
        let weak = window.as_weak();
        bridge.on_share_copy_link(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            copy_object_link(&win);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_share_flow_notice_dismiss(move || {
            if let Some(win) = weak.upgrade() {
                win.global::<CentralUiBridge>()
                    .set_share_flow_notice_open(false);
            }
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_share_permission_matrix_change(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            show_notice(&win, COMING_SOON_MATRIX);
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_share_set_permissions_share_submit(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            show_notice(&win, COMING_SOON_INVITE);
        });
    }
}

pub fn refresh_share_copy_link(window: &CentralShell) {
    let bridge = window.global::<CentralUiBridge>();
    let id = bridge.get_active_object().id.to_string();
    let url = if id.is_empty() {
        String::new()
    } else {
        format!("central://object/{id}")
    };
    bridge.set_share_copy_link_url(SharedString::from(url.as_str()));
}

fn copy_object_link(window: &CentralShell) {
    let bridge = window.global::<CentralUiBridge>();
    refresh_share_copy_link(window);
    let url = bridge.get_share_copy_link_url().to_string();
    if url.is_empty() {
        return;
    }
    if let Ok(mut clipboard) = arboard::Clipboard::new() {
        if clipboard.set_text(&url).is_ok() {
            bridge.set_share_trigger_label(SharedString::from(url.as_str()));
        }
    }
}

fn show_notice(window: &CentralShell, message: &str) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_share_flow_notice_text(SharedString::from(message));
    bridge.set_share_flow_notice_open(true);
}
