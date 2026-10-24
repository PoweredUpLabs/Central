//! Dewey: `CVS.DSH.210.101.DSK` — Global Master Command Center view.

use std::rc::Rc;

use central_shell::dashboard::format_command_center;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, ModelRc, VecModel};

fn space(id: &str, name: &str) -> central_shell::UiSpace {
    central_shell::UiSpace {
        id: id.into(),
        name: name.into(),
        icon: "lock".into(),
        is_private: true,
        is_active: true,
        object_count: 1,
    }
}

#[test]
fn cvs_dsh_210_101_global_command_center_view() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let dash = window.global::<central_shell::CvsDsh>();
        bridge.set_spaces(ModelRc::from(Rc::new(VecModel::from(vec![
            space("space-personal-vault", "Personal Vault"),
            space("space-field", "Field Studio"),
        ]))));
        dash.set_priority_count(4);
        dash.set_collision_count(1);
        dash.set_ai_status("Local ready".into());
        dash.set_timeline_label("No cross-space events yet".into());
        dash.set_scope("space_overview".into());
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let command: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.210.101.DSK").collect();
        assert_eq!(command.len(), 1);
        assert_eq!(
            command[0].accessible_value().as_deref(),
            Some(
                format_command_center(
                    false,
                    2,
                    4,
                    1,
                    "Local ready",
                    "No cross-space events yet"
                )
                .as_str()
            )
        );

        command[0].single_click(PointerEventButton::Left).await;
        assert_eq!(dash.get_scope().as_str(), "command_center");
        assert_eq!(
            command[0].accessible_value().as_deref(),
            Some(
                format_command_center(true, 2, 4, 1, "Local ready", "No cross-space events yet")
                    .as_str()
            )
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
