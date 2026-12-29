//! Dewey: `SHL.DOK.110.201.DSK` — Command Center pin is always present; plugin pins are separate.

use i_slint_backend_testing::ElementHandle;
use slint::platform::WindowEvent;
use slint::ComponentHandle;

pub fn shl_dok_110_201_command_center_pin() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        let cc: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.DOK.110.201.DSK").collect();
        assert_eq!(cc.len(), 1);
        assert!(
            ElementHandle::find_by_accessible_label(&window, "SHL.DOK.120.201.DSK")
                .next()
                .is_none()
        );
        // Icon only; "Command Center" names it on hover (Figma `dock-command-center`).
        let tips = |w: &central_shell::CentralShell| {
            ElementHandle::find_by_accessible_label(w, "SHL.ENT.011.059.DSK").count()
        };
        let before = tips(&window);
        let (at, size) = (cc[0].absolute_position(), cc[0].size());
        window.window().dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(
                at.x + size.width / 2.0,
                at.y + size.height / 2.0,
            ),
        });
        assert_eq!(
            tips(&window),
            before + 1,
            "hover shows the Command Center tooltip"
        );
        window.window().dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(600.0, 600.0),
        });
        assert_eq!(
            tips(&window),
            before,
            "the tooltip goes when the pointer leaves"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
