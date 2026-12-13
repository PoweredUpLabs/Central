// Shared helpers for the object-page Dewey tests (`CVS.BLK`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, Once};

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

#[allow(dead_code)]
fn lock_slint() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    static INIT: Once = Once::new();
    let guard = LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    INIT.call_once(|| {
        crate::i_slint_backend_testing::init_integration_test_with_system_time();
    });
    guard
}

#[allow(dead_code)]
fn card() -> central_shell::UiObjectCard {
    central_shell::UiObjectCard {
        id: "obj-1".into(),
        space_id: "space-personal-vault".into(),
        title: "Draft title".into(),
        type_key: "task".into(),
        type_name: "Task".into(),
        status: "Backlog".into(),
        priority: "Medium".into(),
        updated_at_label: "just now".into(),
        summary_props: String::new().into(),
        is_private: true,
        start_minute_24h: 540,
        duration_minutes: 60,
        thumbnail_cid: "".into(),
        thumbnail_bytes: 0,
        is_done: false,
    }
}

#[allow(dead_code)]
fn text_prop(value: &str, public: bool) -> central_shell::UiProperty {
    central_shell::UiProperty {
        key: "notes".into(),
        name: "Notes".into(),
        prop_type: "text".into(),
        value: value.into(),
        is_public: public,
        target_object_id: String::new().into(),
        target_object_title: String::new().into(),
        ..Default::default()
    }
}

#[allow(dead_code)]
fn block(id: &str, index: i32, text: &str) -> central_shell::UiBlock {
    central_shell::UiBlock {
        id: id.into(),
        index,
        block_type: "paragraph".into(),
        text: text.into(),
        checked: false,
        meta: "Text".into(),
        depth: 1,
    }
}

#[allow(dead_code)]
fn object_type(key: &str, name: &str) -> central_shell::UiObjectType {
    central_shell::UiObjectType {
        key: key.into(),
        name: name.into(),
        plural_name: name.into(),
        icon: "star".into(),
        object_count: 0,
        is_system: true,
        is_selected: key == "task",
        default_template_id: "".into(),
    }
}

#[allow(dead_code)]
fn open_editor(
    properties: Vec<central_shell::UiProperty>,
    blocks: Vec<central_shell::UiBlock>,
) -> central_shell::CentralShell {
    let window = central_shell::CentralShell::new().expect("shell window");
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_active_view_mode(SharedString::from("object_editor"));
    bridge.set_active_object(card());
    bridge.set_active_object_properties(ModelRc::from(Rc::new(VecModel::from(properties))));
    bridge.set_active_object_blocks(ModelRc::from(Rc::new(VecModel::from(blocks))));
    bridge.set_object_types(ModelRc::from(Rc::new(VecModel::from(vec![
        object_type("task", "Task"),
        object_type("note", "Note"),
    ]))));
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 900.0));
    window.show().expect("show shell");
    window
}

#[allow(dead_code)]
fn by_label(window: &central_shell::CentralShell, label: &str) -> Vec<ElementHandle> {
    dewey_select(window, label).into_iter().collect()
}

#[allow(dead_code)]
fn finish(failure: Rc<RefCell<String>>) {
    assert!(
        failure.borrow().is_empty(),
        "{}",
        failure.borrow()
    );
}

include!("dewey_select.rs");
