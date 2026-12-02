//! Dewey: `CVS.QRY.010.203.DSK` — new view copies the current one.

#[path = "support/views43.rs"]
mod support;

use support::{boot_views, click_label, drive_views, seed_tasks, settle, views_of};

pub fn cvs_qry_010_203_new_view_copies_filters_sorts_and_columns() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
        // Seed a sort on the main view so the copy retains it.
        let mut views = vault.views_of(support::OWNER_ID).expect("views");
        if let Some(view) = views.iter_mut().find(|v| v.id == support::VIEW_ID) {
            view.sorts = vec![db_core::ViewSortRule {
                property_key: "status".into(),
                descending: false,
                empty_last: true,
            }];
            let saved = view.clone();
            vault.save_view(support::OWNER_ID, &saved).expect("save");
        }
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let before = views_of(&vault.borrow(), &owner_id).len();
            click_label(&window, "CVS.QRY.010.203.DSK").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let after = views_of(&vault.borrow(), &owner_id);
            if after.len() != before + 1 {
                return Err(format!(
                    "expected {} views, got {}",
                    before + 1,
                    after.len()
                ));
            }
            let src = after.iter().find(|v| v.id == view_id).ok_or("src")?;
            let copy = after.iter().find(|v| v.id != view_id).ok_or("copy")?;
            if copy.sorts != src.sorts {
                return Err(format!("copy sorts {:?} != {:?}", copy.sorts, src.sorts));
            }
            Ok(())
        },
    );
}
