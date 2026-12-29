//! Dewey: `SHL.DOK.110.201.DSK`, `SHL.RAL.210.009.DSK`, `CVS.SCM.010.001.DSK` — no
//! buttons float over the canvas any more, as in Anytype. The Command Center pin opens
//! the Command Center dashboard (`CVS.DSH.210.101.DSK`), the Overview row opens the
//! Space Overview dashboard (`CVS.DSH.220.101.DSK`), going somewhere else or Close
//! shuts it, and the type library opens from a "Type library" row in the sidebar.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::cell::Cell;
use std::rc::Rc;

fn one(window: &central_shell::CentralShell, key: &str) -> ElementHandle {
    let found = dewey_select(window, key);
    assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
    found.into_iter().next().expect(key)
}

async fn yield_now() {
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
    .await
}

/// Lets `changed` handlers run.
async fn settle() {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    slint::Timer::single_shot(std::time::Duration::from_millis(20), move || {
        let _ = tx.send(());
    });
    while rx.try_recv().is_err() {
        yield_now().await;
    }
}

pub fn shl_ral_dashboard_openers() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        // Give the rail its sections: a shell with no snapshot draws none of them.
        let _vault_dir = tempfile::tempdir().expect("vault dir");
        let _vault = db_core::VaultManager::init_or_load(_vault_dir.path()).expect("vault");
        central_shell::bind_snapshot_to_slint(
            &window,
            &ui_bridge::UiViewportSnapshot::from_vault(&_vault, "space-personal-vault"),
        );
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let dash = window.global::<central_shell::CvsDsh>();
        let opened = Rc::new(Cell::new(0));
        let count = Rc::clone(&opened);
        window
            .global::<central_shell::SchemaUiBridge>()
            .on_open_content_model(move || count.set(count.get() + 1));

        // Nothing floats over the canvas: no Command Center, Space Overview or Types
        // buttons while the dashboard is closed.
        assert!(!dash.get_open());
        assert!(dewey_select(&window, "CVS.DSH.210.101.DSK").is_empty());
        assert!(dewey_select(&window, "CVS.DSH.220.101.DSK").is_empty());
        for gone in ["Command Center", "Space Overview", "Types"] {
            let floating: Vec<_> = ElementHandle::find_by_accessible_label(&window, gone)
                .filter(|el| el.absolute_position().x >= 400.0)
                .collect();
            assert!(floating.is_empty(), "{gone} still floats over the canvas");
        }

        // The type library opens from the sidebar's Types section.
        let library = one(&window, "CVS.SCM.010.001.DSK");
        let types = one(&window, "SHL.RAL.210.002.DSK@!toggle");
        assert!(
            library.absolute_position().x < 400.0,
            "Type library is in the sidebar"
        );
        assert!(library.absolute_position().y > types.absolute_position().y);
        library.single_click(PointerEventButton::Left).await;
        assert_eq!(opened.get(), 1);

        // The Command Center pin opens the Command Center dashboard.
        one(&window, "SHL.DOK.110.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        assert!(dash.get_open());
        assert_eq!(dash.get_scope().as_str(), "command_center");
        assert_eq!(bridge.get_channels_active_pin().as_str(), "command_center");

        // Close shuts it and lets the pin go.
        one(&window, "CVS.DSH.010.001.DSK@close")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        assert!(!dash.get_open());
        assert_eq!(bridge.get_channels_active_pin().as_str(), "");

        // The Overview row was removed on Powerline's instruction (a new way in is
        // pending): the Command Center's button opens the Space Overview dashboard.
        one(&window, "SHL.DOK.110.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        one(&window, "CVS.DSH.220.101.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        assert!(dash.get_open());
        assert_eq!(dash.get_scope().as_str(), "space_overview");

        // Going to a type's objects closes it.
        bridge.set_selected_type_key("note".into());
        bridge.set_active_view_mode("query_view".into());
        settle().await;
        assert!(!dash.get_open());

        // Command Center, then opening an object, closes it too.
        one(&window, "SHL.DOK.110.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        assert!(dash.get_open());
        bridge.set_active_view_mode("object_editor".into());
        settle().await;
        assert!(!dash.get_open());
        assert_eq!(bridge.get_channels_active_pin().as_str(), "");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
