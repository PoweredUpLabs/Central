//! Dewey: `SHL.RAL.240.001.DSK`, `SHL.RAL.240.202.DSK`, `SHL.RAL.240.203.DSK` — the Bin
//! is a page on the canvas (Screens & Workflows, node 1234:8229). A "Bin" row in the
//! sidebar opens it; it shows the title, a toolbar and a grid of deleted objects with
//! Restore and Delete on each row. Ticked rows restore or delete together. Deleting
//! several asks first. Going anywhere else, or opening a dashboard, closes it.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn one(window: &central_shell::CentralShell, key: &str) -> ElementHandle {
    let found = dewey_select(window, key);
    assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
    found.into_iter().next().expect(key)
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1.5
}

fn texts(window: &central_shell::CentralShell, text: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, text).collect()
}

fn row(id: &str, title: &str, kind: &str, when: &str) -> central_shell::UiSidebarLinkRow {
    central_shell::UiSidebarLinkRow {
        id: id.into(),
        title: title.into(),
        detail: kind.into(),
        when: when.into(),
        selected: false,
    }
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

fn press(window: &central_shell::CentralShell, key: slint::platform::Key) {
    let text: slint::SharedString = key.into();
    let w = window.window();
    w.dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
    w.dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
}

pub fn shl_ral_240_001_bin_page() {
    // Deleted objects reach the bin on the bridge first.
    crate::shl_ral_240_001::bin_lists_soft_deleted_objects();
    if std::env::var_os("CENTRAL_SHOT_DIR").is_some() {
        slint::platform::set_platform(Box::new(::i_slint_backend_testing::TestingBackend::new(
            ::i_slint_backend_testing::TestingBackendOptions {
                mock_time: false,
                threading: true,
                renderer_name: Some("software".into()),
            },
        )))
        .expect("testing backend already initialized");
    } else {
        crate::i_slint_backend_testing::init_integration_test_with_system_time();
    }
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        if std::env::var_os("CENTRAL_SHOT_DIR").is_some() {
            let catalog = central_shell::load_shell_font_catalog();
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_ui_font_family(catalog.ui_family.into());
            bridge.set_icon_font_family(catalog.icon_set.into());
            bridge.set_icon_count(catalog.icon_count as i32);
            bridge.set_fonts_loaded(true);
        }
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        let dash = window.global::<central_shell::ShlBnt>();
        // An unbound window has no rail sections until a vault session fills them.
        sidebar.set_section_slots(ModelRc::from(Rc::new(VecModel::from(vec![
            central_shell::UiSidebarSectionSlot {
                id: "types".into(),
                title: "Types".into(),
                visible: true,
            },
        ]))));
        sidebar.set_bin_rows(ModelRc::from(Rc::new(VecModel::from(vec![
            row("a", "Old rate card", "Page", "Dec 1"),
            row("b", "Test invoice", "Invoice", "Nov 28"),
            row("c", "Draft tweet", "Page", "Nov 20"),
        ]))));
        sidebar.set_bin_tab_count(3);
        let log: Rc<RefCell<Vec<String>>> = Rc::default();
        let opens = Rc::new(Cell::new(0));
        let closes = Rc::new(Cell::new(0));
        {
            let opens = Rc::clone(&opens);
            sidebar.on_open_bin(move || opens.set(opens.get() + 1));
            let closes = Rc::clone(&closes);
            sidebar.on_close_bin(move || closes.set(closes.get() + 1));
            let l = Rc::clone(&log);
            sidebar.on_restore_bin_one(move |id| l.borrow_mut().push(format!("restore:{id}")));
            let l = Rc::clone(&log);
            sidebar.on_purge_bin_one(move |id| l.borrow_mut().push(format!("purge:{id}")));
            let l = Rc::clone(&log);
            sidebar.on_purge_bin_all(move || l.borrow_mut().push("purge:all".into()));
        }

        // Closed: no page, and the old folded list ("Select all") is gone.
        assert!(dewey_select(&window, "SHL.RAL.240.001.DSK#groupbox").is_empty());
        assert!(dewey_select(&window, "SHL.RAL.240.204.DSK").is_empty());
        assert!(texts(&window, "Select all").is_empty());

        // The Bin row sits in the sidebar, below everything else in it.
        let bin_row = one(&window, "SHL.RAL.210.007.DSK@open");
        assert!(
            bin_row.absolute_position().x < 400.0,
            "Bin row is in the sidebar"
        );
        let types = one(&window, "SHL.RAL.210.002.DSK@!toggle");
        assert!(bin_row.absolute_position().y > types.absolute_position().y);
        bin_row.single_click(PointerEventButton::Left).await;
        settle().await;
        assert!(sidebar.get_bin_open());
        assert_eq!(opens.get(), 1);

        // The page fills the canvas: title, the toolbar with Empty bin on the right, the grid.
        let page = one(&window, "SHL.RAL.240.001.DSK#groupbox");
        assert!(
            page.absolute_position().x >= 256.0,
            "page is on the canvas, right of the 256 px rail"
        );
        assert!(page.size().width > 900.0);
        assert_eq!(
            texts(&window, "Bin").len(),
            4,
            "rail row, title, the Bin tab and toolbar"
        );
        let empty = one(&window, "SHL.RAL.240.203.DSK@all");
        assert!(
            empty.absolute_position().x > page.absolute_position().x + page.size().width - 200.0,
            "Empty bin sits at the right"
        );
        for head in ["Name", "Type", "Deleted by", "Deleted", "Actions"] {
            assert_eq!(texts(&window, head).len(), 1, "{head} column");
        }
        assert!(
            dewey_select(&window, "SHL.ENT.011.001.DSK").len() >= 3,
            "Deleted by avatar rendered for each row"
        );

        // Optional 1:1 visual screenshot capture (full 1440x900 + Bin page crop).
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
            full.save(dir_path.join("app_884_bin_full.png"))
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
            crop.save(dir_path.join("app_884_bin_crop.png"))
                .expect("write crop png");
        }

        // Keyboard/a11y: BarIconButton opens filter and sort menus, Escape dismisses them.
        for (btn, heading) in [
            (
                "SHL.RAL.240.002.DSK@menu:filter",
                "SHL.RAL.240.002.DSK@heading:filter",
            ),
            (
                "SHL.RAL.240.002.DSK@menu:sort",
                "SHL.RAL.240.002.DSK@heading:sort",
            ),
        ] {
            one(&window, btn).invoke_accessible_default_action();
            settle().await;
            one(&window, heading);
            press(&window, slint::platform::Key::Escape);
            settle().await;
            assert!(
                dewey_select(&window, heading).is_empty(),
                "Escape should close {heading}"
            );
        }

        // One 40px row per deleted object, in order, with its type and date.
        let table = one(&window, "SHL.RAL.240.001.DSK#table");
        let rows = dewey_select(&window, "SHL.RAL.240.001.DSK@row:*");
        let ids: Vec<_> = rows
            .iter()
            .map(|r| r.accessible_value().unwrap_or_default().to_string())
            .collect();
        assert_eq!(ids, ["row:a", "row:b", "row:c"]);
        for r in &rows {
            assert!(near(r.size().height, 40.0));
        }
        assert!(rows[1].absolute_position().y > rows[0].absolute_position().y);
        for text in ["Old rate card", "Invoice", "Dec 1", "Nov 20"] {
            assert_eq!(texts(&window, text).len(), 1, "{text}");
        }

        // Restore, then Delete forever, at the right of each row.
        let restore = one(&window, "SHL.RAL.240.202.DSK@a");
        let purge = one(&window, "SHL.RAL.240.203.DSK@a");
        assert!(near(
            restore.absolute_position().x,
            table.absolute_position().x + table.size().width - 144.0
        ));
        assert!(purge.absolute_position().x > restore.absolute_position().x);
        assert!(near(restore.size().height, 24.0));
        restore.single_click(PointerEventButton::Left).await;
        one(&window, "SHL.RAL.240.203.DSK@b")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(log.borrow().as_slice(), ["restore:a", "purge:b"]);

        // Empty bin asks first; Cancel does nothing.
        empty.single_click(PointerEventButton::Left).await;
        let ask = one(&window, "SHL.RAL.240.203.DSK#groupbox");
        assert_eq!(ask.accessible_value().as_deref(), Some("confirm-empty"));
        assert_eq!(
            texts(
                &window,
                "3 objects will be deleted forever. This can't be undone."
            )
            .len(),
            1
        );
        one(&window, "SHL.RAL.240.203.DSK@cancel")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(dewey_select(&window, "SHL.RAL.240.203.DSK#groupbox").is_empty());
        assert_eq!(log.borrow().len(), 2);

        // By keyboard: the box opens on Cancel, Return presses it and Escape closes the box.
        for key in [slint::platform::Key::Return, slint::platform::Key::Escape] {
            one(&window, "SHL.RAL.240.203.DSK@all")
                .single_click(PointerEventButton::Left)
                .await;
            settle().await;
            press(&window, key);
            settle().await;
            assert!(dewey_select(&window, "SHL.RAL.240.203.DSK#groupbox").is_empty());
            assert_eq!(log.borrow().len(), 2);
        }
        one(&window, "SHL.RAL.240.203.DSK@all")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "SHL.RAL.240.203.DSK@confirm-all")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(log.borrow().last().map(String::as_str), Some("purge:all"));
        assert!(sidebar.get_bin_open(), "the page stays open after emptying");

        // With rows ticked the toolbar restores or deletes them together, asking before delete.
        sidebar.set_bin_selected_count(2);
        {
            let l = Rc::clone(&log);
            sidebar.on_restore_selected_bin(move || l.borrow_mut().push("restore:selected".into()));
            let l = Rc::clone(&log);
            sidebar.on_purge_selected_bin(move || l.borrow_mut().push("purge:selected".into()));
        }
        assert_eq!(texts(&window, "2 selected").len(), 1);
        assert!(dewey_select(&window, "SHL.RAL.240.203.DSK@all").is_empty());
        one(&window, "SHL.RAL.240.204.DSK@restore")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            log.borrow().last().map(String::as_str),
            Some("restore:selected")
        );
        one(&window, "SHL.RAL.240.204.DSK@delete")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            texts(
                &window,
                "2 objects will be deleted forever. This can't be undone."
            )
            .len(),
            1
        );
        one(&window, "SHL.RAL.240.203.DSK@confirm-selected")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            log.borrow().last().map(String::as_str),
            Some("purge:selected")
        );
        sidebar.set_bin_selected_count(0);

        // An empty bin says so and offers no Empty bin.
        sidebar.set_bin_rows(ModelRc::from(Rc::new(VecModel::from(Vec::<
            central_shell::UiSidebarLinkRow,
        >::new()))));
        assert_eq!(texts(&window, "Bin is empty").len(), 1);
        assert!(dewey_select(&window, "SHL.RAL.240.203.DSK@all").is_empty());

        // Going to a type's objects closes it.
        bridge.set_selected_type_key("note".into());
        bridge.set_active_view_mode("query_view".into());
        settle().await;
        assert!(!sidebar.get_bin_open());
        assert_eq!(closes.get(), 1);
        assert!(dewey_select(&window, "SHL.RAL.240.001.DSK#groupbox").is_empty());

        // Opening a dashboard closes it too.
        one(&window, "SHL.RAL.210.007.DSK@open")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        assert!(sidebar.get_bin_open());
        one(&window, "SHL.DOK.110.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        settle().await;
        assert!(dash.get_open());
        assert!(!sidebar.get_bin_open());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");

/// `SHL.RAL.240.001.DSK` — the Bin's view bar: tabs, search, a type filter and a sort over the
/// vault's rows, and the History tab (removals, newest first).
pub fn shl_ral_240_001_bin_view_bar() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().unwrap();
    let vault = db_core::VaultManager::init_or_load(dir.path()).unwrap();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        let mut snap = ui_bridge::UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        let nav = |id: &str, title: &str, kind: &str| ui_bridge::UiNavLink {
            id: id.into(),
            title: title.into(),
            detail: kind.into(),
            done: false,
        };
        snap.ui_space_bin = vec![
            nav("a", "Old sprint notes", "Note"),
            nav("b", "Test task", "Task"),
            nav("c", "Draft logo ideas", "Note"),
        ];
        snap.ui_space_bin_deleted = vec!["Dec 18".into(), "Dec 20".into(), "Dec 22".into()];
        snap.ui_space_bin_deleted_at = vec![18, 20, 22];
        snap.ui_space_removals = vec![ui_bridge::UiRemovalRow {
            id: "r1".into(),
            title: "Gone for good".into(),
            kind: "Task".into(),
            removed_label: "Dec 12".into(),
            removed_at: 12,
            removed_by: "local-user".into(),
            permanent: true,
        }];
        central_shell::publish_sidebar_session(&window, &snap);
        let (tx, _rx) = tokio::sync::mpsc::channel(8);
        central_shell::wire_sidebar_ui(&window, tx);
        let bridge = window.global::<central_shell::SidebarUiBridge>();
        let ids = || -> Vec<String> {
            use slint::Model;
            bridge
                .get_bin_rows()
                .iter()
                .map(|r| r.id.to_string())
                .collect()
        };

        // Newest first to start with.
        assert_eq!(ids(), ["c", "b", "a"]);
        assert_eq!(bridge.get_bin_tab_count(), 3);

        bridge.set_bin_sort("name_asc".into());
        bridge.invoke_bin_view_changed();
        assert_eq!(ids(), ["c", "a", "b"]);

        bridge.set_bin_query("NOTES".into());
        bridge.invoke_bin_view_changed();
        assert_eq!(ids(), ["a"], "search matches any case");
        bridge.set_bin_query("".into());

        bridge.set_bin_type_filter("Note".into());
        bridge.invoke_bin_view_changed();
        assert_eq!(ids(), ["c", "a"], "the type filter keeps one kind");

        // History has its own rows, and the filter does not carry over to its kinds.
        bridge.set_bin_tab("history".into());
        bridge.set_bin_type_filter("".into());
        bridge.invoke_bin_view_changed();
        {
            use slint::Model;
            let history: Vec<_> = bridge.get_bin_history().iter().collect();
            assert_eq!(history.len(), 1);
            assert!(history[0].permanent);
        }
        assert_eq!(bridge.get_bin_tab_count(), 1);
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
