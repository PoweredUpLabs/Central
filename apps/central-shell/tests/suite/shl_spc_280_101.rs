//! Dewey: `SHL.SPC.280.101.DSK` — manage widgets-rail sections (reorder, hide, restore).

mod common;

use common::{apply, bind, label_value, personal_vault, reload};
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
    });
}
