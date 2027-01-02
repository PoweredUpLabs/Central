//! Dewey: `SHL.NTF.010.001.DSK`, `SHL.NTF.310.001.DSK`, `SHL.TOP.140.104.DSK` —
//! Notification Inbox (Figma `1322:7411` in-rail & `1362:5016` collapsed-rail floating).

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, LogicalSize, Model, ModelRc, VecModel};

use central_shell::{CentralShell, CentralUiBridge, UiNotification};

fn one_by_role_label(window: &CentralShell, role: AccessibleRole, label: &str) -> ElementHandle {
    let matches: Vec<_> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|e| e.accessible_role() == Some(role))
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected 1 {role:?} {label}, found {}",
        matches.len()
    );
    matches.into_iter().next().unwrap()
}

fn find_rows(window: &CentralShell) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, "SHL.NTF.310.001.DSK")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect()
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
        window.window().set_size(LogicalSize::new(2560.0, 1440.0));
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<CentralUiBridge>();
        bridge.set_ui_font_family(catalog.ui_family.into());
        bridge.set_icon_font_family(catalog.icon_set.into());
        bridge.set_icon_count(catalog.icon_count as i32);
        bridge.set_fonts_loaded(true);
        bridge.set_breadcrumb_current("Central roadmap".into());
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// Dewey: `SHL.NTF.010.001.DSK`
pub fn shl_ntf_010_001_notification_inbox_clickthrough() {
    run_software(|window| async move {
        let bridge = window.global::<CentralUiBridge>();
        // Seed test-only notifications matching Figma 1322:7411 for 1:1 visual comparison.
        let seeded = vec![
            UiNotification {
                id: "n-1".into(),
                title: "Plan December streams is due today".into(),
                time_label: "2 min ago".into(),
                icon: "task".into(),
                group_label: "Today".into(),
                unread: true,
                object_id: "".into(),
            },
            UiNotification {
                id: "n-2".into(),
                title: "Central roadmap has two Due dates".into(),
                time_label: "1 hr ago".into(),
                icon: "change".into(),
                group_label: "Today".into(),
                unread: true,
                object_id: "".into(),
            },
            UiNotification {
                id: "n-3".into(),
                title: "Sync restored on Deandra".into(),
                time_label: "3 hr ago".into(),
                icon: "sync".into(),
                group_label: "Today".into(),
                unread: true,
                object_id: "".into(),
            },
        ];
        bridge.set_notifications(ModelRc::new(VecModel::from(seeded)));
        bridge.set_unread_notification_count(3);

        let opened_ids: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        {
            let opened_ids = opened_ids.clone();
            let weak = window.as_weak();
            bridge.on_open_notification(move |id| {
                opened_ids.borrow_mut().push(id.to_string());
                if let Some(win) = weak.upgrade() {
                    let b = win.global::<CentralUiBridge>();
                    let mut unread = 0i32;
                    let updated: Vec<UiNotification> = b
                        .get_notifications()
                        .iter()
                        .map(|mut row| {
                            if row.id == id {
                                row.unread = false;
                            }
                            if row.unread {
                                unread += 1;
                            }
                            row
                        })
                        .collect();
                    b.set_notifications(ModelRc::new(VecModel::from(updated)));
                    b.set_unread_notification_count(unread);
                }
            });
        }
        {
            let weak = window.as_weak();
            bridge.on_mark_all_notifications_read(move || {
                if let Some(win) = weak.upgrade() {
                    let b = win.global::<CentralUiBridge>();
                    let updated: Vec<UiNotification> = b
                        .get_notifications()
                        .iter()
                        .map(|mut row| {
                            row.unread = false;
                            row
                        })
                        .collect();
                    b.set_notifications(ModelRc::new(VecModel::from(updated)));
                    b.set_unread_notification_count(0);
                }
            });
        }

        // 1. Click enabled top-bar bell -> opens in-rail Notification Inbox.
        let bell = one_by_role_label(&window, AccessibleRole::Button, "SHL.TOP.140.104.DSK");
        assert_eq!(bell.accessible_enabled(), Some(true));
        assert_eq!(bell.accessible_value().as_deref(), Some("closed|3"));
        bell.single_click(PointerEventButton::Left).await;
        slint::platform::update_timers_and_animations();
        assert!(bridge.get_notification_inbox_open());

        let inbox = one_by_role_label(&window, AccessibleRole::Groupbox, "SHL.NTF.010.001.DSK");
        assert_eq!(inbox.accessible_value().as_deref(), Some("3 new"));
        assert!((inbox.size().width - 256.0).abs() < 1.0);
        assert_eq!(find_rows(&window).len(), 3);

        // Optional side-by-side screenshot capture.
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
            full.save(dir_path.join("app_943_notification_inbox_full.png"))
                .expect("write full png");

            let crop_w = 420u32.min(pixels.width());
            let crop_h = 620u32.min(pixels.height());
            let crop = image::imageops::crop_imm(&full, 0, 0, crop_w, crop_h).to_image();
            crop.save(dir_path.join("app_943_notification_inbox_crop.png"))
                .expect("write crop png");
        }

        // 2. Click first row -> fires open_notification and decrements unread count.
        find_rows(&window)[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(*opened_ids.borrow(), vec!["n-1".to_string()]);
        assert_eq!(bridge.get_unread_notification_count(), 2);

        // 3. Click "Mark all as read" -> unread drops to 0 and button disables.
        let mark_all = ElementHandle::find_by_accessible_label(&window, "SHL.NTF.010.001.DSK")
            .find(|e| {
                e.accessible_role() == Some(AccessibleRole::Button)
                    && e.accessible_value().as_deref() == Some("mark-all-read")
            })
            .expect("Mark all as read button");
        mark_all.single_click(PointerEventButton::Left).await;
        slint::platform::update_timers_and_animations();
        assert_eq!(bridge.get_unread_notification_count(), 0);
        let mark_all_after =
            ElementHandle::find_by_accessible_label(&window, "SHL.NTF.010.001.DSK")
                .find(|e| {
                    e.accessible_role() == Some(AccessibleRole::Button)
                        && e.accessible_value().as_deref() == Some("mark-all-read")
                })
                .expect("Mark all as read button after click");
        assert_eq!(mark_all_after.accessible_enabled(), Some(false));

        // 4. Collapsed-rail floating mode (Figma 1362:5016) shows 320px popover.
        bridge.set_space_sidebar_collapsed(true);
        slint::platform::update_timers_and_animations();
        let floating = one_by_role_label(&window, AccessibleRole::Groupbox, "SHL.NTF.010.001.DSK");
        assert!(
            (floating.size().width - 320.0).abs() < 1.0,
            "floating width={}",
            floating.size().width
        );
        if let Ok(dir) = std::env::var("CENTRAL_SHOT_DIR") {
            let dir_path = std::path::Path::new(&dir);
            let pixels = window.window().take_snapshot().expect("floating snapshot");
            let full = image::RgbaImage::from_raw(
                pixels.width(),
                pixels.height(),
                pixels.as_bytes().to_vec(),
            )
            .expect("rgba image");
            let crop_w = 560u32.min(pixels.width());
            let crop_h = 520u32.min(pixels.height());
            let crop = image::imageops::crop_imm(&full, 0, 0, crop_w, crop_h).to_image();
            crop.save(dir_path.join("app_943_notification_inbox_floating_crop.png"))
                .expect("write floating crop png");
        }

        // 5. Clicking the bell again closes the inbox.
        one_by_role_label(&window, AccessibleRole::Button, "SHL.TOP.140.104.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        slint::platform::update_timers_and_animations();
        assert!(!bridge.get_notification_inbox_open());
        assert!(
            ElementHandle::find_by_accessible_label(&window, "SHL.NTF.010.001.DSK")
                .next()
                .is_none()
        );
    });
}
