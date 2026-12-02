//! Dewey: `SHL.CHN.210.201.DSK` — `select_space` switches the active vault partition.

use std::cell::RefCell;
use std::rc::Rc;

use central_shell::{bind_snapshot_to_slint, CentralWin11Shell};
use db_core::{ObjectType, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, Model};
use ui_bridge::{UiIntent, UiViewportSnapshot};

pub fn shl_chn_210_201_select_space_switches_vault_partition() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let work = vault.create_space("Work", true).expect("work space");
    vault
        .create_object(
            "space-personal-vault",
            ObjectType::Task,
            "Personal Task",
            None,
        )
        .expect("personal task");
    vault
        .create_object(&work.space_id, ObjectType::Task, "Work Task", None)
        .expect("work task");
    let snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    let vault = Rc::new(RefCell::new(vault));
    let snapshot = Rc::new(RefCell::new(snapshot));
    let work_id = work.space_id.clone();

    slint::spawn_local(async move {
        let window = CentralWin11Shell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot.borrow());
        let weak = window.as_weak();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_channels_active_pin("command_center".into());
        bridge.on_select_space({
            let vault = vault.clone();
            let snapshot = snapshot.clone();
            move |space_id| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                {
                    let mut vault = vault.borrow_mut();
                    let mut snapshot = snapshot.borrow_mut();
                    snapshot.apply_intent_with_vault(
                        &mut vault,
                        &UiIntent::SwitchSpace {
                            space_id: space_id.to_string(),
                        },
                    );
                }
                bind_snapshot_to_slint(&window, &snapshot.borrow());
            }
        });
        window.show().unwrap();

        let rows: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.210.201.DSK").collect();
        assert_eq!(rows.len(), 2);
        let work_row = rows
            .iter()
            .find(|row| row.accessible_description().as_deref() == Some(work_id.as_str()))
            .expect("work space row");
        assert_eq!(
            work_row.accessible_label().as_deref(),
            Some("SHL.CHN.210.201.DSK")
        );
        work_row.single_click(PointerEventButton::Left).await;

        assert_eq!(bridge.get_active_space_id().as_str(), work_id);
        assert_eq!(bridge.get_channels_active_pin().as_str(), "");
        let titles: Vec<String> = (0..bridge.get_query_objects().row_count())
            .filter_map(|index| bridge.get_query_objects().row_data(index))
            .map(|card| card.title.to_string())
            .collect();
        assert_eq!(titles, vec!["Work Task".to_string()]);
        assert_eq!(snapshot.borrow().sidebar.active_space_id, work_id);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
