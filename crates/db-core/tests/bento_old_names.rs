//! Dewey: `SHL.RAL.350.201.DSK` — rail bentos saved before the rename from "widget" still load.

use db_core::{ObjectType, PropertyValue, SidebarViewMode, VaultManager};

const SPACE: &str = "space-personal-vault";

#[test]
fn shl_ral_350_201_bentos_saved_under_the_old_names_still_load() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");

    vault
        .create_object_with_id(
            "widget-old",
            SPACE,
            ObjectType::Custom("sidebar_widget".into()),
            "Daily",
            None,
        )
        .expect("old object");
    for (key, value) in [
        ("widget_kind", PropertyValue::Text("tree".into())),
        ("widget_target", PropertyValue::Text("daily".into())),
        ("sort_order", PropertyValue::Number(0.0)),
    ] {
        vault
            .set_property_value("widget-old", key, value, true)
            .expect("old property");
    }

    let bentos = vault.list_sidebar_bentos(SPACE).expect("bentos");
    assert_eq!(bentos.len(), 1);
    assert_eq!(bentos[0].id, "widget-old");
    assert_eq!(bentos[0].target, "daily");

    assert_eq!(
        SidebarViewMode::from_token("widgets"),
        Some(SidebarViewMode::Bentos)
    );
    assert_eq!(
        serde_json::from_str::<SidebarViewMode>("\"widgets\"").expect("mode"),
        SidebarViewMode::Bentos
    );
}

#[test]
fn shl_ral_350_102_a_section_hidden_under_the_old_name_stays_hidden() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");

    // Write preferences the way an older build left them.
    vault
        .set_sidebar_section_hidden(SPACE, "tools", true)
        .expect("write preferences");
    let mut prefs = vault
        .indexer()
        .get_channel_preferences(SPACE)
        .expect("read")
        .expect("preferences");
    prefs.sidebar_section_hidden = vec!["widgets".into()];
    vault
        .indexer()
        .upsert_channel_preferences(&prefs)
        .expect("old name");
    let shown = |vault: &VaultManager| {
        vault
            .sidebar_section_slots(SPACE)
            .expect("slots")
            .into_iter()
            .find(|(id, _)| id == "bentos")
            .map(|(_, shown)| shown)
    };
    assert_eq!(shown(&vault), Some(false));

    vault
        .set_sidebar_section_hidden(SPACE, "bentos", false)
        .expect("show again");
    assert_eq!(shown(&vault), Some(true));
}
