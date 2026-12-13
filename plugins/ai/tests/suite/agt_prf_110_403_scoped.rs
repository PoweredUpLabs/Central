//! Dewey test `agt_prf_110_403_scoped_space_memory_lock`.

include!("../harness.rs");

pub fn agt_prf_110_403_scoped_space_memory_lock() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.PRF.110.403.DSK",
            "space-personal,space-work|locked",
        );
        click_id(&window, "AgtProfileView::scope-work").await;
        assert_value(&window, "AGT.PRF.110.403.DSK", "space-personal|locked");
    });
}
