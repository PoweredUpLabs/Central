//! Dewey test `agt_drw_010_001_central_talk_drawer_chrome`.

include!("../harness.rs");

pub fn agt_drw_010_001_central_talk_drawer_chrome() {
    run(|window| async move {
        let open = labeled(&window, "AGT.DRW.010.001.DSK");
        assert_eq!(open.accessible_value().as_deref(), Some("open"));
        assert!(
            (open.size().width - 420.0).abs() < 2.0,
            "open width {}",
            open.size().width
        );
        click_id(&window, "AgtCentralTalkDrawer::drawer-toggle").await;
        let collapsed = labeled(&window, "AGT.DRW.010.001.DSK");
        assert_eq!(collapsed.accessible_value().as_deref(), Some("collapsed"));
        assert!(
            (collapsed.size().width - 56.0).abs() < 2.0,
            "collapsed width {}",
            collapsed.size().width
        );
    });
}
