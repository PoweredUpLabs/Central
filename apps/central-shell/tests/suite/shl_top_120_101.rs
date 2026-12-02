//! Dewey: `SHL.TOP.120.101.DSK` — global command and i8 search bar.

use std::rc::Rc;

use central_shell::{CentralWin11Shell, TopbarDocument, TopbarQuery, UiObjectCard};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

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

fn card(id: &str, title: &str) -> UiObjectCard {
    UiObjectCard {
        id: id.into(),
        space_id: "space-personal-vault".into(),
        title: title.into(),
        type_key: "task".into(),
        type_name: "Task".into(),
        status: "Backlog".into(),
        priority: "Medium".into(),
        updated_at_label: "".into(),
        summary_props: "".into(),
        is_private: true,
        start_minute_24h: 540,
        duration_minutes: 60,
        thumbnail_cid: "".into(),
        thumbnail_bytes: 0,
    }
}

pub fn shl_top_120_101_command_and_i8_search() {
    let docs = vec![
        TopbarDocument {
            object_id: "obj-milk".to_string(),
            space_id: "space-personal-vault".to_string(),
            title: "Buy milk".to_string(),
        },
        TopbarDocument {
            object_id: "obj-spec".to_string(),
            space_id: "space-personal-vault".to_string(),
            title: "Write the vault spec".to_string(),
        },
    ];
    assert_eq!(
        central_shell::run_topbar_query("vault", &docs),
        TopbarQuery::Hit {
            title: "Write the vault spec".to_string(),
            object_id: "obj-spec".to_string(),
        }
    );

    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = CentralWin11Shell::new().expect("shell window");
        central_shell::install_topbar(&window, None);
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_query_objects(ModelRc::from(Rc::new(VecModel::from(vec![
            card("obj-milk", "Buy milk"),
            card("obj-spec", "Write the vault spec"),
        ]))));

        let search: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.101.DSK").collect();
        assert_eq!(search.len(), 1);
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
        search[0].single_click(PointerEventButton::Left).await;
        for ch in ["v", "a", "u", "l", "t"] {
            press(&window, ch);
        }
        press_key(&window, Key::Return.into());
        assert_eq!(bridge.get_search_query().as_str(), "vault");
        assert_eq!(
            bridge.get_search_results_label().as_str(),
            "Write the vault spec"
        );
        assert_eq!(bridge.get_search_hit_id().as_str(), "obj-spec");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
