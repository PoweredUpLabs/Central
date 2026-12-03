//! Dewey: `SHL.TOP.120.301.DSK` / `SHL.TOP.120.401.DSK` — the Ctrl+K search window works
//! like Anytype's: recent objects when empty, full-text hits with their type while
//! typing, arrows and Enter to open, Esc to close, and a last row that creates a note.

use std::cell::RefCell;
use std::rc::Rc;

use central_shell::CentralShell;
use db_core::{ObjectType, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};

fn press(window: &CentralShell, text: SharedString) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

fn type_text(window: &CentralShell, text: &str) {
    for ch in text.chars() {
        press(window, SharedString::from(ch.to_string()));
    }
}

pub fn shl_top_120_401_anytype_style_search_window() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    vault
        .create_object(space, ObjectType::Note, "Grocery list", None)
        .expect("note");
    vault
        .create_object(space, ObjectType::Task, "Buy groceries", None)
        .expect("task");
    let vault = Rc::new(vault);

    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        central_shell::install_topbar_with_vault(&window, None, Some(Rc::clone(&vault)));
        let opened = Rc::new(RefCell::new(String::new()));
        let created = Rc::new(RefCell::new(String::new()));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        {
            let opened = Rc::clone(&opened);
            bridge.on_open_object(move |id| *opened.borrow_mut() = id.to_string());
            let created = Rc::clone(&created);
            bridge.on_palette_create_note(move |title| *created.borrow_mut() = title.to_string());
        }
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));

        // Opening with nothing typed lists recent objects.
        bridge.set_search_palette_open(true);
        slint::platform::update_timers_and_animations();
        let palette: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.301.DSK").collect();
        assert_eq!(palette.len(), 1, "search window should show once");
        assert_eq!(bridge.get_search_palette_section().as_str(), "Recent");

        // Typing runs full-text search and labels each hit with its type.
        type_text(&window, "grocer");
        assert_eq!(bridge.get_search_palette_query().as_str(), "grocer");
        assert_eq!(bridge.get_search_palette_section().as_str(), "Objects");
        let hits = bridge.get_search_hits();
        assert!(hits.row_count() >= 2, "expected the note and the task");
        let titles: Vec<String> = (0..hits.row_count())
            .filter_map(|i| hits.row_data(i))
            .map(|h| format!("{}|{}", h.title, h.type_name))
            .collect();
        assert!(
            titles
                .iter()
                .any(|t| t.starts_with("Grocery list|") && t.contains("Note")),
            "note hit with its type: {titles:?}"
        );
        assert!(
            titles.iter().any(|t| t == "Buy groceries|Task"),
            "task hit with its type: {titles:?}"
        );
        let create: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.401.DSK").collect();
        assert_eq!(create.len(), 1, "create row follows the hits");

        // Arrows move the highlight and wrap; Enter opens the highlighted hit.
        press(&window, Key::DownArrow.into());
        assert_eq!(bridge.get_search_palette_selected(), 1);
        press(&window, Key::UpArrow.into());
        press(&window, Key::UpArrow.into());
        assert_eq!(
            bridge.get_search_palette_selected(),
            hits.row_count() as i32,
            "up from the first row wraps to the create row"
        );
        press(&window, Key::DownArrow.into());
        assert_eq!(bridge.get_search_palette_selected(), 0);
        let first = hits.row_data(0).unwrap().object_id.to_string();
        press(&window, Key::Return.into());
        assert_eq!(opened.borrow().as_str(), first);
        assert!(
            !bridge.get_search_palette_open(),
            "opening closes the window"
        );
        assert!(!first.is_empty(), "a real object id was opened");

        // Esc closes without opening anything.
        bridge.set_search_palette_query("".into());
        bridge.set_search_palette_open(true);
        slint::platform::update_timers_and_animations();
        press(&window, Key::Escape.into());
        assert!(!bridge.get_search_palette_open());

        // No match: Enter on the create row makes a note with the typed name.
        bridge.set_search_palette_query("".into());
        bridge.set_search_palette_open(true);
        slint::platform::update_timers_and_animations();
        type_text(&window, "Zebra plan");
        assert_eq!(bridge.get_search_hits().row_count(), 0);
        press(&window, Key::Return.into());
        assert_eq!(created.borrow().as_str(), "Zebra plan");
        assert!(!bridge.get_search_palette_open());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
