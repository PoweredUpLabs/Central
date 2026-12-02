//! Dewey: `CVS.QRY.120.202.DSK` — rename, duplicate, delete, reorder views.

#[path = "support/views43.rs"]
mod support;

use support::{
    boot_views, click_value, drive_views, seed_tasks, set_rename_draft, settle, views_of,
};

pub fn cvs_qry_120_202_view_tab_rename_duplicate_delete_reorder() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            set_rename_draft(&window, "Board A");
            click_value(&window, "CVS.QRY.120.202.DSK", "rename").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let after_rename = views_of(&vault.borrow(), &owner_id);
            let renamed = after_rename
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing after rename")?;
            if renamed.name != "Board A" {
                return Err(format!("rename failed: {}", renamed.name));
            }

            click_value(&window, "CVS.QRY.120.202.DSK", "duplicate").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let after_dup = views_of(&vault.borrow(), &owner_id);
            if after_dup.len() < 2 {
                return Err(format!("duplicate failed: {} views", after_dup.len()));
            }

            click_value(&window, "CVS.QRY.120.202.DSK", "reorder").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let after_reorder = views_of(&vault.borrow(), &owner_id);
            if after_reorder.len() < 2 {
                return Err("reorder lost views".into());
            }

            // Delete one non-last view.
            let delete_id = after_reorder
                .iter()
                .find(|v| v.id != view_id)
                .map(|v| v.id.clone())
                .ok_or("no copy to delete")?;
            support::set_active_view_id(&window, &delete_id);
            click_value(&window, "CVS.QRY.120.202.DSK", "delete").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let after_delete = views_of(&vault.borrow(), &owner_id);
            if after_delete.iter().any(|v| v.id == delete_id) {
                return Err("delete did not remove view".into());
            }

            // Deleting the last view must be refused.
            let last_id = after_delete[0].id.clone();
            support::set_active_view_id(&window, &last_id);
            click_value(&window, "CVS.QRY.120.202.DSK", "delete").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let refused = views_of(&vault.borrow(), &owner_id);
            if refused.len() != 1 {
                return Err(format!(
                    "last view delete should be refused, got {} views",
                    refused.len()
                ));
            }
            Ok(())
        },
    );
}
