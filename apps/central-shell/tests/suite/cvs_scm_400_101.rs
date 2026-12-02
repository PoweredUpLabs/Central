//! Dewey: `CVS.SCM.400.101.DSK` — template picker lists that type’s templates by title
//! and offers the default.

#[path = "support/sprint16.rs"]
mod sprint16;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use db_core::{ObjectType, VaultManager};
use sprint16::{accessible_value, click_label, drive_sprint16};

pub fn cvs_scm_400_101_template_picker_lists_titles_and_default() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let empty = BTreeMap::new();
    vault
        .create_type_template(space, "task", "Weekly", empty.clone(), true)
        .expect("default template");
    vault
        .create_type_template(space, "task", "Standup", empty.clone(), false)
        .expect("standup template");
    vault
        .create_type_template(space, "note", "Diary", empty, true)
        .expect("note template");
    vault
        .create_object(space, ObjectType::Task, "Ship", None)
        .expect("ordinary task");

    let vault = Arc::new(Mutex::new(vault));
    drive_sprint16(vault, |window| async move {
        click_label(&window, "CVS.SCM.400.101.DSK").await?;
        let value = accessible_value(&window, "CVS.SCM.400.101.DSK")?;
        if value != "titles:Standup|Weekly|default:Weekly|offered:Weekly" {
            return Err(format!("picker value was {value}"));
        }
        if value.contains("Diary") || value.contains("Ship") {
            return Err(format!("picker included a non-template row: {value}"));
        }
        Ok(())
    });
}
