//! Dewey: `SHL.SPC.210.201.DSK` — clicking a space agent opens agent chat.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

#[test]
fn shl_spc_210_201_click_agent_opens_agent_chat() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let agent = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Agent,
                "Pepper",
                None,
            )
            .expect("agent");
        let snapshot = common::reload(&vault);
        common::bind(&window, &snapshot);

        let rows = common::labeled(&window, "SHL.SPC.210.201.DSK");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            common::accessible_text(rows[0].accessible_value()),
            agent.id
        );
        rows[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_agent_chat_id().to_string(), agent.id);
        assert_eq!(bridge.get_active_view_mode().to_string(), "agent_chat");

        let routed = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::OpenAgentChat {
                agent_id: agent.id.clone(),
            },
        );
        assert_eq!(routed.active_view_mode_str, "agent_chat");
        assert_eq!(routed.active_agent_id, agent.id);
        assert_eq!(
            routed.active_object_card.as_ref().map(|card| card.id.as_str()),
            Some(agent.id.as_str())
        );
    });
}
