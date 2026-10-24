//! Dewey: `SHL.SPC.110.201.DSK` — Space Overview pin in the space rail.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

#[test]
fn shl_spc_110_201_space_overview_opens_from_pin() {
    common::run_shell(|window| async move {
        let pin = common::labeled(&window, "SHL.SPC.110.201.DSK");
        assert_eq!(pin.len(), 1);
        assert_eq!(common::accessible_text(pin[0].accessible_value()), "closed");
        pin[0].single_click(PointerEventButton::Left).await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_active_view_mode().to_string(), "space_overview");
        let pin = common::labeled(&window, "SHL.SPC.110.201.DSK");
        assert_eq!(common::accessible_text(pin[0].accessible_value()), "open");
    });
}
