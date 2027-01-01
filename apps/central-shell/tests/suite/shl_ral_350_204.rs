//! Dewey: `SHL.RAL.350.204.DSK` — bento from open object or drop (sprint 51 rebind).

use db_core::{ObjectType, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_ral_350_204_bento_from_open_or_drop() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let alpha = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .unwrap();
    let beta = vault
        .create_object(SPACE, ObjectType::Note, "Beta", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: alpha.id.clone(),
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::BentoFromOpenObject),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_bento
            .contains(&format!("bento-from-{}", alpha.id))
            || snapshot
                .sidebar_session
                .opened_bento
                .contains("from-object:"),
        "{}",
        snapshot.sidebar_session.opened_bento
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::BentoFromDrop {
            object_id: beta.id.clone(),
        }),
    );
    assert!(
        snapshot.sidebar_session.opened_bento.contains("from-drop:"),
        "{}",
        snapshot.sidebar_session.opened_bento
    );
}
