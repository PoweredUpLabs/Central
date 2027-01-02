//! Dewey: `CVS.QRY.210.101.DSK` — All Objects page (`#716`), rebuilt 1:1 from Figma
//! `993:20861` (Team Library) & `1234:8733` (Screens & Workflows).

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, LogicalSize, ModelRc, VecModel};

use central_shell::{CentralShell, CentralUiBridge, SidebarUiBridge, UiAllObjectRow};

fn one_by_role_label_val(
    window: &CentralShell,
    role: AccessibleRole,
    label: &str,
    value: Option<&str>,
) -> ElementHandle {
    let matches: Vec<_> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|e| {
            e.accessible_role() == Some(role)
                && match value {
                    Some(v) => e.accessible_value().as_deref() == Some(v),
                    None => true,
                }
        })
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected 1 {role:?} {label} val={value:?}, found {}",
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
        window.window().set_size(LogicalSize::new(1600.0, 900.0));
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<CentralUiBridge>();
        bridge.set_ui_font_family(catalog.ui_family.into());
        bridge.set_icon_font_family(catalog.icon_set.into());
        bridge.set_icon_count(catalog.icon_count as i32);
        bridge.set_fonts_loaded(true);
        bridge.set_active_space_name("Personal Space".into());
        bridge.set_breadcrumb_current("Object title".into());
        central_shell::install_topbar(&window, None);
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// Dewey: `CVS.QRY.210.101.DSK`
pub fn cvs_qry_210_101_all_objects_page_clickthrough() {
    run_software(|window| async move {
        let bridge = window.global::<CentralUiBridge>();
        let sidebar = window.global::<SidebarUiBridge>();

        let opened_objects: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let created_count: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
        {
            let opened_objects = opened_objects.clone();
            bridge.on_open_object(move |id| {
                opened_objects.borrow_mut().push(id.to_string());
            });
        }
        {
            let created_count = created_count.clone();
            sidebar.on_create_object(move |_type_key, _template| {
                *created_count.borrow_mut() += 1;
            });
        }

        // 1. Click sidebar "All objects" row -> opens AllObjectsPage.
        let nav = one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("open"),
        );
        nav.single_click(PointerEventButton::Left).await;
        slint::platform::update_timers_and_animations();
        assert!(bridge.get_all_objects_open());

        // Inject the 5 Figma rows (test-only) matching Figma 993:20861 / 1234:8733.
        let seeded = vec![
            UiAllObjectRow {
                id: "obj-1".into(),
                title: "Draft the Q1 plan".into(),
                type_name: "Task".into(),
                status: "In progress".into(),
                owner_initials: "PL".into(),
                updated_label: "Dec 26".into(),
                selected: false,
            },
            UiAllObjectRow {
                id: "obj-2".into(),
                title: "Central roadmap".into(),
                type_name: "Note".into(),
                status: "Published".into(),
                owner_initials: "PL".into(),
                updated_label: "Dec 25".into(),
                selected: true,
            },
            UiAllObjectRow {
                id: "obj-3".into(),
                title: "Spec: AV invoices".into(),
                type_name: "Note".into(),
                status: "Review".into(),
                owner_initials: "PL".into(),
                updated_label: "Dec 24".into(),
                selected: false,
            },
            UiAllObjectRow {
                id: "obj-4".into(),
                title: "Stream overlay ideas".into(),
                type_name: "Note".into(),
                status: "Active".into(),
                owner_initials: "PL".into(),
                updated_label: "Dec 23".into(),
                selected: false,
            },
            UiAllObjectRow {
                id: "obj-5".into(),
                title: "Gear inventory".into(),
                type_name: "Query".into(),
                status: "Ready".into(),
                owner_initials: "PL".into(),
                updated_label: "Dec 21".into(),
                selected: false,
            },
        ];
        bridge.set_all_objects(ModelRc::new(VecModel::from(seeded)));
        slint::platform::update_timers_and_animations();

        let page = one_by_role_label_val(
            &window,
            AccessibleRole::Groupbox,
            "CVS.QRY.210.101.DSK",
            None,
        );
        assert_eq!(page.accessible_value().as_deref(), Some("5"));

        // Optional 1:1 visual screenshot capture (full 1600x900 + component crop).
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
            full.save(dir_path.join("app_716_all_objects_full.png"))
                .expect("write full png");

            let pos = page.absolute_position();
            let size = page.size();
            let crop_x = (pos.x.max(0.0) as u32).min(pixels.width().saturating_sub(1));
            let crop_y = (pos.y.max(0.0) as u32).min(pixels.height().saturating_sub(1));
            let crop_w = (size.width.max(1.0) as u32).min(pixels.width() - crop_x);
            let crop_h = 468u32
                .min(size.height.max(1.0) as u32)
                .min(pixels.height() - crop_y);
            let crop = image::imageops::crop_imm(&full, crop_x, crop_y, crop_w, crop_h).to_image();
            crop.save(dir_path.join("app_716_all_objects_crop.png"))
                .expect("write crop png");
        }

        // 2. Click sort pill -> flips sort_asc to false.
        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("sort-chip"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        slint::platform::update_timers_and_animations();
        assert!(!bridge.get_all_objects_sort_asc());

        // 3. Click + Filter -> cycles type filter; click Clear -> resets filters & sort.
        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("add-filter"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        slint::platform::update_timers_and_animations();
        assert_eq!(bridge.get_all_objects_type_filter().as_str(), "Task");

        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("clear-filters"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        slint::platform::update_timers_and_animations();
        assert_eq!(bridge.get_all_objects_type_filter().as_str(), "Any");
        assert!(bridge.get_all_objects_sort_asc());

        // 4. Click toolbar Filter toggle -> hides and re-shows filter bar.
        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("toolbar-filter"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        slint::platform::update_timers_and_animations();
        assert!(
            ElementHandle::find_by_accessible_label(&window, "CVS.QRY.210.101.DSK")
                .find(|e| e.accessible_value().as_deref() == Some("clear-filters"))
                .is_none()
        );
        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("toolbar-filter"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        slint::platform::update_timers_and_animations();

        // 5. Click + New -> fires SidebarUiBridge.create_object.
        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("new-object"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        assert_eq!(*created_count.borrow(), 1);

        // 6. Click row "Central roadmap" -> closes AllObjectsPage and opens obj-2.
        one_by_role_label_val(
            &window,
            AccessibleRole::Button,
            "CVS.QRY.210.101.DSK",
            Some("row:obj-2"),
        )
        .single_click(PointerEventButton::Left)
        .await;
        slint::platform::update_timers_and_animations();
        assert!(!bridge.get_all_objects_open());
        assert_eq!(*opened_objects.borrow(), vec!["obj-2".to_string()]);
    });
}
