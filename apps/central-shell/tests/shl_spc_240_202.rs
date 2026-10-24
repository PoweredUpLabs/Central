//! Dewey: `SHL.SPC.240.202.DSK` — restore an object from the bin.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn shl_spc_240_202_restore_from_bin() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let task = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Task,
                "Bring back",
                None,
            )
            .expect("task");
        let task_id = task.id.clone();
        let snapshot = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::MoveObjectToBin {
                object_id: task_id.clone(),
            },
        );
        common::bind(&window, &snapshot);

        let vault = Rc::new(RefCell::new(vault));
        let vault_for_restore = vault.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_restore_from_bin(move |object_id| {
                let mut vault = vault_for_restore.borrow_mut();
                let snapshot = common::apply(
                    &mut vault,
                    &ui_bridge::UiIntent::RestoreObjectFromBin {
                        object_id: object_id.to_string(),
                    },
                );
                assert_eq!(snapshot.space_bin_summary, "0");
                assert!(snapshot.space_type_counts.contains("task:1"));
                assert!(snapshot
                    .ui_query_objects
                    .iter()
                    .any(|card| card.title == "Bring back"));
                drop(vault);
                if let Some(win) = weak.upgrade() {
                    common::bind(&win, &snapshot);
                }
            });

        let restore = common::labeled(&window, "SHL.SPC.240.202.DSK");
        assert_eq!(restore.len(), 1);
        assert_eq!(
            common::accessible_text(restore[0].accessible_value()),
            task_id
        );
        restore[0].single_click(PointerEventButton::Left).await;

        let bin = common::labeled(&window, "SHL.SPC.240.201.DSK");
        assert_eq!(common::accessible_text(bin[0].accessible_value()), "0");
        let vault = vault.borrow();
        assert!(vault.list_bin_items(common::SPACE).unwrap().is_empty());
        assert!(vault.get_object(&task_id).unwrap().is_some());
    });
}
