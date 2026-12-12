//! Dewey test `agt_obj_310_201_approval_card`.

include!("../harness.rs");

pub fn agt_obj_310_201_approval_card() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.invoke_stage_approval();
        assert_labeled_value(
            &window,
            "AGT.OBJ.310.201.DSK",
            "send_mail|alice@example.org",
        );
        assert_value(&window, "AGT.CMD.210.208.DSK", "1|send_mail|Central agent");
        click_label_value(&window, "AGT.OBJ.310.201.DSK", "Allow once").await;
        assert!(
            !bridge.get_approval_visible(),
            "approval card should hide after allow once"
        );
        assert_eq!(bridge.get_run_status().as_str(), "Done");
    });
}
