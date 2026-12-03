//! Dewey: `AGT.OBJ.210.503.DSK` — invited Spaces: create + bulk edit via vault write API.

include!("support/sprint33_harness.rs");

#[test]
fn agt_obj_210_503_create_and_bulk_edit_in_invited_space() {
    run_sprint33(|window| async move {
        // Assistant chrome is itself an AI surface — enable first.
        click_label(&window, "AGT.CMD.210.207.DSK").await;
        assert!(window.global::<central_shell::Sprint33Bridge>().get_ai_enabled());

        let idle = label_value(&window, "AGT.OBJ.210.503.DSK@!choose:*");
        assert!(idle.contains("idle"), "{idle}");
        assert!(idle.contains("model:local"), "{idle}");
        assert!(idle.contains("invited:0"), "{idle}");

        click_label(&window, "AGT.OBJ.210.503.DSK@choose:model:*").await;
        let remote = label_value(&window, "AGT.OBJ.210.503.DSK@!choose:*");
        assert!(remote.contains("model:remote"), "{remote}");

        click_label(&window, "AGT.OBJ.210.503.DSK@choose:space:*").await;
        let invited = label_value(&window, "AGT.OBJ.210.503.DSK@!choose:*");
        assert!(invited.contains("invited:1"), "{invited}");

        click_label(&window, "AGT.OBJ.210.503.DSK@!choose:*").await;
        let done = label_value(&window, "AGT.OBJ.210.503.DSK@!choose:*");
        assert!(done.contains("created:1"), "{done}");
        assert!(done.contains("bulk:2"), "{done}");
        assert!(done.contains("model:remote"), "{done}");
        assert!(done.contains("trace:"), "{done}");
        assert!(done.contains("create"), "{done}");
        assert!(done.contains("bulk_edit"), "{done}");
        assert!(done.contains("model:remote"), "{done}");
    });
}
