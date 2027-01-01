//! Dewey: `SHL.BNT.410.101.DSK` — bento appearance menu.

use db_core::VaultManager;
use ui_bridge::sidebar::{apply_sidebar_intent, BentoKind, SidebarIntent, SidebarSession};

/// Dewey: `SHL.BNT.410.101.DSK`
pub fn shl_bnt_410_101_bento_layout_keeps_place_and_target() {
    let dir = tempfile::tempdir().expect("vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let mut session = SidebarSession::default();
    for (id, target) in [("bento-a", "a"), ("bento-b", "b")] {
        let intent = SidebarIntent::SetBento {
            id: id.into(),
            kind: BentoKind::Link,
            target_id: target.into(),
        };
        apply_sidebar_intent(&mut vault, &mut session, &intent, None).expect("add");
    }
    let before = vault.list_sidebar_bentos(space).expect("bentos");
    let intent = SidebarIntent::SetBentoLayout {
        bento_id: "bento-a".into(),
        kind: BentoKind::Tree,
    };
    apply_sidebar_intent(&mut vault, &mut session, &intent, None).expect("set layout");
    let after = vault.list_sidebar_bentos(space).expect("bentos");
    let find = |list: &[db_core::SidebarBento]| {
        list.iter()
            .find(|w| w.id == "bento-a")
            .cloned()
            .expect("bento-a")
    };
    assert_eq!(find(&after).kind.as_str(), "tree");
    assert_eq!(find(&after).target, find(&before).target);
    assert_eq!(find(&after).order, find(&before).order);
}
