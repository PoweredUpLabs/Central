//! Dewey: `CVS.QRY.270.201.DSK` — export the link graph.

#[path = "support/sprint19.rs"]
mod sprint19;

use db_core::ObjectType;
use slint::ComponentHandle;
use sprint19::{accessible_value, boot_vault, click_label, drive_shell, wait_until, SPACE};

#[test]
fn cvs_qry_270_201_export_the_link_graph() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|vault| {
        let alpha = vault
            .create_object(SPACE, ObjectType::Note, "Alpha", None)
            .expect("alpha");
        let beta = vault
            .create_object(SPACE, ObjectType::Note, "Beta", None)
            .expect("beta");
        vault
            .set_object_links(&alpha.id, &[beta.id])
            .expect("link");
    });
    drive_shell(boot, |window| async move {
        let bridge = window.global::<central_shell::CentralUiBridge>();
        click_label(&window, "CVS.QRY.270.201.DSK").await?;
        let exported = wait_until(|| bridge.get_s24_graph().contains("|exported")).await;
        if !exported {
            return Err(format!("export stayed {}", bridge.get_s24_graph()));
        }
        let value = accessible_value(&window, "CVS.QRY.270.201.DSK")?;
        if value != "nodes:2|edges:1|Alpha -> Beta|exported" {
            return Err(format!("link graph export was {value}"));
        }
        Ok(())
    });
}
