//! Dewey: `SHL.SPC.220.201.DSK` — clicking a type routes Zone 4 to the query view.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_spc_220_201_click_type_routes_zone4_to_query_view() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        // Empty types are hidden by default (sprint 51); seed a note so the row stays listed.
        vault
            .create_object(common::SPACE, db_core::ObjectType::Note, "Seed note", None)
            .expect("note");
        let snapshot = common::reload(&vault);
        common::bind(&window, &snapshot);

        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_active_view_mode("object_editor".into());
        bridge.set_active_view_tab("shared_data".into());

        let rows = common::labeled(&window, "SHL.SPC.220.201.DSK");
        assert!(rows.len() >= 2, "type rows {}", rows.len());
        let note = rows
            .iter()
            .find(|row| common::accessible_text(row.accessible_value()) == "note")
            .expect("note type row");
        note.single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_selected_type_key().to_string(), "note");
        assert_eq!(bridge.get_selected_type_name().to_string(), "Page / Note");
        assert_eq!(bridge.get_active_view_mode().to_string(), "query_view");
        assert_eq!(bridge.get_active_view_tab().to_string(), "table");
    });
}
