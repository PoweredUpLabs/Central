//! Dewey: `SHL.CHN.210.101.DSK` — local spaces list bound to `VecModel<UiSpace>`.

use std::rc::Rc;

use central_shell::{bind_snapshot_to_slint, CentralWin11Shell};
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

fn space_row(id: &str, name: &str, active: bool) -> central_shell::UiSpace {
    central_shell::UiSpace {
        id: SharedString::from(id),
        name: SharedString::from(name),
        icon: SharedString::from("S"),
        is_private: true,
        is_active: active,
        object_count: 0,
    }
}

fn descriptions(window: &CentralWin11Shell) -> Vec<String> {
    ElementHandle::find_by_accessible_label(window, "SHL.CHN.210.201.DSK")
        .filter_map(|row| row.accessible_description().map(|value| value.to_string()))
        .collect()
}

pub fn shl_chn_210_101_spaces_list_bound_to_vec_model() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let work = vault.create_space("Work", true).expect("work space");
    let snapshot = ui_bridge::UiViewportSnapshot::from_vault(&vault, "space-personal-vault");

    slint::spawn_local(async move {
        let window = CentralWin11Shell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot);
        window.show().unwrap();

        let list: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.210.101.DSK").collect();
        assert_eq!(list.len(), 1);
        assert_eq!(
            list[0].accessible_label().as_deref(),
            Some("SHL.CHN.210.101.DSK")
        );
        assert_eq!(list[0].accessible_item_count(), Some(2));
        let mut shown = descriptions(&window);
        shown.sort();
        let mut expected = vec!["space-personal-vault".to_string(), work.space_id.clone()];
        expected.sort();
        assert_eq!(shown, expected);

        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_spaces(ModelRc::from(Rc::new(VecModel::from(vec![space_row(
            "space-synth",
            "Synth",
            true,
        )]))));
        assert_eq!(list[0].accessible_item_count(), Some(1));
        assert_eq!(descriptions(&window), vec!["space-synth".to_string()]);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
