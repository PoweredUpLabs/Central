//! Dewey: `CVS.DSH.220.101.DSK` — Space Overview dashboard view.

use central_shell::dashboard::format_space_overview;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn cvs_dsh_220_101_space_overview_dashboard_view() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let dash = window.global::<central_shell::CvsDsh>();
        bridge.set_active_space_id("space-field".into());
        bridge.set_active_space_name("Field Studio".into());
        // Arrive in the space first; going somewhere else closes an open dashboard.
        settle().await;
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let overview: Vec<_> = dewey_select(&window, "CVS.DSH.220.101.DSK@!open");
        assert_eq!(overview.len(), 1);
        assert_eq!(
            overview[0].accessible_value().as_deref(),
            Some(format_space_overview(false, "space-field", "Field Studio").as_str())
        );

        overview[0].single_click(PointerEventButton::Left).await;
        assert_eq!(dash.get_scope().as_str(), "space_overview");
        assert_eq!(
            overview[0].accessible_value().as_deref(),
            Some(format_space_overview(true, "space-field", "Field Studio").as_str())
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

/// Lets `changed` handlers run.
async fn settle() {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    slint::Timer::single_shot(std::time::Duration::from_millis(20), move || {
        let _ = tx.send(());
    });
    while rx.try_recv().is_err() {
        let mut yielded = false;
        std::future::poll_fn(move |cx| {
            if yielded {
                std::task::Poll::Ready(())
            } else {
                yielded = true;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        })
        .await;
    }
}

include!("support/dewey_select.rs");
