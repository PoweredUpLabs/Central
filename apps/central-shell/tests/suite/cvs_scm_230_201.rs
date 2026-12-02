//! Dewey: `CVS.SCM.230.201.DSK` — URL, email, phone, checkbox, files, date with or
//! without a time, and object links limited to chosen types.

#[path = "support/sprint16.rs"]
mod sprint16;

use std::sync::{Arc, Mutex};

use db_core::{PropertyFormat, VaultManager};
use sprint16::{accessible_value, click_label, drive_sprint16};

pub fn cvs_scm_230_201_property_formats() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_sprint16(vault, |window| async move {
        click_label(&window, "CVS.SCM.230.201.DSK").await?;
        let value = accessible_value(&window, "CVS.SCM.230.201.DSK")?;
        let expected = "url:https://central.local|email:ada@central.local|phone:+13125550100|checkbox:true|files:brief.pdf|date:1767225600000:notime|datetime:1767229200000:time|objects:task|linked:task|rejected:note";
        if value != expected {
            return Err(format!("formats value was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let due = vault
        .library_property("space-personal-vault", "due_on")
        .expect("due")
        .expect("due property");
    assert_eq!(due.format, PropertyFormat::Date);
    assert!(!due.date_includes_time);
    let starts = vault
        .library_property("space-personal-vault", "starts_at")
        .expect("starts")
        .expect("starts property");
    assert!(starts.date_includes_time);
    let related = vault
        .library_property("space-personal-vault", "related_task")
        .expect("related")
        .expect("related property");
    assert_eq!(related.format, PropertyFormat::Objects);
    assert_eq!(related.relation_type_keys, vec!["task".to_string()]);
}
