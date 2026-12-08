//! Dewey: `SHL.SPC.220.202.DSK` — New Type popover creates a custom type.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn shl_spc_220_202_new_type_popover_creates_custom_type() {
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
        let button = common::labeled(&window, "SHL.SPC.220.202.DSK");
        assert_eq!(
            common::accessible_text(button[0].accessible_value()),
            "open"
        );
        bridge.set_new_type_name("Vendor".into());
        bridge.set_new_type_props_csv("Status, Notes".into());

        let save = common::by_id(&window, "CentralWin11Shell::save-custom-type");
        assert_eq!(save.len(), 1);
        save[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(!bridge.get_new_type_modal_open());
        assert!(bridge.get_space_type_counts().contains("vendor:0"));
        assert_eq!(bridge.get_selected_type_key().to_string(), "vendor");
        assert_eq!(bridge.get_active_view_mode().to_string(), "query_view");
    });
}
