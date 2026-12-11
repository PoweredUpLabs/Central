//! Dewey: `SHL.SPC.220.202.DSK` — New Type popover creates a custom type.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

pub fn shl_spc_220_202_new_type_popover_creates_custom_type() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let vault = Rc::new(RefCell::new(vault));
        let vault_for_create = vault.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_create_custom_type(move |name, props| {
                let mut vault = vault_for_create.borrow_mut();
                let snapshot = common::apply(
                    &mut vault,
                    &ui_bridge::UiIntent::CreateCustomType {
                        name: name.to_string(),
                        default_properties_csv: props.to_string(),
                    },
                );
                assert!(
                    snapshot.space_type_counts.contains("vendor:0"),
                    "{}",
                    snapshot.space_type_counts
                );
                assert_eq!(snapshot.selected_type_key, "vendor");
                assert_eq!(snapshot.active_view_mode_str, "query_view");
                drop(vault);
                if let Some(win) = weak.upgrade() {
                    common::bind(&win, &snapshot);
                }
            });

        let button = common::labeled(&window, "SHL.SPC.220.202.DSK");
        assert_eq!(button.len(), 1);
        assert_eq!(
            common::accessible_text(button[0].accessible_value()),
            "closed"
        );
        button[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(bridge.get_new_type_modal_open());
        let button = common::labeled(&window, "SHL.SPC.220.202.DSK@open");
        assert_eq!(button.len(), 1, "trigger reports open");

        // The dialog (New space style) reports its frame, fields and buttons.
        assert_eq!(
            common::label_count(&window, "SHL.SPC.220.202.DSK@dialog#groupbox"),
            1
        );
        let name = common::labeled(&window, "SHL.SPC.220.202.DSK@name");
        assert_eq!(name.len(), 1, "name field");
        name[0].set_accessible_value("Vendor");
        assert_eq!(bridge.get_new_type_name().to_string(), "Vendor");
        let props = common::labeled(&window, "SHL.SPC.220.202.DSK@properties");
        assert_eq!(props.len(), 1, "properties field");
        props[0].set_accessible_value("Status, Notes");
        assert_eq!(
            common::label_count(&window, "SHL.SPC.220.202.DSK@cancel#button"),
            1
        );

        let save = common::labeled(&window, "SHL.SPC.220.202.DSK@save#button");
        assert_eq!(save.len(), 1);
        save[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(!bridge.get_new_type_modal_open());
        assert!(bridge.get_space_type_counts().contains("vendor:0"));
        assert_eq!(bridge.get_selected_type_key().to_string(), "vendor");
        assert_eq!(bridge.get_active_view_mode().to_string(), "query_view");
    });
}
