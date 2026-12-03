//! Dewey: `SHL.SPC.250.101.DSK` — sidebar switches between a widget board and a compact link list.

#[path = "support/sprint19.rs"]
mod sprint19;

use slint::ComponentHandle;
use sprint19::{accessible_value, boot_vault, click_label, drive_shell, label_count, wait_until};

#[test]
fn shl_spc_250_101_sidebar_widget_board_or_compact_links() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|_| {});
    drive_shell(boot, |window| async move {
        let mode = accessible_value(&window, "SHL.SPC.250.101.DSK#button")?;
        if mode != "widgets" {
            return Err(format!("sidebar opened in {mode}"));
        }
        if label_count(&window, "SHL.SPC.250.101.DSK@widget-board") != 1 {
            return Err("widget board was hidden".into());
        }
        if label_count(&window, "SHL.SPC.250.101.DSK@compact-list") != 0 {
            return Err("compact list was showing on the widget board".into());
        }

        click_label(&window, "SHL.SPC.250.101.DSK#button").await?;
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let compact = wait_until(|| bridge.get_s19_sidebar_mode().as_str() == "compact_links").await;
        if !compact {
            return Err(format!(
                "mode stayed {}",
                bridge.get_s19_sidebar_mode()
            ));
        }
        if accessible_value(&window, "SHL.SPC.250.101.DSK#button")? != "compact_links" {
            return Err("switch value did not follow the compact list".into());
        }
        if label_count(&window, "SHL.SPC.250.101.DSK@compact-list") != 1
            || label_count(&window, "SHL.SPC.250.101.DSK@widget-board") != 0
        {
            return Err("compact link list did not replace the widget board".into());
        }

        click_label(&window, "SHL.SPC.250.101.DSK#button").await?;
        let widgets = wait_until(|| bridge.get_s19_sidebar_mode().as_str() == "widgets").await;
        if !widgets {
            return Err(format!(
                "mode stayed {}",
                bridge.get_s19_sidebar_mode()
            ));
        }
        if label_count(&window, "SHL.SPC.250.101.DSK@widget-board") != 1 {
            return Err("widget board did not return".into());
        }
        Ok(())
    });
}
