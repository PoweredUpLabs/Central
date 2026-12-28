//! Dewey: `SHL.RAL.210.009.DSK` — Space Overview, opened from the Command Center.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ral_210_009_space_overview_opens_from_pin() {
    common::run_shell(|window| async move {
        // The rail row was removed on Powerline's instruction; a new way in is pending.
        for gone in [
            "SHL.RAL.210.009.DSK",
            "SHL.RAL.210.209.DSK",
            "SHL.RAL.210.207.DSK",
            "SHL.RAL.120.201.DSK",
        ] {
            assert!(
                common::labeled(&window, gone).is_empty(),
                "{gone} is off the rail"
            );
        }
        let bin = common::labeled(&window, "SHL.RAL.240.001.DSK");
        assert_eq!(bin.len(), 1);
        for above in ["SHL.RAL.350.207.DSK", "SHL.RAL.210.210.DSK#text"] {
            for element in common::labeled(&window, above) {
                assert!(
                    bin[0].absolute_position().y > element.absolute_position().y,
                    "Bin is last, below {above}"
                );
            }
        }

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_ne!(bridge.get_active_view_mode().to_string(), "space_overview");
        let dock = common::labeled(&window, "SHL.DOK.110.201.DSK");
        dock[0].single_click(PointerEventButton::Left).await;
        let button = common::labeled(&window, "CVS.DSH.220.101.DSK");
        assert_eq!(button.len(), 1);
        button[0].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_active_view_mode().to_string(), "space_overview");
    });
}
