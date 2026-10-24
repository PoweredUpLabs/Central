//! Dewey: `SHL.SPC.240.201.DSK` — bin lists soft-deleted objects.

mod common;

#[test]
fn shl_spc_240_201_bin_lists_soft_deleted_objects() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let task = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Task,
                "Archive me",
                None,
            )
            .expect("task");
        let snapshot = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::MoveObjectToBin {
                object_id: task.id.clone(),
            },
        );
        assert!(snapshot.space_bin_summary.contains("Archive me"));
        assert!(
            snapshot.space_type_counts.contains("task:0"),
            "{}",
            snapshot.space_type_counts
        );
        assert!(snapshot.ui_query_objects.is_empty());
        assert!(vault.get_object(&task.id).unwrap().is_some());
        assert_eq!(vault.list_bin_items(common::SPACE).unwrap().len(), 1);
        common::bind(&window, &snapshot);

        let bin = common::labeled(&window, "SHL.SPC.240.201.DSK");
        assert_eq!(bin.len(), 1);
        let summary = common::accessible_text(bin[0].accessible_value());
        assert_eq!(summary, snapshot.space_bin_summary);
        assert!(summary.contains("Archive me"), "{summary}");
    });
}
