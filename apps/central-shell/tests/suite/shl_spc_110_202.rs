//! Dewey: `SHL.SPC.110.202.DSK` — choose page, collection, or last opened (sprint 51 rebind).

use db_core::{ObjectType, VaultManager};
use ui_bridge::{sidebar::SpaceHome, SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_110_202_choose_space_home_board_graph_or_object() {
    let dir = tempfile::tempdir().expect("vault dir");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let page = vault
        .create_object(SPACE, ObjectType::Page, "Home Object", None)
        .expect("page");
    let collection = vault
        .create_collection_object(SPACE, "Home Collection", &[])
        .expect("collection");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert_eq!(snapshot.sidebar_session.home_label, "home:last_opened");

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetHome {
            space_id: SPACE.into(),
            home: SpaceHome::Page(page.id),
        }),
    );
    assert!(
        snapshot.sidebar_session.home_label.contains("Home Object"),
        "{}",
        snapshot.sidebar_session.home_label
    );

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetHome {
            space_id: SPACE.into(),
            home: SpaceHome::Collection(collection.id),
        }),
    );
    assert!(
        snapshot
            .sidebar_session
            .home_label
            .contains("Home Collection"),
        "{}",
        snapshot.sidebar_session.home_label
    );

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetHome {
            space_id: SPACE.into(),
            home: SpaceHome::LastOpened,
        }),
    );
    assert_eq!(snapshot.sidebar_session.home_label, "home:last_opened");
}
