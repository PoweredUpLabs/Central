//! Dewey: `CVS.QRY.240.301.DSK` — gallery size, cover, fit, icon visibility.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{
    accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_bridge, views_of,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_240_301_gallery_options() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Gallery,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            let bridge = views_bridge(&window);
            bridge.set_draft_gallery_cover("cover".into());
            bridge.set_draft_gallery_size("L".into());
            bridge.set_draft_gallery_fit("fill".into());
            bridge.set_draft_gallery_show_icon(false);
            // The drawing (#457) has no apply button; call what it called.
            bridge.invoke_set_gallery_opts();
            settle(&window, &vault, &session, &intent_rx).await;

            let views = views_of(&vault.borrow(), &owner_id);
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing view")?;
            if view.cover_property.as_deref() != Some("cover") {
                return Err(format!("cover {:?}", view.cover_property));
            }
            if !matches!(view.card_size, db_core::CardSize::L) {
                return Err(format!("size {:?}", view.card_size));
            }
            let s = session.borrow().clone();
            if s.gallery_fit != "fill" || s.gallery_show_icon {
                return Err(format!(
                    "session fit={} show_icon={}",
                    s.gallery_fit, s.gallery_show_icon
                ));
            }
            let label = accessible_value(&window, "CVS.QRY.240.103.DSK")?;
            if !label.contains("L") || !label.contains("fill") || !label.contains("no-icon") {
                return Err(format!("gallery opts label {label}"));
            }
            // Cards without cover publish has_cover=false → placeholder.
            if !s.cards_json.contains("\"has_cover\":false") {
                return Err(format!("expected placeholder card in {}", s.cards_json));
            }
            Ok(())
        },
    );
}
