//! Dewey: `SHL.RAL.210.002.DSK` — object type tree with live SQLite counts.

mod common;

pub fn shl_ral_210_002_type_tree_shows_live_sqlite_counts() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let _task = vault
            .create_object(common::SPACE, db_core::ObjectType::Task, "Count me", None)
            .expect("task");
        let snapshot = common::reload(&vault);
        let task = snapshot
            .ui_object_types
            .iter()
            .find(|kind| kind.key == "task")
            .expect("task type");
        assert_eq!(task.object_count, 1);
        assert!(
            snapshot.space_type_counts.contains("task:1"),
            "{}",
            snapshot.space_type_counts
        );
        common::bind(&window, &snapshot);

        let tree = common::labeled(&window, "SHL.RAL.210.002.DSK@!toggle");
        assert_eq!(tree.len(), 1);
        let counts = common::accessible_text(tree[0].accessible_value());
        assert_eq!(counts, snapshot.space_type_counts);
        assert!(counts.contains("task:1"), "{counts}");
        assert!(counts.contains("note:0"), "{counts}");
    });
}
