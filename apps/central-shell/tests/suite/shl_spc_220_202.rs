//! Dewey: `SHL.SPC.220.202.DSK` — New Type dialog creates a custom type.

mod common;

use common::sprint23::replace_text;
use common::{click_label, labeled};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

pub fn shl_spc_220_202_new_type_popover_creates_custom_type() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let snapshot = common::reload(&vault);
        common::bind(&window, &snapshot);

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

        let closed = labeled(&window, "SHL.SPC.220.202.DSK@closed");
        assert_eq!(closed.len(), 1);
        closed[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(bridge.get_new_type_modal_open());

        let dialog = labeled(&window, "SHL.SPC.220.202.DSK@dialog");
        assert_eq!(dialog.len(), 1, "modal frame");

        replace_text(&window, "SHL.SPC.220.202.DSK@name", "Vendor").await;
        replace_text(&window, "SHL.SPC.220.202.DSK@properties", "Status, Notes").await;

        click_label(&window, "SHL.SPC.220.202.DSK@save").await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(!bridge.get_new_type_modal_open());
        assert!(bridge.get_space_type_counts().contains("vendor:0"));
        assert_eq!(bridge.get_selected_type_key().to_string(), "vendor");
        assert_eq!(bridge.get_active_view_mode().to_string(), "query_view");
    });
}
