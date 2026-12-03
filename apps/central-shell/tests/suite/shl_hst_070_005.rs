//! Dewey: `SHL.HST.070.005.LNX` — scale factor changes keep logical layout.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn shl_hst_070_005_scale_factor_change_keeps_layout() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        // Wide enough that channels + space rails are visible (>= 760px).
        window
            .window()
            .set_size(slint::LogicalSize::new(1600.0, 900.0));
        slint::platform::update_timers_and_animations();

        let measure = |window: &central_shell::CentralShell| {
            [
                "SHL.CHN.010.001.DSK#navigation",
                "SHL.SPC.010.001.DSK#text",
                "SHL.TOP.010.001.DSK",
            ]
            .into_iter()
            .map(|label| {
                let frames: Vec<_> =
                    dewey_select(window, label);
                assert_eq!(frames.len(), 1, "missing {label}");
                let size = frames[0].size();
                (size.width, size.height)
            })
            .collect::<Vec<_>>()
        };

        let baseline = measure(&window);
        for factor in [1.0_f32, 1.25, 2.0] {
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
                    scale_factor: factor,
                });
            slint::platform::update_timers_and_animations();
            let sizes = measure(&window);
            assert_eq!(
                sizes, baseline,
                "logical zone sizes changed at scale {factor}"
            );
        }

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
