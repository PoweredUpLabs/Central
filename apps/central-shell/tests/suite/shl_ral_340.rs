//! Dewey: `SHL.RAL.340.*.DSK` — Properties widget in the editing type sidebar (#206).

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::{ObjectType, PropertyFormat, PropertySection, PropertyValue, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

struct NoteFixture {
    type_id: String,
    note_a: String,
    note_b: String,
}

fn note_fixture(vault: &VaultManager) -> NoteFixture {
    let ty = vault
        .create_type_object(
            SPACE,
            "props-fix",
            "Note",
            "Notes",
            db_core::ObjectLayout::Basic,
        )
        .expect("fixture type");
    let layout = [
        (
            "tag",
            "Tag",
            PropertyFormat::MultiSelect,
            PropertySection::Header,
        ),
        (
            "status",
            "Status",
            PropertyFormat::Select,
            PropertySection::Header,
        ),
        (
            "assignee",
            "Assignee",
            PropertyFormat::Objects,
            PropertySection::Panel,
        ),
        ("url", "URL", PropertyFormat::Url, PropertySection::Panel),
        (
            "done",
            "Done",
            PropertyFormat::Checkbox,
            PropertySection::Hidden,
        ),
    ];
    for (key, name, format, section) in layout {
        let id = match vault.property_object_by_key(SPACE, key).expect("lookup") {
            Some(doc) => doc.id,
            None => {
                vault
                    .create_property_object(SPACE, key, name, format)
                    .expect("prop")
                    .id
            }
        };
        vault
            .attach_property_to_type_section(&ty.id, &id, section, None)
            .expect("attach");
    }
    let note_a = vault
        .create_object(
            SPACE,
            ObjectType::Custom("props-fix".into()),
            "Note A",
            None,
        )
        .expect("a")
        .id;
    vault
        .add_property_to_object(&note_a, "Mood", "text", "bright", true, false)
        .expect("mood");
    let note_b = vault
        .create_object(
            SPACE,
            ObjectType::Custom("props-fix".into()),
            "Note B",
            None,
        )
        .expect("b")
        .id;
    NoteFixture {
        type_id: ty.id,
        note_a,
        note_b,
    }
}

fn open_note(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>, id: &str) {
    let mut vault = vault.lock().expect("vault");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: id.to_string(),
        },
    );
    bind_snapshot_to_slint(window, &snapshot);
    window
        .global::<central_shell::CentralUiBridge>()
        .set_active_view_mode(SharedString::from("object_editor"));
}

async fn wait(ms: u64) {
    schema_ui::wait_ms(Duration::from_millis(ms)).await;
}

async fn open_type_editor(window: &CentralShell, type_id: &str) -> Result<(), String> {
    let bridge = window.global::<central_shell::SchemaUiBridge>();
    bridge.set_space_settings_open(true);
    bridge.invoke_edit_type(type_id.into());
    bridge.set_space_settings_open(false);
    wait(60).await;
    if !bridge.get_type_editor_open() {
        return Err("editing-type sidebar did not open".into());
    }
    Ok(())
}

fn widget_value(window: &CentralShell) -> Result<String, String> {
    let hits = by_label(window, "SHL.RAL.340.001.DSK");
    if hits.len() != 1 {
        return Err(format!("expected 1 widget, found {}", hits.len()));
    }
    Ok(hits[0].accessible_value().unwrap_or_default().to_string())
}

fn section_value(window: &CentralShell, code: &str) -> Result<String, String> {
    let hits = by_label(window, code);
    if hits.len() != 1 {
        return Err(format!("expected 1 {code}, found {}", hits.len()));
    }
    Ok(hits[0].accessible_value().unwrap_or_default().to_string())
}

fn run<F, Fut>(body: F)
where
    F: FnOnce(CentralShell, Arc<Mutex<VaultManager>>, NoteFixture) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let fx = note_fixture(&vault);
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            wire_schema_ui(&window, vault.clone());
            window.show().map_err(|e| e.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1400.0));
            body(window, vault, fx).await
        }
        .await;
        if let Err(err) = result {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

async fn click_label(window: &CentralShell, label: &str) -> Result<(), String> {
    let hits = by_label(window, label);
    if hits.len() != 1 {
        return Err(format!("expected 1 {label}, found {}", hits.len()));
    }
    hits[0].single_click(PointerEventButton::Left).await;
    wait(40).await;
    Ok(())
}

pub fn shl_ral_340_001_properties_widget() {
    run(|window, vault, fx| async move {
        open_note(&window, &vault, &fx.note_a);
        open_type_editor(&window, &fx.type_id).await?;
        assert_eq!(widget_value(&window)?, "sections:header,panel,hidden,found");
        Ok(())
    });
}

pub fn shl_ral_340_101_header_section() {
    run(|window, vault, fx| async move {
        open_note(&window, &vault, &fx.note_a);
        open_type_editor(&window, &fx.type_id).await?;
        let v = section_value(&window, "SHL.RAL.340.101.DSK")?;
        if !v.contains("tag") || !v.contains("status") {
            return Err(format!("header value {v}"));
        }
        Ok(())
    });
}

pub fn shl_ral_340_102_properties_panel_section() {
    run_section_test("SHL.RAL.340.102.DSK", "panel:assignee,url");
}

pub fn shl_ral_340_103_hidden_section() {
    run_section_test("SHL.RAL.340.103.DSK", "hidden:done");
}

fn run_section_test(code: &str, expect_prefix: &str) {
    let code = code.to_string();
    let expect = expect_prefix.to_string();
    run(move |window, vault, fx| {
        let code = code.clone();
        let expect = expect.clone();
        async move {
            open_note(&window, &vault, &fx.note_a);
            open_type_editor(&window, &fx.type_id).await?;
            let v = section_value(&window, &code)?;
            if !v.starts_with(&expect) {
                return Err(format!("got {v}, want prefix {expect}"));
            }
            Ok(())
        }
    });
}

pub fn shl_ral_340_104_found_in_objects() {
    run(|window, vault, fx| async move {
        open_note(&window, &vault, &fx.note_a);
        open_type_editor(&window, &fx.type_id).await?;
        assert_eq!(section_value(&window, "SHL.RAL.340.104.DSK")?, "found:mood");
        Ok(())
    });
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let ty = vault
        .create_type_object(
            SPACE,
            "props-b",
            "Note",
            "Notes",
            db_core::ObjectLayout::Basic,
        )
        .expect("type");
    let _b = vault
        .create_object(
            SPACE,
            ObjectType::Custom("props-b".into()),
            "Note B only",
            None,
        )
        .expect("b")
        .id;
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            wire_schema_ui(&window, vault.clone());
            window.show().map_err(|e| e.to_string())?;
            // Tall enough for the whole panel: what is scrolled out of view isn't found.
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1400.0));
            open_type_editor(&window, &ty.id).await?;
            if !by_label(&window, "SHL.RAL.340.104.DSK").is_empty() {
                return Err("found section should hide when empty".into());
            }
            Ok(())
        }
        .await;
        if let Err(err) = result {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("event loop");
    if !failure.borrow().is_empty() {
        panic!("{}", failure.borrow());
    }
}

pub fn shl_ral_340_201_add_and_remove() {
    run(|window, vault, fx| async move {
        open_note(&window, &vault, &fx.note_a);
        open_type_editor(&window, &fx.type_id).await?;
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.invoke_type_edit_found_property_add("mood".into());
        if !by_label(&window, "SHL.RAL.340.104.DSK").is_empty() {
            return Err("Mood is still listed under Found in objects".into());
        }
        let url_row = section_value(&window, "SHL.RAL.340.102.DSK")?;
        if !url_row.contains("url") {
            return Err(format!("panel before remove {url_row}"));
        }
        let url_id = vault
            .lock()
            .expect("vault")
            .property_object_by_key(SPACE, "url")
            .expect("url")
            .expect("url prop")
            .id;
        bridge.invoke_type_edit_remove_type_property(url_id.into());
        click_label(&window, "SHL.RAL.250.207.DSK@save").await?;
        wait(80).await;
        let panel = vault
            .lock()
            .expect("vault")
            .get_type_layout_config(SPACE, &ObjectType::Custom("props-fix".into()))
            .expect("layout")
            .expect("note")
            .panel_properties;
        if panel.iter().any(|k| k == "url") {
            return Err("url still on type".into());
        }
        if !panel.contains(&"mood".to_string()) {
            return Err(format!("mood not on panel {:?}", panel));
        }

        // Beside an open object, a property picked with + waits for Save too.
        let rating = vault
            .lock()
            .expect("vault")
            .create_property_object(SPACE, "rating", "Rating", PropertyFormat::Number)
            .expect("rating")
            .id;
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.invoke_edit_type_beside(fx.type_id.clone().into());
        wait(60).await;
        bridge.invoke_attach_property(rating.clone().into(), "panel".into());
        wait(60).await;
        let draft = section_value(&window, "SHL.RAL.340.102.DSK")?;
        if !draft.contains("rating") {
            return Err(format!("picked property not shown: {draft}"));
        }
        click_label(&window, "SHL.RAL.250.207.DSK@cancel").await?;
        wait(80).await;
        let ty = vault
            .lock()
            .expect("vault")
            .get_object(&fx.type_id)
            .expect("type")
            .expect("type doc");
        let saved = db_core::model::read_id_list_prop(&ty, "panel_properties");
        if saved.contains(&rating) {
            return Err("Cancel kept the picked property".into());
        }
        Ok(())
    });
}

fn handle_centre(
    window: &CentralShell,
    property_id: &str,
) -> Result<slint::LogicalPosition, String> {
    let wanted = format!("drag:{property_id}");
    let handle = by_label(window, "SHL.RAL.340.301.DSK")
        .into_iter()
        .find(|hit| hit.accessible_value().unwrap_or_default() == wanted.as_str())
        .ok_or_else(|| format!("no handle {wanted}"))?;
    let at = handle.absolute_position();
    let size = handle.size();
    Ok(slint::LogicalPosition::new(
        at.x + size.width / 2.0,
        at.y + size.height / 2.0,
    ))
}

async fn drag(window: &CentralShell, from: slint::LogicalPosition, to: slint::LogicalPosition) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let send = |event| window.window().dispatch_event(event);
    send(WindowEvent::PointerMoved { position: from });
    send(WindowEvent::PointerPressed {
        position: from,
        button: PointerEventButton::Left,
    });
    wait(20).await;
    for step in 1..=5 {
        let part = step as f32 / 5.0;
        send(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(
                from.x + (to.x - from.x) * part,
                from.y + (to.y - from.y) * part,
            ),
        });
        wait(20).await;
    }
    send(WindowEvent::PointerReleased {
        position: to,
        button: PointerEventButton::Left,
    });
    wait(60).await;
}

pub fn shl_ral_340_301_drag_between_sections() {
    run(|window, vault, fx| async move {
        let status_id = vault
            .lock()
            .expect("vault")
            .property_object_by_key(SPACE, "status")
            .expect("status")
            .expect("status prop")
            .id;
        let tag_id = vault
            .lock()
            .expect("vault")
            .property_object_by_key(SPACE, "tag")
            .expect("tag")
            .map(|d| d.id)
            .unwrap_or_default();
        open_note(&window, &vault, &fx.note_a);
        open_type_editor(&window, &fx.type_id).await?;
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        // Press Status's handle, move under Done and let go: a real drag.
        let done_id = vault
            .lock()
            .expect("vault")
            .property_object_by_key(SPACE, "done")
            .expect("done")
            .expect("done prop")
            .id;
        let from = handle_centre(&window, &status_id)?;
        let to = handle_centre(&window, &done_id)?;
        drag(
            &window,
            from,
            slint::LogicalPosition::new(to.x, to.y + 20.0),
        )
        .await;
        let hidden_draft = section_value(&window, "SHL.RAL.340.103.DSK")?;
        if hidden_draft != "hidden:done,status" {
            return Err(format!("after the drag: {hidden_draft}"));
        }
        bridge.invoke_type_edit_property_menu(tag_id.into(), "down".into());
        click_label(&window, "SHL.RAL.250.207.DSK@save").await?;
        wait(80).await;
        let ty = vault
            .lock()
            .expect("vault")
            .get_object(&fx.type_id)
            .expect("type")
            .expect("type doc");
        let hidden = db_core::model::read_id_list_prop(&ty, "hidden_properties");
        if !hidden.iter().any(|id| id == &status_id) {
            return Err("status not hidden after save".into());
        }
        Ok(())
    });
}
