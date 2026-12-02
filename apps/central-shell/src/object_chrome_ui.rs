//! Sprint 57 — object chrome wiring on the user vault (no demo document path).

use crate::sprint15::{bind_chrome_view, chrome_payload, wire_sprint15_callbacks};
use crate::{CentralWin11Shell, Sprint15Chrome, TemplatesUiBridge};
use db_core::ChromeView;
use slint::{ComponentHandle, SharedString};
use ui_bridge::{Cover as TemplateCover, TemplateIntent, UiIntent};

pub use crate::sprint15::{
    bind_chrome_view as bind_object_chrome_view, chrome_payload as object_chrome_payload,
};

pub fn wire_object_chrome_ui(
    window: &CentralWin11Shell,
    intent_tx: tokio::sync::mpsc::Sender<UiIntent>,
) {
    wire_sprint15_callbacks(window, intent_tx.clone());

    let chrome = window.global::<Sprint15Chrome>();
    let tx = intent_tx;
    let weak = window.as_weak();
    chrome.on_apply_header_chrome(move || {
        let Some(win) = weak.upgrade() else { return };
        let chrome = win.global::<Sprint15Chrome>();
        let templates = win.global::<TemplatesUiBridge>();
        let object_id = templates.get_chrome_object_id().to_string();
        if object_id.is_empty() {
            return;
        }
        let icon = chrome.get_icon_draft().to_string();
        let description = chrome.get_description_draft().to_string();
        let cover_source = chrome.get_cover_draft().to_string();
        let focal = chrome.get_focal_draft().to_string();
        let (focal_x, focal_y) = TemplateCover::parse_focal(&focal);
        let cover = if cover_source.is_empty() {
            None
        } else {
            Some(TemplateCover {
                source: cover_source,
                focal_x,
                focal_y,
            })
        };
        // Keep TemplatesUiBridge drafts aligned before the intent lands.
        templates.set_chrome_icon(SharedString::from(icon.as_str()));
        templates.set_chrome_description(SharedString::from(description.as_str()));
        templates.set_chrome_cover(SharedString::from(chrome.get_cover_draft().to_string()));
        templates.set_chrome_focal(SharedString::from(focal.as_str()));
        templates.set_chrome_full_width(chrome.get_full_width_draft());
        let _ = tx.try_send(UiIntent::Template(TemplateIntent::ApplyChrome {
            object_id,
            icon: if icon.is_empty() { None } else { Some(icon) },
            cover,
            description: if description.is_empty() {
                None
            } else {
                Some(description)
            },
            full_width: chrome.get_full_width_draft(),
        }));
    });
}

pub fn bind_chrome_and_templates(window: &CentralWin11Shell, view: &ChromeView) {
    bind_chrome_view(&window.global::<Sprint15Chrome>(), view);
    let templates = window.global::<TemplatesUiBridge>();
    if !view.object_id.is_empty() {
        templates.set_chrome_object_id(SharedString::from(view.object_id.as_str()));
    }
    // cover_line format: cover:SOURCE@FOCAL;icon:ICON
    if let Some((cover_part, icon_part)) = view.cover_line.split_once(";icon:") {
        let cover_raw = cover_part.strip_prefix("cover:").unwrap_or(cover_part);
        if let Some((source, focal)) = cover_raw.split_once('@') {
            templates.set_chrome_cover(SharedString::from(source));
            templates.set_chrome_focal(SharedString::from(focal));
            window
                .global::<Sprint15Chrome>()
                .set_cover_draft(SharedString::from(source));
            window
                .global::<Sprint15Chrome>()
                .set_focal_draft(SharedString::from(focal));
        }
        templates.set_chrome_icon(SharedString::from(icon_part));
        window
            .global::<Sprint15Chrome>()
            .set_icon_draft(SharedString::from(icon_part));
    }
}
