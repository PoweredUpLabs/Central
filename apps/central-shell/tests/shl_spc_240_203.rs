//! Dewey: `SHL.SPC.240.203.DSK` — permanently purge an object from the bin.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn shl_spc_240_203_purge_from_bin() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let task = vault
            .create_object(common::SPACE, db_core::ObjectType::Task, "Gone", None)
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
        let vault_for_purge = vault.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_purge_from_bin(move |object_id| {
                let mut vault = vault_for_purge.borrow_mut();
                let snapshot = common::apply(
                    &mut vault,
                    &ui_bridge::UiIntent::PurgeObjectFromBin {
                        object_id: object_id.to_string(),
                    },
                );
                assert_eq!(snapshot.space_bin_summary, "0");
                assert!(vault.get_object(&object_id).unwrap().is_none());
                drop(vault);
                if let Some(win) = weak.upgrade() {
                    common::bind(&win, &snapshot);
                }
            });

        let purge = common::labeled(&window, "SHL.SPC.240.203.DSK");
        assert_eq!(purge.len(), 1);
        assert_eq!(
            common::accessible_text(purge[0].accessible_value()),
            task_id
        );
        purge[0].single_click(PointerEventButton::Left).await;

        let bin = common::labeled(&window, "SHL.SPC.240.201.DSK");
        assert_eq!(common::accessible_text(bin[0].accessible_value()), "0");
        assert!(common::labeled(&window, "SHL.SPC.240.203.DSK").is_empty());
        let vault = vault.borrow();
        assert!(vault.get_object(&task_id).unwrap().is_none());
        assert!(vault.list_bin_items(common::SPACE).unwrap().is_empty());
    });
}
