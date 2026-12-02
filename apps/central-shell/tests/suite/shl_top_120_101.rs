//! Dewey: `SHL.TOP.120.101.DSK` — global command / search bar backed by the FTS palette.

use std::rc::Rc;

use central_shell::{CentralWin11Shell, TopbarQuery};
use db_core::{ObjectType, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

fn press(window: &CentralWin11Shell, text: &str) {
    let text = SharedString::from(text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

fn press_key(window: &CentralWin11Shell, key: SharedString) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: key.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: key });
}

pub fn shl_top_120_101_command_and_i8_search() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    for i in 0..50 {
        let title = if i == 17 {
            "Write the vault spec".to_string()
        } else {
            format!("Corpus note {i:02}")
        };
        vault
            .create_object(space, ObjectType::Note, &title, None)
            .expect("seed");
    }

    assert_eq!(
        central_shell::run_topbar_query("new", &[]),
        TopbarQuery::NewObject
    );

    let vault = Rc::new(vault);
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = CentralWin11Shell::new().expect("shell window");
        central_shell::install_topbar_with_vault(&window, None, Some(Rc::clone(&vault)));
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();

        let search: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.101.DSK-inline")
                .collect();
        assert!(!search.is_empty(), "inline search missing");
        search[0].single_click(PointerEventButton::Left).await;
        for ch in ["n", "e", "w"] {
            press(&window, ch);
        }
        press_key(&window, Key::Return.into());
        assert_eq!(bridge.get_search_query().as_str(), "new");
        assert!(bridge.get_quick_new_object_open());
        assert_eq!(bridge.get_search_results_label().as_str(), "New object");

        bridge.set_quick_new_object_open(false);
        bridge.set_search_query("".into());
        bridge.invoke_submit_search("vault spec".into());
        let label = bridge.get_search_results_label().as_str().to_string();
        assert!(
            label.contains("Write the vault spec"),
            "expected vault corpus hit, got {label}"
        );
        assert!(!bridge.get_search_hit_id().is_empty());

        let palette: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.301.DSK").collect();
        assert_eq!(palette.len(), 1);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
