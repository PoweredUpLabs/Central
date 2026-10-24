//! Dewey: `SHL.TOP.170.101.DSK` — a notice clears when any owner device reads it.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value};
use db_core::{NoticeKind, VaultError, VaultManager};
use slint::ComponentHandle;

#[test]
fn shl_top_170_101_notice_clears_when_any_owner_device_reads_it() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault.register_owner_device("device-phone").expect("phone");
    vault.register_owner_device("device-desk").expect("desk");
    vault
        .raise_notice(NoticeKind::Mention, "Ada said hi")
        .expect("mention");
    vault
        .raise_notice(NoticeKind::Reaction, "Bob waved")
        .expect("reaction");
    assert!(matches!(
        vault.read_notices("stranger"),
        Err(VaultError::DeviceNotOwner(_))
    ));
    assert_eq!(
        vault.notice_line().expect("still open"),
        "notices:mention:Ada said hi,reaction:Bob waved"
    );
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, common::SPACE, "SHL.TOP.170.101.DSK");
        assert_eq!(
            label_value(&window, "SHL.TOP.170.101.DSK"),
            "notices:mention:Ada said hi,reaction:Bob waved"
        );
        window
            .global::<central_shell::Sprint23Bridge>()
            .set_reader_device("device-desk".into());
        click_label(&window, "SHL.TOP.170.101.DSK").await;
        assert_eq!(label_value(&window, "SHL.TOP.170.101.DSK"), "notices:");
        assert!(vault_ui
            .borrow()
            .open_notices()
            .expect("cleared")
            .is_empty());
    });
}
