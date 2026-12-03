//! Dewey: `CVS.QRY.280.201.DSK` — manual order clears conflicting sorts.

#[path = "support/views43.rs"]
mod support;

use support::{boot_views, click_value, drive_views, seed_tasks, settle, views_of};

pub fn cvs_qry_280_201_manual_order_clears_conflicting_sort_and_empty_sorts_last() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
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
            let mut ids = support::all_row_ids(&window);
            ids.reverse();
            support::set_selected_ids_csv(&window, &ids.join(","));
            click_value(&window, "CVS.QRY.280.201.DSK", "manual").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            if let Ok(prompt) = support::accessible_value(&window, "CVS.QRY.280.201.DSK") {
                if prompt.contains("clear-sort-prompt") || prompt == "manual" {
                    click_value(&window, "CVS.QRY.280.201.DSK", "clear-sort-prompt")
                        .await
                        .ok();
                    support::invoke_confirm_manual(&window, &ids.join(","));
                    settle(&window, &vault, &session, &intent_rx).await;
                }
            }
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            if !view.sorts.is_empty() {
                return Err(format!(
                    "sorts should clear for manual order: {:?}",
                    view.sorts
                ));
            }
            if view.manual_order.is_empty() {
                return Err("manual order empty".into());
            }
            Ok(())
        },
    );
}
