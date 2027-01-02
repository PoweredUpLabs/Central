//! Dewey: `SHL.TTL.410.101.DSK` — Central menu 1:1 Figma layout (`313:401`) and click-through.

use std::cell::Cell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

use central_shell::{CentralShell, CentralUiBridge, SettingsUiBridge, TitleMenuBridge};

fn found_val(window: &CentralShell, role: AccessibleRole, value: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, "SHL.TTL.410.101.DSK")
        .filter(|e| {
            e.accessible_role() == Some(role) && e.accessible_value().as_deref() == Some(value)
        })
        .collect()
}

fn one_val(window: &CentralShell, value: &str) -> ElementHandle {
    let matches = found_val(window, AccessibleRole::Button, value);
    assert_eq!(
        matches.len(),
        1,
        "expected 1 button SHL.TTL.410.101.DSK@{value}, found {}",
        matches.len()
    );
    matches.into_iter().next().unwrap()
}

fn one_menu(window: &CentralShell, value: &str) -> ElementHandle {
    let matches = found_val(window, AccessibleRole::List, value);
    assert_eq!(
        matches.len(),
        1,
        "expected 1 list SHL.TTL.410.101.DSK@{value}, found {}",
        matches.len()
    );
    matches.into_iter().next().unwrap()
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
        window.window().set_size(LogicalSize::new(1440.0, 900.0));
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<CentralUiBridge>();
        bridge.set_ui_font_family(catalog.ui_family.into());
        bridge.set_icon_font_family(catalog.icon_set.into());
        bridge.set_icon_count(catalog.icon_count as i32);
        bridge.set_fonts_loaded(true);
        bridge.set_breadcrumb_current("home".into());
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

async fn open_central_menu(window: &CentralShell) {
    one_val(window, "closed")
        .single_click(PointerEventButton::Left)
        .await;
    slint::platform::update_timers_and_animations();
}

/// Dewey: `SHL.TTL.410.101.DSK`
pub fn shl_ttl_410_101_central_menu_clickthrough() {
    run_software(|window| async move {
        let closed = Rc::new(Cell::new(false));
        {
            let closed = closed.clone();
            window.on_close_window(move || closed.set(true));
        }

        // Open Central menu from the title-bar brand lockup pill.
        open_central_menu(&window).await;
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "central");

        let menu = one_menu(&window, "open");
        let sz = menu.size();
        let pos = menu.absolute_position();
        assert!((sz.width - 280.0).abs() < 1.0, "width={}", sz.width);
        assert!(
            (405.0..=420.0).contains(&sz.height),
            "height={} (Figma 313:401 is 411px)",
            sz.height
        );

        // Verify all 9 Figma rows exist.
        for row in [
            "file",
            "edit",
            "window",
            "settings",
            "check-updates",
            "help",
            "about",
            "lock-vault",
            "quit",
        ] {
            one_val(&window, row);
        }

        // Optional side-by-side screenshot dump for visual review.
        if let Ok(dir) = std::env::var("CENTRAL_SHOT_DIR") {
            let dir_path = std::path::Path::new(&dir);
            slint::platform::update_timers_and_animations();
            let pixels = window.window().take_snapshot().expect("snapshot");
            let full = image::RgbaImage::from_raw(
                pixels.width(),
                pixels.height(),
                pixels.as_bytes().to_vec(),
            )
            .expect("rgba image");
            full.save(dir_path.join("app_694_central_menu_full.png"))
                .expect("write full png");

            let pad = 8i32;
            let x0 = (pos.x.floor() as i32 - pad).max(0) as u32;
            let y0 = (pos.y.floor() as i32 - pad).max(0) as u32;
            let x1 = ((pos.x + sz.width).ceil() as i32 + pad)
                .min(pixels.width() as i32)
                .max(x0 as i32 + 1) as u32;
            let y1 = ((pos.y + sz.height).ceil() as i32 + pad)
                .min(pixels.height() as i32)
                .max(y0 as i32 + 1) as u32;
            let crop = image::imageops::crop_imm(&full, x0, y0, x1 - x0, y1 - y0).to_image();
            crop.save(dir_path.join("app_694_central_menu_crop.png"))
                .expect("write crop png");
        }

        // 1. Settings row -> opens Settings window on general tab.
        one_val(&window, "settings")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(window.global::<CentralUiBridge>().get_settings_modal_open());
        assert_eq!(
            window.global::<SettingsUiBridge>().get_settings_tab(),
            "general"
        );
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "");
        window
            .global::<CentralUiBridge>()
            .set_settings_modal_open(false);

        // 2. Check for updates -> opens Settings on updates tab.
        open_central_menu(&window).await;
        one_val(&window, "check-updates")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(window.global::<CentralUiBridge>().get_settings_modal_open());
        assert_eq!(
            window.global::<SettingsUiBridge>().get_settings_tab(),
            "updates"
        );
        window
            .global::<CentralUiBridge>()
            .set_settings_modal_open(false);

        // 3. Help -> opens Settings on shortcuts tab.
        open_central_menu(&window).await;
        one_val(&window, "help")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(window.global::<CentralUiBridge>().get_settings_modal_open());
        assert_eq!(
            window.global::<SettingsUiBridge>().get_settings_tab(),
            "shortcuts"
        );
        window
            .global::<CentralUiBridge>()
            .set_settings_modal_open(false);

        // 4. Window -> opens WindowMenu.
        open_central_menu(&window).await;
        one_val(&window, "window")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "window");
        let win_rows: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TTL.410.102.DSK")
                .filter(|e| e.accessible_value().as_deref() == Some("show-tab-bar"))
                .collect();
        assert_eq!(win_rows.len(), 1, "Window menu should be open");
        window.global::<TitleMenuBridge>().set_open("".into());

        // 5. Lock Central (with pin_set = true) -> locks app.
        window.global::<SettingsUiBridge>().set_pin_set(true);
        open_central_menu(&window).await;
        one_val(&window, "lock-vault")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(window.global::<SettingsUiBridge>().get_pin_locked());
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "");
        window.global::<SettingsUiBridge>().set_pin_locked(false);

        // 6. Quit Central -> invokes close-window callback.
        open_central_menu(&window).await;
        one_val(&window, "quit")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(closed.get(), "Quit Central must invoke close-window");
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "");

        // 7. Escape closes the open Central menu.
        open_central_menu(&window).await;
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "central");
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Escape.into(),
        });
        window.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Escape.into(),
        });
        slint::platform::update_timers_and_animations();
        assert_eq!(window.global::<TitleMenuBridge>().get_open(), "");
    });
}
