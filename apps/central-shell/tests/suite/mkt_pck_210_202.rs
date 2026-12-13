//! Dewey: `MKT.PCK.210.202.DSK` — Packs tab installs the Media library type pack into the
//! live vault, then removes it.

mod common;

pub fn mkt_pck_210_202_install_and_remove_type_pack() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = db_core::VaultManager::init_or_load(dir.path()).expect("vault");
    let vault = std::sync::Arc::new(std::sync::Mutex::new(vault));

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        central_shell::wire_marketplace_packs(&window, vault.clone());
        common::click_label(&window, "MKT.PCK.210.201.DSK@tab").await;

        let before = common::label_value(&window, "MKT.PCK.210.201.DSK#text");
        assert!(before.contains("Media library|"), "{before}");

        common::click_label(&window, "MKT.PCK.210.201.DSK@inject:pack-media-library").await;
        let injected = common::label_value(&window, "MKT.PCK.210.201.DSK#text");
        assert!(
            injected.contains("injected:pack-media-library|"),
            "{injected}"
        );
        assert!(
            injected.contains("status:pack-media-library: added 2 types, 3 properties"),
            "{injected}"
        );
        {
            let v = vault.lock().expect("vault");
            let types = v
                .list_type_library("space-personal-vault", false)
                .expect("types");
            assert!(types.iter().any(|row| row.type_key == "book"));
        }

        common::click_label(&window, "MKT.PCK.210.202.DSK@remove:pack-media-library").await;
        let removed = common::label_value(&window, "MKT.PCK.210.201.DSK#text");
        assert!(
            !removed.contains("injected:pack-media-library|"),
            "{removed}"
        );
        assert!(removed.contains("stored values kept"), "{removed}");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
