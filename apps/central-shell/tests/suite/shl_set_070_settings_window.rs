//! Settings window and the Lock Central dialog, in Anytype's settings layout.
//! Dewey: `SHL.SET.070.001.DSK`–`SHL.SET.070.010.DSK` and `SHL.SET.070.012.DSK` (the eleven pages),
//! `SHL.SET.410.001.DSK` (Lock Central dialog · PIN).

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton};
use slint::ComponentHandle;

use central_shell::{CentralShell, CentralUiBridge, SettingsUiBridge};

fn found(window: &CentralShell, code: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, code).collect()
}

fn one(window: &CentralShell, code: &str) -> ElementHandle {
    let all = found(window, code);
    assert_eq!(all.len(), 1, "expected one element labelled {code}");
    all.into_iter().next().unwrap()
}

fn run<Fut>(f: impl FnOnce(CentralShell) -> Fut + 'static)
where
    Fut: std::future::Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

async fn open_settings(window: &CentralShell) {
    ElementHandle::find_by_element_id(window, "CentralShell::open-settings")
        .next()
        .expect("settings opener")
        .single_click(PointerEventButton::Left)
        .await;
}

const PAGES: [(&str, &str, &str); 11] = [
    ("identity", "SHL.SET.070.002.DSK", "Identity"),
    ("appearance", "SHL.SET.070.003.DSK", "Appearance"),
    ("editor", "SHL.SET.070.004.DSK", "Editor"),
    ("language", "SHL.SET.070.005.DSK", "Language & region"),
    ("security", "SHL.SET.070.001.DSK", "Security"),
    ("vault", "SHL.SET.070.006.DSK", "Vault & storage"),
    ("devices", "SHL.SET.070.007.DSK", "Devices"),
    ("api", "SHL.SET.070.008.DSK", "API keys"),
    ("privacy", "SHL.SET.070.012.DSK", "Privacy & sharing"),
    ("shortcuts", "SHL.SET.070.009.DSK", "Shortcuts & help"),
    ("updates", "SHL.SET.070.010.DSK", "Updates"),
];

/// The settings window opens in the content area with Anytype's page list on the left,
/// shows one page at a time, and closes from the gear, Esc or moving elsewhere.
pub fn shl_set_070_001_settings_window_pages() {
    run(|window| async move {
        let ui = window.global::<CentralUiBridge>();
        let settings = window.global::<SettingsUiBridge>();
        assert!(found(&window, "SHL.SET.070.002.DSK").is_empty());

        open_settings(&window).await;
        assert!(ui.get_settings_modal_open());
        // Opens on Identity, like Anytype's account page.
        let identity = one(&window, "SHL.SET.070.002.DSK");
        assert_eq!(identity.accessible_value().as_deref(), Some("Identity"));

        // The page list sits left of the page and lists all eleven pages in order.
        let nav: Vec<String> = PAGES
            .iter()
            .map(|(_, code, _)| {
                let item = one(&window, &format!("{code}-nav"));
                assert!(
                    item.absolute_position().x < identity.absolute_position().x,
                    "page list is left of the page"
                );
                item.accessible_value().unwrap_or_default().to_string()
            })
            .collect();
        assert_eq!(
            nav,
            PAGES.iter().map(|(page, _, _)| *page).collect::<Vec<_>>()
        );
        let mut ys: Vec<f32> = PAGES
            .iter()
            .map(|(_, code, _)| one(&window, &format!("{code}-nav")).absolute_position().y)
            .collect();
        let order: Vec<f32> = ys.clone();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(ys, order, "pages listed top to bottom in Figma order");

        // Each page shows alone, with its title.
        for (page, code, title) in PAGES {
            one(&window, &format!("{code}-nav"))
                .single_click(PointerEventButton::Left)
                .await;
            assert_eq!(settings.get_settings_tab(), page);
            // Privacy & sharing's view tabs share the page code, so look for the page.
            assert!(
                found(&window, code)
                    .iter()
                    .any(|e| e.accessible_value().as_deref() == Some(title)),
                "{code} shows {title}"
            );
            assert_eq!(
                one(&window, &format!("{code}-nav")).accessible_checked(),
                Some(true)
            );
            for (_, other, _) in PAGES.iter().filter(|(p, _, _)| *p != page) {
                assert!(found(&window, other).is_empty(), "{other} hidden on {page}");
            }
        }

        // Updates shows the running version.
        settings.set_app_version("26.12.3".into());
        assert_eq!(
            one(&window, "SHL.SET.270.201.DSK")
                .accessible_value()
                .as_deref(),
            Some("26.12.3|")
        );

        // Esc closes; the gear opens and closes; moving to another view closes.
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                text: Key::Escape.into(),
            });
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::KeyReleased {
                text: Key::Escape.into(),
            });
        assert!(!ui.get_settings_modal_open(), "Esc closes settings");
        open_settings(&window).await;
        assert!(ui.get_settings_modal_open());
        // It reopens on the page you left.
        one(&window, "SHL.SET.070.010.DSK");
        open_settings(&window).await;
        assert!(
            !ui.get_settings_modal_open(),
            "the gear closes settings too"
        );
        open_settings(&window).await;
        ui.set_active_view_mode("object_editor".into());
        wait(50).await;
        assert!(
            !ui.get_settings_modal_open(),
            "moving elsewhere leaves settings"
        );
    });
}

/// Turning on the lock opens the Lock Central dialog: six digits, twice, then Turn on PIN.
/// Turning it off clears the PIN. The vault key is never asked for.
pub fn shl_set_410_001_pin_dialog() {
    run(|window| async move {
        let settings = window.global::<SettingsUiBridge>();
        let set_pins = Rc::new(RefCell::new(Vec::<String>::new()));
        {
            let set_pins = set_pins.clone();
            let weak = window.as_weak();
            settings.on_set_pin(move |pin| {
                set_pins.borrow_mut().push(pin.to_string());
                let window = weak.upgrade().unwrap();
                window.global::<SettingsUiBridge>().set_pin_set(true);
            });
        }
        let cleared = Rc::new(RefCell::new(0));
        {
            let cleared = cleared.clone();
            let weak = window.as_weak();
            settings.on_clear_pin(move || {
                *cleared.borrow_mut() += 1;
                weak.upgrade()
                    .unwrap()
                    .global::<SettingsUiBridge>()
                    .set_pin_set(false);
            });
        }

        open_settings(&window).await;
        one(&window, "SHL.SET.070.001.DSK-nav")
            .single_click(PointerEventButton::Left)
            .await;
        let lock = one(&window, "SHL.SET.250.202.DSK");
        assert_eq!(lock.accessible_checked(), Some(false));
        assert!(found(&window, "SHL.SET.250.303.DSK-change").is_empty());
        assert!(found(&window, "SHL.SET.410.001.DSK").is_empty());

        lock.single_click(PointerEventButton::Left).await;
        let dialog = one(&window, "SHL.SET.410.001.DSK");
        assert_eq!(dialog.accessible_value().as_deref(), Some("turn-on"));
        let save = one(&window, "SHL.SET.410.001.DSK-save");
        assert_eq!(save.accessible_enabled(), Some(false));

        // Two different PINs keep the button off.
        one(&window, "SHL.SET.410.001.DSK-new").set_accessible_value("424242");
        one(&window, "SHL.SET.410.001.DSK-repeat").set_accessible_value("424243");
        assert_eq!(settings.get_lock_new(), "424242");
        assert_eq!(save.accessible_enabled(), Some(false));
        save.single_click(PointerEventButton::Left).await;
        assert!(set_pins.borrow().is_empty());

        // Cancel closes without a PIN.
        one(&window, "SHL.SET.410.001.DSK-cancel")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(found(&window, "SHL.SET.410.001.DSK").is_empty());
        assert_eq!(settings.get_lock_new(), "");
        assert!(!settings.get_pin_set());

        // Matching PINs turn the lock on.
        one(&window, "SHL.SET.250.202.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "SHL.SET.410.001.DSK-new").set_accessible_value("424242");
        one(&window, "SHL.SET.410.001.DSK-repeat").set_accessible_value("424242");
        let save = one(&window, "SHL.SET.410.001.DSK-save");
        assert_eq!(save.accessible_enabled(), Some(true));
        save.single_click(PointerEventButton::Left).await;
        assert_eq!(*set_pins.borrow(), ["424242"]);
        assert!(
            found(&window, "SHL.SET.410.001.DSK").is_empty(),
            "dialog closes"
        );
        assert_eq!(settings.get_lock_new(), "", "the PIN is not kept in the UI");
        assert_eq!(
            one(&window, "SHL.SET.250.202.DSK").accessible_checked(),
            Some(true)
        );

        // With the lock on: Change PIN and the idle timer show.
        one(&window, "SHL.SET.250.304.DSK");
        one(&window, "SHL.SET.250.303.DSK-change")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            one(&window, "SHL.SET.410.001.DSK")
                .accessible_value()
                .as_deref(),
            Some("change")
        );
        one(&window, "SHL.SET.410.001.DSK-cancel")
            .single_click(PointerEventButton::Left)
            .await;

        // A PIN the backend refuses keeps the dialog open with its message.
        settings.on_set_pin({
            let weak = window.as_weak();
            move |_| {
                weak.upgrade()
                    .unwrap()
                    .global::<SettingsUiBridge>()
                    .set_last_error("PIN must be at least 4 digits".into());
            }
        });
        one(&window, "SHL.SET.250.303.DSK-change")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "SHL.SET.410.001.DSK-new").set_accessible_value("123456");
        one(&window, "SHL.SET.410.001.DSK-repeat").set_accessible_value("123456");
        one(&window, "SHL.SET.410.001.DSK-save")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "SHL.SET.410.001.DSK");
        one(&window, "SHL.SET.410.001.DSK-cancel")
            .single_click(PointerEventButton::Left)
            .await;

        // Turning the switch off clears the PIN.
        one(&window, "SHL.SET.250.202.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(*cleared.borrow(), 1);
        assert_eq!(
            one(&window, "SHL.SET.250.202.DSK").accessible_checked(),
            Some(false)
        );
        assert!(found(&window, "SHL.SET.410.001.DSK").is_empty());
    });
}

fn choice(window: &CentralShell, code: &str, value: &str) -> ElementHandle {
    found(window, code)
        .into_iter()
        .find(|e| e.accessible_value().as_deref() == Some(value))
        .unwrap_or_else(|| panic!("{code} has no {value} choice"))
}

/// The dialog's PIN | Password choice switches to the password dialog: eight characters or
/// more, twice. Security then offers "Unlock with" and "Change password", and the unlock
/// screen asks for the password.
pub fn shl_set_410_002_password_dialog() {
    run(|window| async move {
        let settings = window.global::<SettingsUiBridge>();
        let passwords = Rc::new(RefCell::new(Vec::<String>::new()));
        {
            let passwords = passwords.clone();
            let weak = window.as_weak();
            settings.on_set_password(move |password| {
                passwords.borrow_mut().push(password.to_string());
                let window = weak.upgrade().unwrap();
                let settings = window.global::<SettingsUiBridge>();
                settings.set_pin_set(true);
                settings.set_lock_kind("password".into());
            });
        }

        open_settings(&window).await;
        one(&window, "SHL.SET.070.001.DSK-nav")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(found(&window, "SHL.SET.250.202.DSK-unlock-with").is_empty());
        one(&window, "SHL.SET.250.202.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "SHL.SET.410.001.DSK");
        assert_eq!(
            choice(&window, "SHL.SET.250.202.DSK-kind", "PIN").accessible_checked(),
            Some(true)
        );
        choice(&window, "SHL.SET.250.202.DSK-kind", "Password")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(found(&window, "SHL.SET.410.001.DSK").is_empty());
        let dialog = one(&window, "SHL.SET.410.002.DSK");
        assert_eq!(dialog.accessible_value().as_deref(), Some("turn-on"));
        let save = one(&window, "SHL.SET.410.002.DSK-save");

        // Under eight characters, or two different passwords, keep the button off.
        one(&window, "SHL.SET.410.002.DSK-new").set_accessible_value("short");
        one(&window, "SHL.SET.410.002.DSK-repeat").set_accessible_value("short");
        assert_eq!(save.accessible_enabled(), Some(false));
        one(&window, "SHL.SET.410.002.DSK-new").set_accessible_value("maple canyon");
        one(&window, "SHL.SET.410.002.DSK-repeat").set_accessible_value("maple canyoN");
        assert_eq!(save.accessible_enabled(), Some(false));
        save.single_click(PointerEventButton::Left).await;
        assert!(passwords.borrow().is_empty());

        one(&window, "SHL.SET.410.002.DSK-repeat").set_accessible_value("maple canyon");
        let save = one(&window, "SHL.SET.410.002.DSK-save");
        assert_eq!(save.accessible_enabled(), Some(true));
        save.single_click(PointerEventButton::Left).await;
        assert_eq!(*passwords.borrow(), ["maple canyon"]);
        assert!(found(&window, "SHL.SET.410.002.DSK").is_empty());
        assert_eq!(
            settings.get_lock_new(),
            "",
            "the password is not kept in the UI"
        );

        // Security now says the password is on and offers to change it or go back to a PIN.
        one(&window, "SHL.SET.250.305.DSK");
        assert!(found(&window, "SHL.SET.250.303.DSK-change").is_empty());
        assert_eq!(
            choice(&window, "SHL.SET.250.202.DSK-unlock-with", "Password").accessible_checked(),
            Some(true)
        );
        one(&window, "SHL.SET.250.305.DSK-change")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            one(&window, "SHL.SET.410.002.DSK")
                .accessible_value()
                .as_deref(),
            Some("change")
        );
        one(&window, "SHL.SET.410.002.DSK-cancel")
            .single_click(PointerEventButton::Left)
            .await;
        choice(&window, "SHL.SET.250.202.DSK-unlock-with", "PIN")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            one(&window, "SHL.SET.410.001.DSK")
                .accessible_value()
                .as_deref(),
            Some("turn-on")
        );
        one(&window, "SHL.SET.410.001.DSK-cancel")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            settings.get_lock_kind(),
            "password",
            "cancel keeps the password"
        );

        // Locked: the unlock screen asks for the password, not PIN boxes.
        settings.set_pin_locked(true);
        one(&window, "SHL.SET.060.002.DSK");
        assert!(found(&window, "SHL.SET.060.001.DSK").is_empty());
        one(&window, "SHL.SET.250.305.DSK-lock-input");
        assert!(found(&window, "SHL.SET.250.303.DSK-lock-input").is_empty());
    });
}

// `changed` handlers run on the next turn of the event loop.
async fn wait(ms: u64) {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    slint::Timer::single_shot(std::time::Duration::from_millis(ms), move || {
        let _ = tx.send(());
    });
    loop {
        if rx.try_recv().is_ok() {
            return;
        }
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
