//! Dewey: `SHL.BNT.410.101.DSK` — widget appearance menu.

use db_core::VaultManager;
use ui_bridge::sidebar::{apply_sidebar_intent, SidebarIntent, SidebarSession, WidgetKind};

/// Dewey: `SHL.BNT.410.101.DSK`
pub fn shl_bnt_410_101_widget_layout_keeps_place_and_target() {
    let dir = tempfile::tempdir().expect("vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let mut session = SidebarSession::default();
    for (id, target) in [("widget-a", "a"), ("widget-b", "b")] {
        let intent = SidebarIntent::SetWidget {
            id: id.into(),
            kind: WidgetKind::Link,
            target_id: target.into(),
        };
        apply_sidebar_intent(&mut vault, &mut session, &intent, None).expect("add");
    }
    let before = vault.list_sidebar_widgets(space).expect("widgets");
    let intent = SidebarIntent::SetWidgetLayout {
        widget_id: "widget-a".into(),
        kind: WidgetKind::Tree,
    };
    apply_sidebar_intent(&mut vault, &mut session, &intent, None).expect("set layout");
    let after = vault.list_sidebar_widgets(space).expect("widgets");
    let find = |list: &[db_core::SidebarWidget]| {
        list.iter()
            .find(|w| w.id == "widget-a")
            .cloned()
            .expect("widget-a")
    };
    assert_eq!(find(&after).kind.as_str(), "tree");
    assert_eq!(find(&after).target, find(&before).target);
    assert_eq!(find(&after).order, find(&before).order);
}
