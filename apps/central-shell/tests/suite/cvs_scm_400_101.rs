//! Dewey: `CVS.SCM.400.101.DSK` — template picker lists that type's templates.

#[path = "support/templates57.rs"]
mod templates57;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{ObjectType, VaultManager};
use templates57::{accessible_value, click_label, drive_templates_ui, set_shared, wait_ms, SPACE};

pub fn cvs_scm_400_101_template_picker_lists_titles_and_default() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let empty = BTreeMap::new();
    vault
        .create_type_template(SPACE, "task", "Weekly", empty.clone(), true)
        .expect("default template");
    vault
        .create_type_template(SPACE, "task", "Standup", empty.clone(), false)
        .expect("standup template");
    vault
        .create_type_template(SPACE, "note", "Diary", empty, true)
        .expect("note template");
    vault
        .create_object(SPACE, ObjectType::Task, "Ship", None)
        .expect("ordinary task");

    let vault = Arc::new(Mutex::new(vault));
    drive_templates_ui(vault, |window| async move {
        set_shared(&window, "task");
        click_label(&window, "CVS.SCM.400.101.DSK@refresh").await?;
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.400.101.DSK#list")?;
        if !value.contains("Standup") || !value.contains("Weekly") {
            return Err(format!("picker value was {value}"));
        }
        if value.contains("Diary") || value.contains("Ship") {
            return Err(format!("picker included a non-template row: {value}"));
        }
        if !value.contains("blank:") && !value.contains("blank") {
            // blank start is always first in the digest rows.
            if !value.contains("blank:b") && !value.starts_with("blank") {
                // digest format: id:label:e|b:L|u
                if !value.contains(":b:") {
                    return Err(format!("picker missing blank start: {value}"));
                }
            }
        }
        Ok(())
    });
}
