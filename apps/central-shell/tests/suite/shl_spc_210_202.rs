//! Dewey: `SHL.SPC.210.202.DSK` — New Agent creates a `system/agent` object.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

pub fn shl_spc_210_202_new_agent_creates_system_agent() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let vault = Rc::new(RefCell::new(vault));
        let vault_for_create = vault.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_create_agent(move |name| {
                let mut vault = vault_for_create.borrow_mut();
                let snapshot = common::apply(
                    &mut vault,
                    &ui_bridge::UiIntent::CreateObject {
                        type_key: "system/agent".to_string(),
                        title: name.to_string(),
                        initial_status: Some("Backlog".to_string()),
                    },
                );
                assert_eq!(snapshot.active_view_mode_str, "agent_chat");
                assert!(snapshot.space_agents_summary.contains(name.as_str()));
                drop(vault);
                if let Some(win) = weak.upgrade() {
                    common::bind(&win, &snapshot);
                }
            });

        let button = common::labeled(&window, "SHL.SPC.210.202.DSK@closed");
        assert_eq!(button.len(), 1);
        assert_eq!(
            common::accessible_text(button[0].accessible_value()),
            "closed"
        );
        button[0].single_click(PointerEventButton::Left).await;
        let button = common::labeled(&window, "SHL.SPC.210.202.DSK@open");
        assert_eq!(
            common::accessible_text(button[0].accessible_value()),
            "open"
        );

        window
            .global::<central_shell::CentralUiBridge>()
            .set_new_agent_name("Pepper".into());
        let create = common::by_id(&window, "WidgetsRailSections::create-space-agent");
        assert_eq!(create.len(), 1, "create agent control");
        create[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(!bridge.get_new_agent_popover_open());
        assert!(bridge.get_space_agents_summary().contains("Pepper"));
        assert_eq!(bridge.get_active_view_mode().to_string(), "agent_chat");
        assert!(!bridge.get_agent_chat_id().is_empty());
    });
}
