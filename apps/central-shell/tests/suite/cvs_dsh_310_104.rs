//! Dewey: `CVS.DSH.310.104.DSK` — StorageHealthCard.

use central_shell::dashboard::format_storage_health;
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn cvs_dsh_310_104_storage_health_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let dash = window.global::<central_shell::CvsDsh>();
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let card: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.310.104.DSK").collect();
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_storage_health(0, 1024).as_str())
        );

        dash.set_storage_used_mb(820);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_storage_health(820, 1024).as_str())
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
