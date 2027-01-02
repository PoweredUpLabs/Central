//! Dewey: `SHL.RAL.210.004.DSK` — saved view navigation links.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ral_210_004_saved_view_nav_opens_layout() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let view = vault
            .create_object(common::SPACE, db_core::ObjectType::View, "Open tasks", None)
            .expect("view");
        vault
            .set_object_property(&view.id, "layout_mode", "select", "kanban", true)
            .expect("layout");
        let snapshot = common::reload(&vault);
        assert!(snapshot.space_saved_views_summary.contains("Open tasks"));
        assert_eq!(snapshot.ui_space_saved_views[0].detail, "kanban");
        common::bind(&window, &snapshot);
        // Saved views stay hidden in the left rail (Figma left-side-rail/default).
        assert!(common::labeled(&window, "SHL.RAL.210.004.DSK@!section@!toggle").is_empty());
        window
            .global::<central_shell::SidebarUiBridge>()
            .set_show_saved_views_section(true);

        let links = common::labeled(&window, "SHL.RAL.210.004.DSK@!section@!toggle");
        assert_eq!(links.len(), 1);
        assert_eq!(
            common::accessible_text(links[0].accessible_value()),
            view.id
        );
        links[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_active_saved_view_id().to_string(), view.id);
        assert_eq!(bridge.get_active_view_tab().to_string(), "kanban");
        assert_eq!(bridge.get_active_view_mode().to_string(), "query_view");

        let routed = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::OpenView {
                view_id: view.id.clone(),
            },
        );
        assert_eq!(routed.active_view_tab, "kanban");
        assert_eq!(routed.active_view_mode_str, "query_view");
        assert_eq!(routed.active_saved_view_id, view.id);
    });
}
