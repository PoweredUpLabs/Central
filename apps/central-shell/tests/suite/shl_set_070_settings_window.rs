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

fn run_software<Fut>(f: impl FnOnce(CentralShell) -> Fut + 'static)
where
    Fut: std::future::Future<Output = ()> + 'static,
{
    slint::platform::set_platform(Box::new(::i_slint_backend_testing::TestingBackend::new(
        ::i_slint_backend_testing::TestingBackendOptions {
            mock_time: false,
            threading: true,
            renderer_name: Some("software".into()),
        },
    )))
    .expect("testing backend already initialized");
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// Sign out lives in the start menu's account menu (SHL.STM.410.005), not on Security.
async fn open_sign_out(window: &CentralShell) {
    window
        .global::<central_shell::CentralUiBridge>()
        .set_start_menu_open(true);
    slint::platform::update_timers_and_animations();
    one(window, "SHL.STM.410.005.DSK")
        .single_click(PointerEventButton::Left)
        .await;
    found(window, "SHL.ENT.011.074.DSK")
        .into_iter()
        .find(|row| row.accessible_value().as_deref() == Some("sign-out"))
        .expect("Sign out row in the account menu")
        .single_click(PointerEventButton::Left)
        .await;
}

async fn open_settings(window: &CentralShell) {
    window
        .global::<central_shell::CentralUiBridge>()
        .set_settings_modal_open(true);
    slint::platform::update_timers_and_animations();
}

const PAGES: [(&str, &str, &str); 16] = [
    ("general", "SHL.SET.080.006.DSK", "General"),
    ("notifications", "SHL.SET.080.002.DSK", "Notifications"),
    ("security", "SHL.SET.070.001.DSK", "Security"),
    ("identity", "SHL.SET.070.002.DSK", "Identity"),
    ("appearance", "SHL.SET.070.003.DSK", "Appearance"),
    ("editor", "SHL.SET.070.004.DSK", "Editor"),
    ("language", "SHL.SET.070.005.DSK", "Language & region"),
    ("vault", "SHL.SET.070.006.DSK", "Vault & storage"),
    ("devices", "SHL.SET.070.007.DSK", "Devices"),
    ("api", "SHL.SET.070.008.DSK", "APIs & MCPs"),
    ("privacy", "SHL.SET.070.012.DSK", "Privacy & sharing"),
    ("keybindings", "SHL.SET.070.015.DSK", "Key bindings"),
    ("shortcuts", "SHL.SET.070.009.DSK", "Shortcuts & help"),
    ("updates", "SHL.SET.070.010.DSK", "Updates"),
    ("types", "SHL.SET.070.016.DSK", "Object types"),
    ("properties", "SHL.SET.080.007.DSK", "Properties"),
];

/// The settings window opens in the content area with Anytype's page list on the left,
/// shows one page at a time, and closes on Esc or moving elsewhere.
pub fn shl_set_070_001_settings_window_pages() {
    run(|window| async move {
        let ui = window.global::<CentralUiBridge>();
        let settings = window.global::<SettingsUiBridge>();
        assert!(found(&window, "SHL.SET.080.006.DSK").is_empty());

        open_settings(&window).await;
        assert!(ui.get_settings_modal_open());
        // SHL.RAL.110.003.DSK MenuHeader sits at the top of the Settings rail.
        one(&window, "SHL.RAL.110.003.DSK");
        one(&window, "SHL.RAL.120.204.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(
            !ui.get_settings_modal_open(),
            "MenuHeader Back closes settings"
        );
        open_settings(&window).await;
        // Opens on General, the first page in Figma.
        let identity = one(&window, "SHL.SET.080.006.DSK");
        assert_eq!(identity.accessible_value().as_deref(), Some("General"));

        // The page list sits left of the page and lists all sixteen pages in order.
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
        one(&window, "SHL.SET.070.010.DSK-nav")
            .single_click(PointerEventButton::Left)
            .await;
        settings.set_app_version("26.12.3".into());
        assert_eq!(
            one(&window, "SHL.SET.270.201.DSK")
                .accessible_value()
                .as_deref(),
            Some("26.12.3|")
        );

        // Esc closes; moving to another view closes.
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
        ui.set_active_view_mode("object_editor".into());
        wait(50).await;
        assert!(
            !ui.get_settings_modal_open(),
            "moving elsewhere leaves settings"
        );

        // Locking with a dropdown open closes it, so it can't stay over the lock screen.
        open_settings(&window).await;
        one(&window, "SHL.SET.070.001.DSK-nav")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "SHL.SET.250.304.DSK-set")
            .single_click(PointerEventButton::Left)
            .await;
        let option = "SHL.SET.250.304.DSK-set-option";
        assert!(!found(&window, option).is_empty(), "Auto-lock menu is open");
        settings.set_pin_locked(true);
        slint::platform::update_timers_and_animations();
        settings.set_pin_locked(false);
        slint::platform::update_timers_and_animations();
        assert!(found(&window, option).is_empty(), "locking closed the menu");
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
        assert!(!settings.get_pin_set());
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
        assert!(settings.get_pin_set());
        assert!(
            found(&window, "SHL.SET.250.202.DSK").is_empty(),
            "Add gives way to Change"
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

        // Remove clears the PIN.
        one(&window, "SHL.SET.250.202.DSK-remove")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(*cleared.borrow(), 1);
        assert!(!settings.get_pin_set());
        one(&window, "SHL.SET.250.202.DSK");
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
        assert_eq!(settings.get_lock_kind(), "password");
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
        one(&window, "SHL.SET.250.305.DSK-change")
            .single_click(PointerEventButton::Left)
            .await;
        choice(&window, "SHL.SET.250.202.DSK-kind", "PIN")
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

/// Sign out dialog (`SHL.SET.410.003.DSK`, Figma 783:70844 and 792:18392): opens from the
/// Sign out row on Security, Cancel and Esc close it, the box is off by default and the
/// choice reaches `sign-out`. Set `SIGNOUT_SHOT_DIR` to also write screenshots.
pub fn shl_set_410_003_sign_out_dialog() {
    // Screenshots need the software renderer.
    run_software(|window| async move {
        window
            .window()
            .set_size(slint::LogicalSize::new(2560.0, 1440.0));
        let settings = window.global::<SettingsUiBridge>();
        let signed_out = Rc::new(RefCell::new(Vec::<bool>::new()));
        {
            let signed_out = signed_out.clone();
            settings.on_sign_out(move |forget| signed_out.borrow_mut().push(forget));
        }
        let shot = |name: &'static str| {
            if let Ok(dir) = std::env::var("SIGNOUT_SHOT_DIR") {
                slint::platform::update_timers_and_animations();
                let pixels = window.window().take_snapshot().expect("snapshot");
                image::save_buffer(
                    std::path::Path::new(&dir).join(name),
                    pixels.as_bytes(),
                    pixels.width(),
                    pixels.height(),
                    image::ColorType::Rgba8,
                )
                .expect("write screenshot");
            }
        };

        open_settings(&window).await;
        one(&window, "SHL.SET.070.001.DSK-nav")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(found(&window, "SHL.SET.410.003.DSK").is_empty());
        shot("slint-security-page.png");

        // Figma rows: PIN or password · Add, Auto-lock, Lock Central now, Vault key (Sign out is in the account menu).
        one(&window, "SHL.SET.250.202.DSK");
        one(&window, "SHL.SET.250.304.DSK-set");
        one(&window, "SHL.SET.250.301.DSK");
        let locked_now = Rc::new(RefCell::new(0));
        {
            let locked_now = locked_now.clone();
            settings.on_lock_now(move || *locked_now.borrow_mut() += 1);
        }
        one(&window, "SHL.SET.250.202.DSK-lock-now")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(*locked_now.borrow(), 1, "Lock now locks Central");

        // Mouse: the row opens the dialog, box off.
        open_sign_out(&window).await;
        let dialog = one(&window, "SHL.SET.410.003.DSK");
        assert_eq!(dialog.accessible_value().as_deref(), Some("forget-key:0"));
        assert_eq!(dialog.size().width, 360.0, "Figma: 360px wide");
        shot("slint-signout-unticked.png");

        // Mouse: the box is one click target and shows its warning when ticked.
        let boxes = found(&window, "SHL.ENT.011.141.DSK");
        assert_eq!(boxes.len(), 1);
        boxes[0].single_click(PointerEventButton::Left).await;
        assert!(settings.get_sign_out_forget_key());
        assert_eq!(
            one(&window, "SHL.SET.410.003.DSK")
                .accessible_value()
                .as_deref(),
            Some("forget-key:1")
        );
        shot("slint-signout-ticked.png");

        // Mouse: Cancel closes and resets the box.
        let mut buttons = found(&window, "SHL.ENT.011.005.DSK");
        buttons.sort_by(|a, b| a.absolute_position().x.total_cmp(&b.absolute_position().x));
        let dialog_pos = dialog.absolute_position();
        let in_dialog: Vec<_> = buttons
            .into_iter()
            .filter(|b| {
                let p = b.absolute_position();
                p.x >= dialog_pos.x && p.y >= dialog_pos.y
            })
            .collect();
        assert_eq!(in_dialog.len(), 2, "Cancel and Sign out");
        in_dialog[0].single_click(PointerEventButton::Left).await;
        assert!(found(&window, "SHL.SET.410.003.DSK").is_empty());
        assert!(!settings.get_sign_out_forget_key());
        assert!(signed_out.borrow().is_empty());

        // Keyboard: Esc closes it too.
        open_sign_out(&window).await;
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                text: Key::Escape.into(),
            });
        assert!(found(&window, "SHL.SET.410.003.DSK").is_empty());

        // Keyboard: Tab to the box, Space ticks it, Tab to Cancel and Sign out, Enter signs out.
        open_sign_out(&window).await;
        let press = |key: Key| {
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: key.into() });
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: key.into() });
        };
        press(Key::Tab);
        press(Key::Space);
        assert!(settings.get_sign_out_forget_key(), "Space ticks the box");
        press(Key::Tab);
        press(Key::Tab);
        press(Key::Return);
        assert_eq!(*signed_out.borrow(), vec![true]);
        let _ = Key::Escape;
    });
}
