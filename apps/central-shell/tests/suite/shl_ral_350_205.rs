//! Dewey: `SHL.RAL.350.205.DSK` — calendar / board / gallery bento layouts (sprint 51 rebind).

use db_core::{ObjectType, VaultManager};
use ui_bridge::{sidebar::BentoKind, SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_ral_350_205_bento_calendar_board_gallery() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let query = vault
        .create_object(SPACE, ObjectType::Note, "Agenda", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetBento {
            id: "bento-layout".into(),
            kind: BentoKind::Calendar,
            target_id: query.id,
        }),
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CycleBentoLayout {
            bento_id: "bento-layout".into(),
        }),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_bento
            .contains("layout:board"),
        "{}",
        snapshot.sidebar_session.opened_bento
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CycleBentoLayout {
            bento_id: "bento-layout".into(),
        }),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_bento
            .contains("layout:gallery"),
        "{}",
        snapshot.sidebar_session.opened_bento
    );
}
