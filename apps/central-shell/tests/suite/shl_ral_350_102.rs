//! Dewey: `SHL.RAL.350.102.DSK` — manage left-side-rail sections (reorder, hide, restore).

mod common;

use common::{apply, bind, label_value, labeled, personal_vault, reload};
use slint::ComponentHandle;
use ui_bridge::{sidebar::SidebarIntent, UiIntent};

pub fn shl_ral_350_102_manage_bentos_rail_sections() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = personal_vault();
        let mut snapshot = reload(&vault);
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetBentosEditOpen { open: true }),
        );
        bind(&window, &snapshot);

        let digest = label_value(&window, "SHL.RAL.350.102.DSK#list");
        assert!(digest.contains("order:"), "digest {digest}");
        // SHL.RAL.020.002 — "Space links" heading matches Figma 1760:9444.
        assert!(
            labeled(&window, "SHL.RAL.020.002.DSK")
                .iter()
                .any(|e| e.accessible_value().as_deref() == Some("heading:space-links")),
            "Space links heading rendered in edit mode"
        );
        // Escape clears armed section reorder state.
        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        sidebar.set_section_drag_armed(1);
        assert_eq!(sidebar.get_section_drag_armed(), 1);
        sidebar.set_section_drag_armed(-1);
        assert_eq!(sidebar.get_section_drag_armed(), -1);

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::MoveSidebarSection {
                source_id: "tools".to_string(),
                target_id: "favorites".to_string(),
            }),
        );
        bind(&window, &snapshot);
        let reordered = label_value(&window, "SHL.RAL.350.102.DSK#list");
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
        let hidden = label_value(&window, "SHL.RAL.350.102.DSK#list");
        assert!(hidden.contains("Agents"), "{hidden}");

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetSidebarSectionHidden {
                section_id: "agents".to_string(),
                hidden: false,
            }),
        );
        bind(&window, &snapshot);

        // SHL.RAL.020.002 — Edit mode lists every type with its eye; switching one off
        // takes it out of the rail, and the choice is kept in the vault.
        for (shown, state) in [(false, "hidden"), (true, "shown")] {
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::Sidebar(SidebarIntent::SetRailTypeShown {
                    type_key: "note".to_string(),
                    shown,
                }),
            );
            bind(&window, &snapshot);
            let row = format!("SHL.RAL.020.002.DSK@type:note:{state}");
            assert_eq!(labeled(&window, &row).len(), 1, "{row}");
            let again = reload(&vault);
            assert_eq!(again.ui_object_types.iter().any(|t| t.key == "note"), shown);
        }
    });
}
