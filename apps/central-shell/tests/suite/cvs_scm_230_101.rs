//! Dewey: `CVS.SCM.230.101.DSK` — property library screen: format, colored options,
//! allowed target types, and which objects use the property.

#[path = "support/sprint16.rs"]
mod sprint16;

use std::sync::{Arc, Mutex};

use db_core::{LibraryPropertyDraft, ObjectType, PropertyFormat, SelectOptionPill, VaultManager};
use sprint16::{accessible_value, click_label, drive_sprint16};

pub fn cvs_scm_230_101_property_library_screen() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    vault
        .define_library_property(
            space,
            LibraryPropertyDraft {
                name: "Stage".to_string(),
                format: PropertyFormat::Select,
                options: vec![
                    SelectOptionPill {
                        option_id: "opt-open".to_string(),
                        name: "Open".to_string(),
                        color_token: "green".to_string(),
                    },
                    SelectOptionPill {
                        option_id: "opt-done".to_string(),
                        name: "Done".to_string(),
                        color_token: "blue".to_string(),
                    },
                ],
                date_includes_time: false,
                relation_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["task".to_string(), "note".to_string()],
            },
        )
        .expect("stage");
    let alpha = vault
        .create_object(space, ObjectType::Task, "Alpha", None)
        .expect("alpha");
    let beta = vault
        .create_object(space, ObjectType::Task, "Beta", None)
        .expect("beta");
    vault
        .create_object(space, ObjectType::Task, "Gamma", None)
        .expect("gamma");
    vault
        .set_object_property(&alpha.id, "stage", "select", "Open", true)
        .expect("alpha stage");
    vault
        .set_object_property(&beta.id, "stage", "select", "Done", true)
        .expect("beta stage");

    let vault = Arc::new(Mutex::new(vault));
    drive_sprint16(vault, |window| async move {
        click_label(&window, "CVS.SCM.230.101.DSK").await?;
        let value = accessible_value(&window, "CVS.SCM.230.101.DSK")?;
        let expected = "format:select|options:Done#blue,Open#green|types:note,task|objects:Alpha,Beta|refreshed:true";
        if value != expected {
            return Err(format!("library value was {value}"));
        }
        Ok(())
    });
}
