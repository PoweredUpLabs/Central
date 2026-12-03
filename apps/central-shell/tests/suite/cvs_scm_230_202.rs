//! Dewey: `CVS.SCM.230.202.DSK` — display formats for currency, percent, rating,
//! duration, a date range, and a map point.

#[path = "support/sprint16.rs"]
mod sprint16;

use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use sprint16::{accessible_value, click_label, drive_sprint16};

pub fn cvs_scm_230_202_display_formats() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    drive_sprint16(vault, |window| async move {
        click_label(&window, "CVS.SCM.230.202.DSK").await?;
        let value = accessible_value(&window, "CVS.SCM.230.202.DSK")?;
        let expected = "currency:$12.50|percent:25%|rating:4/5|duration:1h 30m|date_range:2026-01-01 - 2026-01-05|map_point:41.88, -87.63";
        if value != expected {
            return Err(format!("display value was {value}"));
        }
        Ok(())
    });
}
