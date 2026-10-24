//! Dewey test `agt_obj_110_403_scoped_space_memory_lock`.

include!("agt/harness.rs");

#[test]
fn agt_obj_110_403_scoped_space_memory_lock() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.OBJ.110.403.DSK",
            "space-personal,space-work|locked",
        );
        click_id(&window, "AgtObjectView::scope-work").await;
        assert_value(&window, "AGT.OBJ.110.403.DSK", "space-personal|locked");
    });
}
