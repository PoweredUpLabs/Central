//! Dewey: `CVS.SCM.220.203.DSK` — stamp the source template and its version, show it
//! read-only, and copy current template values forward when the version is newer.

#[path = "support/sprint16.rs"]
mod sprint16;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use db_core::{PropertyValue, VaultManager};
use sprint16::{accessible_value, click_label, drive_sprint16};

fn notes(value: &str) -> BTreeMap<String, PropertyValue> {
    let mut content = BTreeMap::new();
    content.insert("notes".to_string(), PropertyValue::Text(value.to_string()));
    content
}

pub fn cvs_scm_220_203_stamp_readonly_and_copy_newer_template_values() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let template = vault
        .create_type_template(space, "task", "Standup", notes("old"), true)
        .expect("template");
    let created = vault
        .create_object_from_type_template(space, &template.id, Some("From template"))
        .expect("stamped object");
    vault
        .revise_type_template(&template.id, notes("new"))
        .expect("newer template");

    let vault = Arc::new(Mutex::new(vault));
    let vault_after = vault.clone();
    let object_id = created.id.clone();
    drive_sprint16(vault, |window| async move {
        click_label(&window, "CVS.SCM.220.203.DSK").await?;
        let value = accessible_value(&window, "CVS.SCM.220.203.DSK")?;
        let expected = "readonly:true|template:Standup|stamped:2|current:2|newer:false|notes:new";
        if value != expected {
            return Err(format!("stamp value was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let stored = vault
        .get_object(&object_id)
        .expect("read")
        .expect("stamped object");
    assert_eq!(
        stored
            .public_properties
            .get("notes")
            .and_then(PropertyValue::as_text),
        Some("new")
    );
    let stamp = vault.template_stamp(&object_id).expect("stamp");
    assert_eq!(stamp.stamped_version, 2);
    assert_eq!(stamp.current_version, 2);
    assert!(!stamp.version_is_newer());
}
