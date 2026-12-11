//! Dewey: `SHL.SPC.280.101.DSK` — widgets-rail section order and visibility persist per Space.

use db_core::{sidebar_widget_section_title, VaultManager, SIDEBAR_WIDGET_SECTION_IDS};

const SPACE: &str = "space-personal-vault";

#[test]
fn shl_spc_280_101_sidebar_section_order_hide_and_restore() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");

    let default_order: Vec<String> = vault
        .sidebar_section_slots(SPACE)
        .expect("slots")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(default_order.len(), SIDEBAR_WIDGET_SECTION_IDS.len());

    vault
        .move_sidebar_section_before(SPACE, "widgets", "favorites")
        .expect("move widgets before favorites");
    let moved: Vec<_> = vault
        .sidebar_section_slots(SPACE)
        .expect("slots")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(moved.first().map(String::as_str), Some("widgets"));
    assert_eq!(sidebar_widget_section_title("widgets"), "Widgets");

    vault
        .set_sidebar_section_hidden(SPACE, "tools", true)
        .expect("hide tools");
    let tools_visible = vault
        .sidebar_section_slots(SPACE)
        .expect("slots")
        .into_iter()
        .find(|(id, _)| id == "tools")
        .map(|(_, shown)| shown);
    assert_eq!(tools_visible, Some(false));

    let summary = vault.sidebar_sections_summary(SPACE).expect("summary");
    assert!(
        summary.contains("Tools"),
        "hidden section listed: {summary}"
    );
    assert!(summary.starts_with("order:"), "{summary}");

    vault
        .set_sidebar_section_hidden(SPACE, "tools", false)
        .expect("restore tools");
    let restored = vault
        .sidebar_section_slots(SPACE)
        .expect("slots")
        .into_iter()
        .find(|(id, _)| id == "tools")
        .map(|(_, shown)| shown);
    assert_eq!(restored, Some(true));
}
