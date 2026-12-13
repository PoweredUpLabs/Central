//! Dewey test `agt_prf_110_402_temperature_and_routing`.

include!("../harness.rs");

pub fn agt_prf_110_402_temperature_and_routing() {
    run(|window| async move {
        assert_value(&window, "AGT.PRF.110.402.DSK", "hybrid_local_first|0.2");
        click_id(&window, "AgtProfileView::route-cycle").await;
        assert_value(&window, "AGT.PRF.110.402.DSK", "cloud_only|0.2");
        click_id(&window, "AgtProfileView::temp-step").await;
        assert_value(&window, "AGT.PRF.110.402.DSK", "cloud_only|0.5");
    });
}
