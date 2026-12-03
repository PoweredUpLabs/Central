//! Dewey: `AGT.CMD.210.207.DSK` — every AI surface stays hidden until AI is on.

include!("support/sprint33_harness.rs");

#[test]
fn agt_cmd_210_207_ai_surfaces_absent_until_turned_on() {
    run_sprint33(|window| async move {
        let bridge = window.global::<central_shell::Sprint33Bridge>();
        assert!(!bridge.get_ai_enabled());

        let gate = label_value(&window, "AGT.CMD.210.207.DSK");
        assert!(gate.contains("ai:off"), "{gate}");
        assert!(gate.contains("pepper:absent"), "{gate}");
        assert!(gate.contains("drawer:absent"), "{gate}");
        assert!(gate.contains("chrome:absent"), "{gate}");

        // Hidden means absent — not a disabled control still in the tree.
        assert_absent(&window, "AGT.DRW.010.001.DSK");
        assert_absent(&window, "AGT.CMD.210.201.DSK");
        assert_absent(&window, "AGT.CMD.310.201.DSK");
        assert_absent(&window, "AGT.OBJ.110.401.DSK");
        assert_absent(&window, "AGT.OBJ.210.503.DSK");

        click_label(&window, "AGT.CMD.210.207.DSK").await;

        assert!(bridge.get_ai_enabled());
        let on = label_value(&window, "AGT.CMD.210.207.DSK");
        assert!(on.contains("ai:on"), "{on}");
        assert!(on.contains("pepper:present"), "{on}");
        assert!(on.contains("drawer:present"), "{on}");
        assert!(on.contains("chrome:present"), "{on}");

        assert_eq!(by_label(&window, "AGT.DRW.010.001.DSK").len(), 1);
        assert_eq!(by_label(&window, "AGT.CMD.210.201.DSK").len(), 1);
        assert_eq!(by_label(&window, "AGT.CMD.310.201.DSK").len(), 1);
        assert_eq!(by_label(&window, "AGT.OBJ.110.401.DSK").len(), 1);
        assert_eq!(by_label(&window, "AGT.OBJ.210.503.DSK@!choose:*").len(), 1);
    });
}
