//! Dewey: `CVS.QRY.210.203.DSK` — the grid's property columns: cells, the column
//! menu (`CVS.TBL.410.101`), width, and the view's Properties list (`CVS.QRY.410.203`).

#[path = "support/views43.rs"]
mod support;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use std::time::Duration;
use support::{
    boot_views, click_value, drive_views, find_by_value, seed_tasks, settle, views_of, wait_ms,
};

pub fn cvs_qry_210_203_table_columns() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 3);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let column = |key: &str| {
                let views = views_of(&vault.borrow(), &owner_id);
                views
                    .iter()
                    .find(|v| v.id == view_id)
                    .and_then(|v| v.columns.iter().find(|c| c.property_key == key).cloned())
                    .ok_or_else(|| format!("no {key} column"))
            };
            let shown = |text: &str| {
                ElementHandle::find_by_element_type_name(&window, "GridCellView")
                    .any(|cell| cell.accessible_value().unwrap_or_default() == text)
            };
            // Each row shows its property values, not only its name.
            for value in ["0", "High", "Urgent"] {
                if !shown(value) {
                    return Err(format!("no cell shows {value:?}"));
                }
            }

            // Width: the header's edge, or Shift and an arrow on the header.
            find_by_value(&window, "CVS.QRY.210.203.DSK", "resize:score")?
                .invoke_accessible_default_action();
            settle(&window, &vault, &session, &intent_rx).await;
            if column("score")?.width != 136 {
                return Err(format!("score width {}", column("score")?.width));
            }

            click_value(&window, "CVS.TBL.410.101.DSK", "column:priority").await?;
            click_value(&window, "CVS.TBL.410.101.DSK", "align:right").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            if !session.borrow().grid_json.contains("\"align\":\"right\"") {
                return Err("priority did not align right".into());
            }

            click_value(&window, "CVS.TBL.410.101.DSK", "column:priority").await?;
            click_value(&window, "CVS.TBL.410.101.DSK", "hide").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            if column("priority")?.visible {
                return Err("priority still visible".into());
            }
            if shown("Urgent") {
                return Err("a hidden column's cell is still shown".into());
            }

            // The view settings list switches it back on.
            // These clicks are direct: the helpers would close the menu in between.
            click_value(&window, "CVS.QRY.120.202.DSK", "menu:view").await?;
            for value in ["submenu:properties", "priority:off"] {
                find_by_value(&window, "CVS.QRY.410.203.DSK", value)?
                    .single_click(PointerEventButton::Left)
                    .await;
                wait_ms(Duration::from_millis(30)).await;
            }
            settle(&window, &vault, &session, &intent_rx).await;
            if !column("priority")?.visible || !shown("Urgent") {
                return Err("Properties did not bring priority back".into());
            }
            Ok(())
        },
    );
}
