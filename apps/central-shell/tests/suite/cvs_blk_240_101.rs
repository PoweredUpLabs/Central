//! Dewey: `CVS.BLK.240.101.DSK` — a file list for the open object.

#[path = "support/sprint19.rs"]
mod sprint19;

use db_core::{ObjectFileSource, ObjectType};
use sprint19::{accessible_value, boot_vault, drive_shell, SPACE};

pub fn cvs_blk_240_101_file_list_for_the_open_object() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|vault| {
        let open = vault
            .create_object(SPACE, ObjectType::Note, "Spec", None)
            .expect("open object");
        let other = vault
            .create_object(SPACE, ObjectType::Note, "Other", None)
            .expect("other object");
        vault.focus_open_object(&open.id).expect("focus");
        vault.set_file_storage_budget(1_000).expect("budget");
        vault
            .attach_offline_file(&open.id, "spec.pdf", b"hello", ObjectFileSource::Paste)
            .expect("spec");
        vault
            .attach_offline_file(&open.id, "clip.bin", &vec![1u8; 20], ObjectFileSource::Drag)
            .expect("clip");
        vault
            .attach_offline_file(&other.id, "secret.bin", b"nope", ObjectFileSource::Paste)
            .expect("secret");
    });
    drive_shell(boot, |window| async move {
        let value = accessible_value(&window, "CVS.BLK.240.101.DSK")?;
        if value != "count:2|clip.bin:sending,spec.pdf:stored" {
            return Err(format!("file list was {value}"));
        }
        Ok(())
    });
}
