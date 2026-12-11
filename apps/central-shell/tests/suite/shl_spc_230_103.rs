//! Dewey: `SHL.SPC.230.103.DSK` — installed tool shortcut links.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_spc_230_103_installed_tool_shortcut_opens() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        vault
            .install_tool_shortcut(common::SPACE, "Ledger")
            .expect("install tool");
        let snapshot = common::reload(&vault);
        assert!(snapshot.space_tools_summary.contains("Ledger"));
        common::bind(&window, &snapshot);

        let links = common::labeled(&window, "SHL.SPC.230.103.DSK@!section@!toggle");
        assert_eq!(links.len(), 1);
        assert_eq!(
            common::accessible_text(links[0].accessible_value()),
            "Ledger"
        );
        links[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_active_tool_id().to_string(), "Ledger");
        assert_eq!(bridge.get_active_view_mode().to_string(), "tool");

        let routed = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::OpenToolShortcut {
                tool_id: "Ledger".to_string(),
            },
        );
        assert_eq!(routed.active_tool_id, "Ledger");
        assert_eq!(routed.active_view_mode_str, "tool");
    });
}
