//! Dewey: `SHL.RAL.350.207.DSK` — Edit widgets control on the widgets sidebar.

mod common;

use common::{bind, label_value, labeled, personal_vault, reload, SPACE};
use ui_bridge::{sidebar::SidebarIntent, UiIntent};

pub fn shl_ral_350_207_edit_widgets_control_opens_manage_sections() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = personal_vault();
        let mut snapshot = reload(&vault);
        bind(&window, &snapshot);

        let controls = labeled(&window, "SHL.RAL.350.207.DSK");
        assert_eq!(controls.len(), 1, "one Edit widgets control");
        assert_eq!(label_value(&window, "SHL.RAL.350.207.DSK"), "open");

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetWidgetsEditOpen { open: true }),
        );
        bind(&window, &snapshot);
        assert_eq!(label_value(&window, "SHL.RAL.350.207.DSK"), "done");
        assert_eq!(
            labeled(&window, "SHL.RAL.350.102.DSK#list").len(),
            1,
            "manage sections panel"
        );

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Sidebar(SidebarIntent::SetWidgetsEditOpen { open: false }),
        );
        bind(&window, &snapshot);
        assert_eq!(label_value(&window, "SHL.RAL.350.207.DSK"), "open");
        let _ = SPACE;
    });
}
