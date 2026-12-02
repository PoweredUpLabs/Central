//! Dewey: `CVS.BLK.240.204.DSK` — attach a file by drag or paste while offline.

#[path = "support/sprint19.rs"]
mod sprint19;

use db_core::{ObjectFileSource, ObjectType};
use slint::ComponentHandle;
use sprint19::{accessible_value, boot_vault, click_label, drive_shell, wait_until, SPACE};

pub fn cvs_blk_240_204_offline_drag_paste_and_retry() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|vault| {
        let open = vault
            .create_object(SPACE, ObjectType::Note, "Packet", None)
            .expect("open object");
        vault.focus_open_object(&open.id).expect("focus");
        vault.set_file_storage_budget(30).expect("budget");
        vault
            .stage_offline_attach(ObjectFileSource::Paste, "readme.txt", b"hello")
            .expect("stage paste");
        vault
            .stage_offline_attach(ObjectFileSource::Drag, "clip.bin", &vec![2u8; 20])
            .expect("stage drag");
        vault
            .stage_offline_attach(ObjectFileSource::Paste, "huge.bin", &vec![3u8; 100])
            .expect("stage limited");
        vault.stage_storage_budget(10_000).expect("stage budget");
    });
    drive_shell(boot, |window| async move {
        let bridge = window.global::<central_shell::CentralUiBridge>();
        click_label(&window, "sprint24-paste").await?;
        let pasted =
            wait_until(|| bridge.get_s24_attach().contains("readme.txt:stored:paste")).await;
        if !pasted {
            return Err(format!("paste did not store: {}", bridge.get_s24_attach()));
        }

        click_label(&window, "sprint24-drop").await?;
        let dropped =
            wait_until(|| bridge.get_s24_attach().contains("clip.bin:sending:drag")).await;
        if !dropped {
            return Err(format!("drop did not queue: {}", bridge.get_s24_attach()));
        }

        click_label(&window, "sprint24-paste").await?;
        let limited = wait_until(|| {
            let value = bridge.get_s24_attach();
            value.contains("stored:1|sending:1|limited:1")
                && value.contains("huge.bin:storage-limited:paste")
        })
        .await;
        if !limited {
            return Err(format!("limited file missing: {}", bridge.get_s24_attach()));
        }

        let shown = accessible_value(&window, "CVS.BLK.240.204.DSK")?;
        if !shown.starts_with("offline|stored:1|sending:1|limited:1") {
            return Err(format!("attach status was {shown}"));
        }

        click_label(&window, "sprint24-raise-budget").await?;
        click_label(&window, "sprint24-retry").await?;
        let retried = wait_until(|| {
            let value = bridge.get_s24_attach();
            value.contains("stored:1|sending:2|limited:0|retry:sending")
                && value.contains("huge.bin:sending:paste")
        })
        .await;
        if !retried {
            return Err(format!(
                "retry did not clear the limit: {}",
                bridge.get_s24_attach()
            ));
        }
        let after = accessible_value(&window, "CVS.BLK.240.204.DSK")?;
        if !after.contains("limited:0") || !after.starts_with("offline|") {
            return Err(format!("retried status was {after}"));
        }
        Ok(())
    });
}
