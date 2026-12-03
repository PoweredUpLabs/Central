//! Dewey: `SHL.SPC.230.101.DSK` — pinned favorites list.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_spc_230_101_pinned_favorites_list() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let note = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Note,
                "Pinned page",
                None,
            )
            .expect("note");
        vault
            .set_object_property(&note.id, "favorite", "checkbox", "true", true)
            .expect("pin");
        let snapshot = common::reload(&vault);
        assert_eq!(snapshot.sidebar.favorites.len(), 1);
        assert!(snapshot.space_favorites_summary.contains("Pinned page"));
        common::bind(&window, &snapshot);

        let list = common::labeled(&window, "SHL.SPC.230.101.DSK#text");
        assert_eq!(list.len(), 1);
        let summary = common::accessible_text(list[0].accessible_value());
        assert_eq!(summary, snapshot.space_favorites_summary);
        assert!(summary.contains("Pinned page"), "{summary}");

        let link = common::labeled(&window, &format!("SHL.SPC.230.101.DSK@open:{}", note.id));
        assert_eq!(link.len(), 1);
        assert_eq!(
            common::accessible_text(link[0].accessible_value()),
            format!("open:{}", note.id)
        );
        link[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            window
                .global::<central_shell::CentralUiBridge>()
                .get_active_view_mode()
                .to_string(),
            "object_editor"
        );
    });
}
