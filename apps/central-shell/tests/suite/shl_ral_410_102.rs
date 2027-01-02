//! Dewey: `SHL.RAL.410.102.DSK` — the space menu that opens from the chevron beside the
//! space name in the left rail header (Figma `left-side-rail/space-menu`). Mute is left off
//! until there is a mute setting.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ral_410_102_space_menu_opens_from_the_header() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let snapshot = common::reload(&vault);
        common::bind(&window, &snapshot);

        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let managed: Rc<Cell<u32>> = Rc::default();
        let deleted: Rc<Cell<u32>> = Rc::default();
        {
            let managed = managed.clone();
            sidebar.on_toggle_bentos_edit(move || managed.set(managed.get() + 1));
            let deleted = deleted.clone();
            sidebar.on_request_delete_space(move || deleted.set(deleted.get() + 1));
        }

        // Closed until the chevron is pressed.
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.102.DSK@manage"),
            0
        );
        common::labeled(&window, "SHL.RAL.410.102.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        for item in ["settings", "manage", "delete"] {
            assert_eq!(
                common::label_count(&window, &format!("SHL.RAL.410.102.DSK@{item}")),
                1,
                "space menu row {item}"
            );
        }
        assert_eq!(common::label_count(&window, "SHL.RAL.410.102.DSK@mute"), 0);

        common::labeled(&window, "SHL.RAL.410.102.DSK@manage")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(managed.get(), 1, "Manage sections opens the section list");

        common::labeled(&window, "SHL.RAL.410.102.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        common::labeled(&window, "SHL.RAL.410.102.DSK@delete")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(deleted.get(), 1, "Delete space asks to delete");
        // The app answers with the type-the-name box; the collapsed Space section opens to show it.
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.201.DSK@confirm-name"),
            0,
            "confirm box hidden before the app asks"
        );
        sidebar.set_delete_confirm_open(true);
        tick().await;
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.201.DSK@confirm-name"),
            1,
            "Delete space shows the type-the-name box"
        );

        assert!(!bridge.get_settings_modal_open());
        common::labeled(&window, "SHL.RAL.410.102.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        common::labeled(&window, "SHL.RAL.410.102.DSK@settings")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(
            bridge.get_settings_modal_open(),
            "Space settings opens settings"
        );

        // Locking with the menu still open closes it, so it can't stay over the lock screen.
        bridge.set_settings_modal_open(false);
        common::labeled(&window, "SHL.RAL.410.102.DSK@button")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.102.DSK@manage"),
            1
        );
        let settings = window.global::<central_shell::SettingsUiBridge>();
        settings.set_pin_locked(true);
        slint::platform::update_timers_and_animations();
        settings.set_pin_locked(false);
        slint::platform::update_timers_and_animations();
        assert_eq!(
            common::label_count(&window, "SHL.RAL.410.102.DSK@manage"),
            0
        );
    });
}

/// Lets the event loop run once, so property-change handlers fire.
async fn tick() {
    let done = Rc::new(Cell::new(false));
    let waker: Rc<std::cell::RefCell<Option<std::task::Waker>>> = Rc::default();
    {
        let done = done.clone();
        let waker = waker.clone();
        slint::Timer::single_shot(std::time::Duration::from_millis(50), move || {
            done.set(true);
            if let Some(w) = waker.borrow_mut().take() {
                w.wake();
            }
        });
    }
    std::future::poll_fn(move |cx| {
        if done.get() {
            std::task::Poll::Ready(())
        } else {
            *waker.borrow_mut() = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    })
    .await;
}
