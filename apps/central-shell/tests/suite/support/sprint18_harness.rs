// Shared helpers for sprint 18 editor-block shell tests.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, Once};

use i_slint_backend_testing::ElementHandle;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use ui_bridge::{BlockTreeStateMachine, ProjectedBlock, Sprint18Surface};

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
        id: "obj-sprint18".into(),
        space_id: "space-personal-vault".into(),
        title: "Sprint 18".into(),
        type_key: "page".into(),
        type_name: "Page".into(),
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
fn slint_block(block: &ProjectedBlock) -> central_shell::UiBlock {
    central_shell::UiBlock {
        id: block.id.as_str().into(),
        index: block.index,
        block_type: block.block_type.as_str().into(),
        text: block.text.as_str().into(),
        checked: block.checked,
        meta: block.meta.as_str().into(),
        depth: 1,
    }
}

#[allow(dead_code)]
fn publish(window: &central_shell::CentralShell, surface: &Sprint18Surface) {
    let bridge = window.global::<central_shell::CentralUiBridge>();
    let rows: Vec<_> = surface.blocks.iter().map(slint_block).collect();
    bridge.set_active_object_blocks(ModelRc::from(Rc::new(VecModel::from(rows))));
    bridge.set_sprint18_prose(SharedString::from(surface.prose.as_str()));
    bridge.set_sprint18_table(SharedString::from(surface.table.as_str()));
    bridge.set_sprint18_links(SharedString::from(surface.links.as_str()));
    bridge.set_sprint18_structure(SharedString::from(surface.structure.as_str()));
    bridge.set_sprint18_mentions(SharedString::from(surface.mentions.as_str()));
}

#[allow(dead_code)]
fn show(editor: &BlockTreeStateMachine) -> central_shell::CentralShell {
    let window = central_shell::CentralShell::new().expect("shell window");
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_active_view_mode(SharedString::from("object_editor"));
    bridge.set_active_object(card());
    let nodes = editor.blocks().expect("blocks");
    publish(&window, &Sprint18Surface::from_nodes(&nodes));
    window
        .window()
        .set_size(slint::LogicalSize::new(1680.0, 1600.0));
    window.show().expect("show shell");
    window
}

#[allow(dead_code)]
fn by_label(window: &central_shell::CentralShell, label: &str) -> Vec<ElementHandle> {
    dewey_select(window, label).into_iter().collect()
}

#[allow(dead_code)]
fn label_value(window: &central_shell::CentralShell, label: &str) -> Result<String, String> {
    let found = by_label(window, label);
    if found.len() != 1 {
        return Err(format!("expected one {label}, found {}", found.len()));
    }
    Ok(found[0]
        .accessible_value()
        .unwrap_or_default()
        .to_string())
}

#[allow(dead_code)]
fn finish(failure: Rc<RefCell<String>>) {
    assert!(failure.borrow().is_empty(), "{}", failure.borrow());
}

#[allow(dead_code)]
fn persisted(editor: &mut BlockTreeStateMachine) -> BlockTreeStateMachine {
    let bytes = editor.to_automerge_bytes();
    BlockTreeStateMachine::from_automerge_bytes(&bytes).expect("reload blocks")
}

include!("dewey_select.rs");
