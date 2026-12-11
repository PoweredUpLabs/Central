//! Dewey: `CVS.QRY.120.201.DSK` — two sort rules order the grid.

#[path = "support/views43.rs"]
mod support;

use support::{
    accessible_value, boot_views, click_value, drive_views, query_titles, seed_tasks,
    set_draft_sort, settle, views_of, VIEW_ID,
};

pub fn cvs_qry_120_201_two_sorts_order_the_grid() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            set_draft_sort(&window, "status", false);
            click_value(&window, "CVS.QRY.120.201.DSK", "add|status").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            set_draft_sort(&window, "due_date", true);
            click_value(&window, "CVS.QRY.120.201.DSK", "add|due_date").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let label = accessible_value(&window, "CVS.QRY.120.201.DSK")?;
            if !label.contains("status") || !label.contains("due_date") {
                return Err(format!("sort editor value missing rules: {label}"));
            }

            let views = views_of(&vault.borrow(), &owner_id);
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing view")?;
            if view.sorts.len() < 2 {
                return Err(format!("expected two sorts, got {:?}", view.sorts));
            }
            if view.sorts[0].property_key != "status" || view.sorts[0].descending {
                return Err(format!("first sort {:?}", view.sorts[0]));
            }
            if view.sorts[1].property_key != "due_date" || !view.sorts[1].descending {
                return Err(format!("second sort {:?}", view.sorts[1]));
            }

            let titles = query_titles(&vault.borrow(), &owner_id, &view_id);
            if titles.len() < 5 {
                return Err(format!("expected rows, got {titles:?}"));
            }
            let first_five: Vec<String> = titles.into_iter().take(5).collect();
            let expected = query_titles(&vault.borrow(), &owner_id, VIEW_ID);
            let expected_five: Vec<String> = expected.into_iter().take(5).collect();
            if first_five != expected_five {
                return Err(format!("grid order {first_five:?} != {expected_five:?}"));
            }
            Ok(())
        },
    );
}
