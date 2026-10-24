//! Dewey test `agt_obj_110_402_temperature_and_routing`.

include!("agt/harness.rs");

#[test]
fn agt_obj_110_402_temperature_and_routing() {
    run(|window| async move {
        assert_value(&window, "AGT.OBJ.110.402.DSK", "hybrid_local_first|0.2");
        click_id(&window, "AgtObjectView::route-cycle").await;
        assert_value(&window, "AGT.OBJ.110.402.DSK", "cloud_only|0.2");
        click_id(&window, "AgtObjectView::temp-step").await;
        assert_value(&window, "AGT.OBJ.110.402.DSK", "cloud_only|0.5");
    });
}
