//! Dewey: `SHL.RAL.410.103.DSK` and `SHL.RAL.410.104.DSK` — the section menus that open from the
//! ellipsis on a left rail section heading (Figma `left-side-rail/types-menu` and `section-menu`).

mod common;

use std::cell::Cell;
use std::rc::Rc;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ral_410_103_section_menus_open_from_the_heading() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let snapshot = common::reload(&vault);
        common::bind(&window, &snapshot);

        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        let schema = window.global::<central_shell::SchemaUiBridge>();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let hidden: Rc<Cell<bool>> = Rc::default();
        let managed: Rc<Cell<u32>> = Rc::default();
        let edited: Rc<Cell<bool>> = Rc::default();
        {
            let hidden = hidden.clone();
            sidebar.on_set_section_hidden(move |id, hide| {
                hidden.set(id.as_str() == "types" && hide);
            });
            let managed = managed.clone();
            sidebar.on_toggle_bentos_edit(move || managed.set(managed.get() + 1));
            let edited = edited.clone();
            schema.on_open_content_model(move || edited.set(true));
        }

        // Closed until the ellipsis is pressed.
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.103.DSK@new-type"),
            0
        );
        let more = common::labeled(&window, "SHL.RAL.410.103.DSK@button");
        assert_eq!(more.len(), 1, "one ellipsis on the Types heading");
        common::labeled(&window, "SHL.RAL.410.103.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;

        // The Types menu: New type, Edit types, Hide section, Manage sections.
        for item in ["new-type", "edit-types", "hide", "manage"] {
            assert_eq!(
                common::label_count(&window, &format!("SHL.RAL.410.103.DSK@{item}")),
                1,
                "Types menu row {item}"
            );
        }
        // The menu is open: pick Edit types from it.
        common::labeled(&window, "SHL.RAL.410.103.DSK@edit-types")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(edited.get(), "Edit types opens the Object types page");

        common::labeled(&window, "SHL.RAL.410.103.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        common::labeled(&window, "SHL.RAL.410.103.DSK@manage")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(managed.get(), 1, "Manage sections opens the section list");

        common::labeled(&window, "SHL.RAL.410.103.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        common::labeled(&window, "SHL.RAL.410.103.DSK@hide")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(hidden.get(), "Hide section hides Types");

        common::labeled(&window, "SHL.RAL.410.103.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        common::labeled(&window, "SHL.RAL.410.103.DSK@new-type")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(
            bridge.get_new_type_modal_open(),
            "New type opens the new type dialog"
        );
        bridge.set_new_type_modal_open(false);

        // The other headings have the short menu: Hide section and Manage sections only.
        let recent = common::labeled(&window, "SHL.RAL.410.104.DSK@button");
        assert!(
            !recent.is_empty(),
            "Favorites and Recent have an ellipsis too"
        );
        recent[0].single_click(PointerEventButton::Left).await;
        assert_eq!(common::label_count(&window, "SHL.RAL.410.104.DSK@hide"), 1);
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.104.DSK@manage"),
            1
        );
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.104.DSK@new-type"),
            0
        );

        // Locking with the menu still open closes it, so it can't stay over the lock screen.
        let settings = window.global::<central_shell::SettingsUiBridge>();
        settings.set_pin_locked(true);
        slint::platform::update_timers_and_animations();
        settings.set_pin_locked(false);
        slint::platform::update_timers_and_animations();
        assert_eq!(common::label_count(&window, "SHL.RAL.410.104.DSK@hide"), 0);
    });
}
