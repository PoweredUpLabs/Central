//! Dewey: `CVS.QRY.240.103.DSK` — gallery card options.

#[path = "support/views47.rs"]
mod support;

use support::{
    accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_bridge, views_of,
};
use ui_bridge::views::{apply_views_intent, CardSize, CoverFit, ViewsIntent};

pub fn cvs_qry_240_103_gallery_card_options() {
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
                        layout: db_core::ViewLayout::Gallery,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            views_bridge(&window).set_draft_gallery_cover("cover".into());
            views_bridge(&window).set_draft_gallery_size("L".into());
            views_bridge(&window).set_draft_gallery_fit("fill".into());
            views_bridge(&window).set_draft_gallery_show_icon(true);
            // The drawing (#457) has no apply button; call what it called.
            views_bridge(&window).invoke_set_gallery_opts();
            settle(&window, &vault, &session, &intent_rx).await;
            let view = views_of(&vault.borrow(), &owner_id)
                .into_iter()
                .find(|v| v.id == view_id)
                .ok_or("view")?;
            assert!(matches!(view.card_size, db_core::CardSize::L));
            let label = accessible_value(&window, "CVS.QRY.240.103.DSK")?;
            if !(label.contains("L") && label.contains("fill") && label.contains("icon")) {
                return Err(format!("options label {label}"));
            }
            let _ = (CardSize::L, CoverFit::Fill);
            Ok(())
        },
    );
}
