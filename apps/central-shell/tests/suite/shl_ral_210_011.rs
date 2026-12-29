//! Dewey: `SHL.RAL.210.011.DSK` — pinned objects at the top of the left rail, apart from favorites.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ral_210_011_pinned_objects_open_from_the_rail() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let pinned = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Note,
                "Reading list",
                None,
            )
            .expect("pinned note");
        let other = vault
            .create_object(common::SPACE, db_core::ObjectType::Note, "Not pinned", None)
            .expect("other note");
        vault
            .set_object_property(&pinned.id, "pinned", "checkbox", "true", true)
            .expect("pin");
        let snapshot = common::reload(&vault);
        assert_eq!(snapshot.ui_space_pinned.len(), 1);
        assert_eq!(snapshot.ui_space_pinned[0].title, "Reading list");
        assert!(
            snapshot.ui_space_favorites.is_empty(),
            "pins are not favorites"
        );
        common::bind(&window, &snapshot);

        let rows = common::labeled(&window, "SHL.RAL.210.011.DSK@!section@!toggle");
        assert_eq!(rows.len(), 1, "one pinned row");
        assert_eq!(
            common::accessible_text(rows[0].accessible_value()),
            format!("open:{}", pinned.id)
        );
        rows[0].single_click(PointerEventButton::Left).await;
        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_active_view_mode().to_string(), "object_editor");
        assert_ne!(pinned.id, other.id);
    });
}
