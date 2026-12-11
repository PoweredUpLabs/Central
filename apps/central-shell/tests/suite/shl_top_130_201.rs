//! Dewey: `SHL.TOP.130.201.DSK` — the top bar's New button opens Anytype's New object
//! dialog (`CVS.BLK.400.201.DSK`); a click outside the dialog, here on New again,
//! closes it. Ctrl+N (and shortcut-mod) creates an object of the default type.

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};
use std::cell::RefCell;
use std::rc::Rc;

fn press(window: &central_shell::CentralShell, text: SharedString, release: bool) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    if release {
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text });
    }
}

pub fn shl_top_130_201_new_object_button() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        let created: Rc<RefCell<Vec<(String, String)>>> = Rc::default();
        let log = Rc::clone(&created);
        sidebar.on_create_object(move |type_key, template_id| {
            log.borrow_mut()
                .push((type_key.to_string(), template_id.to_string()));
        });

        let button: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.130.201.DSK").collect();
        assert_eq!(button.len(), 1);
        assert_eq!(button[0].accessible_value().as_deref(), Some("closed"));
        assert!(!bridge.get_quick_new_object_open());

        button[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_quick_new_object_open());
        assert_eq!(button[0].accessible_value().as_deref(), Some("open"));
        let dialog: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.BLK.400.201.DSK").collect();
        assert!(!dialog.is_empty(), "New opens the New object dialog");

        button[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_quick_new_object_open());
        assert_eq!(button[0].accessible_value().as_deref(), Some("closed"));
        let dialog: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.BLK.400.201.DSK").collect();
        assert!(dialog.is_empty(), "the dialog closed");

        // Ctrl+N must work with the caret in the editor (the top bar is a sibling).
        bridge.set_active_view_mode("object_editor".into());
        let mut note = bridge.get_active_object();
        note.type_key = "note".into();
        note.type_name = "Note".into();
        bridge.set_active_object(note);
        slint::platform::update_timers_and_animations();
        let title: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.BLK.110.201.DSK").collect();
        assert_eq!(title.len(), 1, "note title field");
        title[0].single_click(PointerEventButton::Left).await;

        let control: SharedString = Key::Control.into();
        press(&window, control.clone(), false);
        press(&window, SharedString::from("n"), true);
        press(&window, control, true);
        assert!(
            !bridge.get_quick_new_object_open(),
            "Ctrl+N creates immediately; it does not open the New dialog"
        );
        assert_eq!(
            created.borrow().as_slice(),
            &[("note".to_string(), "blank".to_string())]
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
