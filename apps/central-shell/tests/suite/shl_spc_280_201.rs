//! Dewey: `SHL.SPC.280.201.DSK` — Edit widgets control on the widgets sidebar.

mod common;

use common::{bind, label_value, labeled, personal_vault, reload, SPACE};
use ui_bridge::{sidebar::SidebarIntent, UiIntent};

pub fn shl_spc_280_201_edit_widgets_control_opens_manage_sections() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = personal_vault();
        let mut snapshot = reload(&vault);
        bind(&window, &snapshot);

        let controls = labeled(&window, "SHL.SPC.280.201.DSK");
        assert_eq!(controls.len(), 1, "one Edit widgets control");
        assert_eq!(label_value(&window, "SHL.SPC.280.201.DSK"), "open");

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetWidgetsEditOpen { open: true }),
        );
        bind(&window, &snapshot);
        assert_eq!(label_value(&window, "SHL.SPC.280.201.DSK"), "done");
        assert_eq!(
            labeled(&window, "SHL.SPC.280.101.DSK#list").len(),
            1,
            "manage sections panel"
        );

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetWidgetsEditOpen { open: false }),
        );
        bind(&window, &snapshot);
        assert_eq!(label_value(&window, "SHL.SPC.280.201.DSK"), "open");
        let _ = SPACE;
    });
}
