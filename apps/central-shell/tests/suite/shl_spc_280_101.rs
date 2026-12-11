//! Dewey: `SHL.SPC.280.101.DSK` — manage widgets-rail sections (reorder, hide, restore).

mod common;

use common::{apply, bind, label_value, personal_vault, reload};
use db_core::{sidebar_widget_section_title, SIDEBAR_WIDGET_SECTION_IDS};
use ui_bridge::{sidebar::SidebarIntent, UiIntent};

pub fn shl_spc_280_101_manage_widgets_rail_sections() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = personal_vault();
        let mut snapshot = reload(&vault);
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetWidgetsEditOpen { open: true }),
        );
        bind(&window, &snapshot);

        let digest = label_value(&window, "SHL.SPC.280.101.DSK#list");
        assert!(digest.contains("order:"), "digest {digest}");

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::MoveSidebarSection {
                source_id: "tools".to_string(),
                target_id: "favorites".to_string(),
            }),
        );
        bind(&window, &snapshot);
        let reordered = label_value(&window, "SHL.SPC.280.101.DSK#list");
        assert!(
            reordered.contains("Tools")
                && reordered
                    .split("order:")
                    .nth(1)
                    .is_some_and(|part| part.starts_with("Tools,") || part.contains(",Tools,")),
            "tools moved up: {reordered}"
        );

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetSidebarSectionHidden {
                section_id: "agents".to_string(),
                hidden: true,
            }),
        );
        bind(&window, &snapshot);
        let hidden = label_value(&window, "SHL.SPC.280.101.DSK#list");
        assert!(hidden.contains("Agents"), "{hidden}");

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetSidebarSectionHidden {
                section_id: "agents".to_string(),
                hidden: false,
            }),
        );
        bind(&window, &snapshot);

        // Store side: order and visibility persist per Space (was the db-core
        // test sidebar_sections.rs; one test per Dewey ID).
        let space = common::SPACE;
        let (_store_dir, vault) = personal_vault();
        let default_order: Vec<String> = vault
            .sidebar_section_slots(space)
            .expect("slots")
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(default_order.len(), SIDEBAR_WIDGET_SECTION_IDS.len());
        vault
            .move_sidebar_section_before(space, "widgets", "favorites")
            .expect("move widgets before favorites");
        let moved: Vec<_> = vault
            .sidebar_section_slots(space)
            .expect("slots")
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(moved.first().map(String::as_str), Some("widgets"));
        assert_eq!(sidebar_widget_section_title("widgets"), "Widgets");
        vault
            .set_sidebar_section_hidden(space, "tools", true)
            .expect("hide tools");
        let shown = |vault: &db_core::VaultManager| {
            vault
                .sidebar_section_slots(space)
                .expect("slots")
                .into_iter()
                .find(|(id, _)| id == "tools")
                .map(|(_, shown)| shown)
        };
        assert_eq!(shown(&vault), Some(false));
        let summary = vault.sidebar_sections_summary(space).expect("summary");
        assert!(
            summary.contains("Tools"),
            "hidden section listed: {summary}"
        );
        assert!(summary.starts_with("order:"), "{summary}");
        vault
            .set_sidebar_section_hidden(space, "tools", false)
            .expect("restore tools");
        assert_eq!(shown(&vault), Some(true));
    });
}
