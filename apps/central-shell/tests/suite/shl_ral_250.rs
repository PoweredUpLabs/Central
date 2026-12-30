//! Dewey: `SHL.RAL.250.001.DSK`, `SHL.RAL.250.207.DSK`, `SHL.RAL.310.201.DSK` — the
//! editing type sidebar (#203). Edit type in the object properties sidebar opens it
//! in the right sidebar frame; the Types panel's Edit opens the same sidebar with its
//! preview. Names are a draft until Save; Cancel drops them.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::future::Future;

use slint::Model;
use std::sync::Arc;
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::model::{type_name, type_plural_name};
use db_core::{ObjectLayout, ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

/// A User type "Cookbook" with one object, "Soup".
struct Fixture {
    type_id: String,
    soup: String,
}

fn fixture(vault: &VaultManager) -> Fixture {
    let ty = vault
        .create_type_object(
            SPACE,
            "cookbook",
            "Cookbook",
            "Cookbooks",
            ObjectLayout::Basic,
        )
        .expect("cookbook type");
    let soup = vault
        .create_object(SPACE, ObjectType::Custom("cookbook".into()), "Soup", None)
        .expect("soup")
        .id;
    Fixture {
        type_id: ty.id,
        soup,
    }
}

fn open(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>, object_id: &str) {
    let mut vault = vault.lock().expect("vault");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    );
    bind_snapshot_to_slint(window, &snapshot);
    let shell = window.global::<central_shell::CentralUiBridge>();
    shell.set_active_view_mode(SharedString::from("object_editor"));
    shell.set_object_properties_open(true);
    shell.set_right_sidebar_mode(SharedString::from("properties"));
}

async fn wait(ms: u64) {
    schema_ui::wait_ms(Duration::from_millis(ms)).await;
}

fn visible(window: &CentralShell, key: &str) -> Vec<ElementHandle> {
    by_label(window, key)
        .into_iter()
        .filter(|h| h.size().height > 0.5 && h.size().width > 0.5)
        .collect()
}

/// Click the one visible control `code@value`.
async fn click(window: &CentralShell, key: &str) -> Result<(), String> {
    let hits = visible(window, key);
    if hits.len() != 1 {
        return Err(format!("expected 1 visible {key}, found {}", hits.len()));
    }
    hits[0].single_click(PointerEventButton::Left).await;
    wait(40).await;
    Ok(())
}

fn value_of(window: &CentralShell, code: &str) -> Result<String, String> {
    match visible(window, code).as_slice() {
        [one] => Ok(one.accessible_value().unwrap_or_default().to_string()),
        other => Err(format!("expected 1 visible {code}, found {}", other.len())),
    }
}

/// The name or plural field (`SHL.RAL.310.201`, description `name` or `plural`).
fn field(window: &CentralShell, part: &str) -> Result<ElementHandle, String> {
    let hits: Vec<_> = visible(window, "SHL.RAL.310.201.DSK")
        .into_iter()
        .filter(|h| h.accessible_description().as_deref() == Some(part))
        .collect();
    match hits.len() {
        1 => Ok(hits.into_iter().next().unwrap()),
        n => Err(format!("expected 1 {part} field, found {n}")),
    }
}

/// Open the sidebar from the open object's properties sidebar (Edit type).
async fn edit_type_beside(window: &CentralShell) -> Result<(), String> {
    click(window, "SHL.RAL.270.001.DSK@edit-type").await?;
    let mode = value_of(window, "SHL.RAL.040.001.DSK")?;
    if mode != "mode:edit-type" {
        return Err(format!("frame {mode:?} after Edit type"));
    }
    Ok(())
}

fn names(vault: &Arc<Mutex<VaultManager>>, id: &str) -> (String, String) {
    let doc = vault.lock().unwrap().get_object(id).unwrap().unwrap();
    (type_name(&doc), type_plural_name(&doc))
}

/// A seeded System type (`collection` after CNTRL-F-034 made `note` a User type).
fn system_type_id(vault: &VaultManager) -> Result<String, String> {
    vault
        .type_object_by_key(SPACE, "collection")
        .map_err(|e| e.to_string())?
        .map(|doc| doc.id)
        .ok_or_else(|| "no Collection system type".into())
}

fn run<F, Fut>(body: F)
where
    F: FnOnce(CentralShell, Arc<Mutex<VaultManager>>, Fixture) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let fx = fixture(&vault);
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
                .set_size(slint::LogicalSize::new(1680.0, 900.0));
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
    drop(dir);
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

/// Dewey: `SHL.RAL.250.001.DSK` — Edit type in the properties sidebar shows the
/// editing type sidebar for the object's type in the right sidebar frame; the Types
/// panel's Edit opens the same sidebar for that type.
pub fn shl_ral_250_001_editing_type_sidebar() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        let want = format!(
            "type:{};widgets:names,layout,templates,properties",
            fx.type_id
        );
        let value = value_of(&window, "SHL.RAL.250.001.DSK")?;
        if value != want {
            return Err(format!("sidebar value {value:?}, want {want:?}"));
        }
        if !visible(&window, "SHL.RAL.270.001.DSK@edit-type").is_empty() {
            return Err("properties sidebar still shows beside the editing type sidebar".into());
        }
        click(&window, "SHL.RAL.250.207.DSK@cancel").await?;
        let mode = value_of(&window, "SHL.RAL.040.001.DSK")?;
        if mode != "mode:properties" {
            return Err(format!("frame {mode:?} after Cancel"));
        }

        // The Types panel in the space's settings opens the same sidebar.
        let schema = window.global::<central_shell::SchemaUiBridge>();
        schema.invoke_refresh_content_model();
        schema.set_space_settings_page("object_types".into());
        schema.set_space_settings_open(true);
        wait(40).await;
        click(&window, &format!("SHL.RAL.250.001.DSK@edit:{}", fx.type_id)).await?;
        if !schema.get_type_editor_open() {
            return Err("Types panel Edit did not open the sidebar".into());
        }
        let sidebars: Vec<_> = visible(&window, "SHL.RAL.250.001.DSK")
            .into_iter()
            .filter(|h| {
                h.accessible_value()
                    .is_some_and(|v| v.starts_with(&format!("type:{}", fx.type_id)))
            })
            .collect();
        if sidebars.len() != 1 {
            return Err(format!("Types panel sidebar count {}", sidebars.len()));
        }
        Ok(())
    });
}

/// Dewey: `SHL.RAL.250.207.DSK` — Cancel leaves "Cookbook"; Save renames it to "Dish"
/// in the vault, the Types panel and the open object's sidebar, and brings the
/// properties sidebar back. A refused Save shows why and keeps the sidebar open.
pub fn shl_ral_250_207_save_and_cancel() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        field(&window, "name")?.set_accessible_value("Dish");
        wait(20).await;
        click(&window, "SHL.RAL.250.207.DSK@cancel").await?;
        if names(&vault, &fx.type_id).0 != "Cookbook" {
            return Err("Cancel renamed the type".into());
        }
        if value_of(&window, "SHL.RAL.040.001.DSK")? != "mode:properties" {
            return Err("Cancel did not bring the properties sidebar back".into());
        }

        edit_type_beside(&window).await?;
        field(&window, "name")?.set_accessible_value("Dish");
        wait(20).await;
        click(&window, "SHL.RAL.250.207.DSK@save").await?;
        if names(&vault, &fx.type_id) != ("Dish".into(), "Dishs".into()) {
            return Err(format!("saved names {:?}", names(&vault, &fx.type_id)));
        }
        if value_of(&window, "SHL.RAL.040.001.DSK")? != "mode:properties" {
            return Err("Save did not bring the properties sidebar back".into());
        }
        let shell = window.global::<central_shell::CentralUiBridge>();
        if shell.get_active_object().type_name.as_str() != "Dish" {
            return Err(format!(
                "open object still shows {:?}",
                shell.get_active_object().type_name
            ));
        }
        let schema = window.global::<central_shell::SchemaUiBridge>();
        let listed = schema
            .get_content_types()
            .iter()
            .any(|row| row.id.as_str() == fx.type_id && row.name.as_str() == "Dish");
        if !listed {
            return Err("Types panel does not show Dish".into());
        }

        // Leaving the Object types preview by Escape or a click outside asks before it
        // drops a change, and closes straight away when there is none.
        let schema = window.global::<central_shell::SchemaUiBridge>();
        let open_preview = || {
            schema.set_space_settings_open(true);
            schema.invoke_edit_type(fx.type_id.as_str().into());
            schema.set_space_settings_open(false);
        };
        open_preview();
        wait(40).await;
        // Looking a field up builds the preview, as drawing it does in the app.
        field(&window, "name")?;
        wait(20).await;
        schema.set_type_leave_requests(schema.get_type_leave_requests() + 1);
        wait(40).await;
        if schema.get_type_editor_open() || schema.get_type_leave_open() {
            return Err("leaving an unchanged type should close without asking".into());
        }

        open_preview();
        wait(40).await;
        field(&window, "name")?.set_accessible_value("Plate");
        wait(20).await;
        schema.set_type_leave_requests(schema.get_type_leave_requests() + 1);
        wait(40).await;
        if !schema.get_type_editor_open() || !schema.get_type_leave_open() {
            return Err("leaving with a new name should ask first".into());
        }
        click(&window, "SHL.RAL.250.207.DSK@keep-editing").await?;
        if !schema.get_type_editor_open() || schema.get_type_leave_open() {
            return Err("Keep editing should stay on the draft".into());
        }
        schema.set_type_leave_requests(schema.get_type_leave_requests() + 1);
        wait(40).await;
        click(&window, "SHL.RAL.250.207.DSK@discard").await?;
        if schema.get_type_editor_open() || names(&vault, &fx.type_id).0 != "Dish" {
            return Err("Discard should close and keep the saved name".into());
        }

        // A System type refuses a rename: the message shows, nothing changes and
        // the sidebar stays open.
        let collection = system_type_id(&vault.lock().unwrap())?;
        let before = names(&vault, &collection).0;
        schema.set_space_settings_open(true);
        schema.invoke_edit_type(collection.as_str().into());
        schema.set_space_settings_open(false);
        wait(40).await;
        schema.invoke_type_edit_save("Renamed collection".into(), "".into());
        wait(20).await;
        if schema.get_type_edit_error().is_empty() || !schema.get_type_editor_open() {
            return Err("refused Save should show a message and stay open".into());
        }
        if names(&vault, &collection).0 != before {
            return Err("System type was renamed".into());
        }
        Ok(())
    });
}

/// Dewey: `SHL.RAL.310.201.DSK` — a System type's name is read-only and its plural
/// saves; an empty plural on "Dish" saves as "Dishs".
pub fn shl_ral_310_201_type_names() {
    run(|window, vault, fx| async move {
        let collection = system_type_id(&vault.lock().unwrap())?;
        let before_name = names(&vault, &collection).0;
        let schema = window.global::<central_shell::SchemaUiBridge>();
        schema.set_space_settings_open(true);
        schema.invoke_edit_type(collection.as_str().into());
        schema.set_space_settings_open(false);
        wait(40).await;
        if field(&window, "name")?.accessible_read_only() != Some(true) {
            return Err("System type name should be read-only".into());
        }
        if field(&window, "plural")?.accessible_read_only() == Some(true) {
            return Err("System type plural should be editable".into());
        }
        field(&window, "plural")?.set_accessible_value("Collections edited");
        wait(20).await;
        click(&window, "SHL.RAL.250.207.DSK@save").await?;
        if names(&vault, &collection) != (before_name.clone(), "Collections edited".into()) {
            return Err(format!("Collection names {:?}", names(&vault, &collection)));
        }

        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        field(&window, "name")?.set_accessible_value("Dish");
        field(&window, "plural")?.set_accessible_value("");
        wait(20).await;
        click(&window, "SHL.RAL.250.207.DSK@save").await?;
        if names(&vault, &fx.type_id) != ("Dish".into(), "Dishs".into()) {
            return Err(format!("Dish names {:?}", names(&vault, &fx.type_id)));
        }
        Ok(())
    });
}

fn press(window: &CentralShell, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    for event in [
        slint::platform::WindowEvent::KeyPressed { text: text.clone() },
        slint::platform::WindowEvent::KeyReleased { text },
    ] {
        window.window().dispatch_event(event);
    }
    slint::platform::update_timers_and_animations();
}

/// Dewey: `SHL.RAL.250.001.DSK` — the panel works from the keyboard alone: type a
/// name, Tab to Header position, pick Center, then go back to Save (#731).
pub fn shl_ral_250_001_keyboard_only() {
    use slint::platform::Key;
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        // Start in the name field with its text selected, as Tab leaves it.
        field(&window, "name")?
            .single_click(PointerEventButton::Left)
            .await;
        press(&window, Key::Backtab);
        press(&window, Key::Tab);
        for letter in ["D", "i", "s", "h"] {
            press(&window, letter);
        }
        // Icon, plural, Layout type, Header position.
        for _ in 0..4 {
            press(&window, Key::Tab);
        }
        press(&window, Key::Return);
        wait(20).await;
        if visible(&window, "SHL.RAL.320.202.DSK@center").len() != 1 {
            return Err("Enter did not open Header position".into());
        }
        press(&window, Key::Escape);
        wait(20).await;
        if !visible(&window, "SHL.RAL.320.202.DSK@center").is_empty() {
            return Err("Escape did not close the menu".into());
        }
        press(&window, " ");
        wait(20).await;
        press(&window, Key::Tab);
        press(&window, Key::Tab);
        press(&window, Key::Return);
        wait(20).await;
        let widget = value_of(&window, "SHL.RAL.320.001.DSK")?;
        if !widget.contains("header:center") {
            return Err(format!("layout after the keyboard pick: {widget}"));
        }
        // Layout type, plural, icon, name, Save.
        for _ in 0..5 {
            press(&window, Key::Backtab);
        }
        press(&window, Key::Return);
        wait(40).await;
        if names(&vault, &fx.type_id).0 != "Dish" {
            return Err(format!("saved names {:?}", names(&vault, &fx.type_id)));
        }
        if value_of(&window, "SHL.RAL.040.001.DSK")? != "mode:properties" {
            return Err("Save did not bring the properties sidebar back".into());
        }
        Ok(())
    });
}

/// Dewey: `SHL.RAL.250.001.DSK` — in the smallest window the panel keeps its title
/// row, fits the width, and scrolls down to Delete type by wheel or Tab (#731).
pub fn shl_ral_250_001_smallest_window() {
    use slint::platform::{Key, WindowEvent};
    run(|window, _vault, fx| async move {
        window
            .window()
            .set_size(slint::LogicalSize::new(360.0, 480.0));
        let schema = window.global::<central_shell::SchemaUiBridge>();
        schema.set_space_settings_open(true);
        schema.invoke_edit_type(fx.type_id.as_str().into());
        schema.set_space_settings_open(false);
        wait(40).await;

        for key in [
            "SHL.RAL.250.207.DSK@cancel",
            "SHL.RAL.250.207.DSK@save",
            "SHL.RAL.320.206.DSK@menu:basic",
        ] {
            let hits = visible(&window, key);
            let [one] = hits.as_slice() else {
                return Err(format!("expected 1 {key}, found {}", hits.len()));
            };
            let left = one.absolute_position().x;
            let right = left + one.size().width;
            if left < 0.0 || right > 360.0 {
                return Err(format!("{key} runs off the window: {left}..{right}"));
            }
        }

        // A control scrolled out of view isn't found at all.
        let delete_in_view = |window: &CentralShell| {
            visible(window, "SHL.RAL.250.208.DSK").iter().any(|one| {
                let bottom = one.absolute_position().y + one.size().height;
                bottom <= 480.0
            })
        };
        if delete_in_view(&window) {
            return Err("this window should be too short for the whole panel".into());
        }
        let position = slint::LogicalPosition::new(200.0, 300.0);
        let wheel = |delta_y: f32| {
            window
                .window()
                .dispatch_event(WindowEvent::PointerScrolled {
                    position,
                    delta_x: 0.0,
                    delta_y,
                });
        };
        wheel(-4000.0);
        wait(300).await;
        if !delete_in_view(&window) {
            return Err("the wheel did not reach Delete type".into());
        }
        let save = visible(&window, "SHL.RAL.250.207.DSK@save")[0].absolute_position();
        if save.y > 48.0 {
            return Err("the title row scrolled away".into());
        }
        wheel(4000.0);
        wait(300).await;

        // Tab brings each control it lands on into view, down to the last one.
        field(&window, "name")?
            .single_click(PointerEventButton::Left)
            .await;
        for _ in 0..60 {
            press(&window, Key::Tab);
            if delete_in_view(&window) {
                return Ok(());
            }
        }
        Err("Tab never reached Delete type".into())
    });
}

/// Dewey: `CVS.SCM.210.120.DSK` — a type's page (Figma `1264:1216`): the layout preview
/// fills 80% of the canvas and follows the panel, Editing type takes the right rail, and
/// the left rail stays. Space settings waits behind it and is back after Cancel. In the
/// smallest window only the panel shows.
pub fn cvs_scm_210_120_type_page() {
    run(|window, _vault, fx| async move {
        window
            .window()
            .set_size(slint::LogicalSize::new(1600.0, 900.0));
        let schema = window.global::<central_shell::SchemaUiBridge>();
        schema.set_space_settings_open(true);
        schema.set_space_settings_page("object_types".into());
        schema.invoke_edit_type(fx.type_id.as_str().into());
        wait(60).await;

        let card = |window: &CentralShell| -> Result<(f32, f32, String), String> {
            let hits = visible(window, "CVS.SCM.210.120.DSK");
            let [one] = hits.as_slice() else {
                return Err(format!("expected 1 layout preview, found {}", hits.len()));
            };
            Ok((
                one.absolute_position().x,
                one.size().width,
                one.accessible_value().unwrap_or_default().to_string(),
            ))
        };
        // Canvas: 1600 less the dock (64), left rail (256) and right rail (320).
        let (x, width, value) = card(&window)?;
        if (width - 768.0).abs() > 1.0 || (x - 416.0).abs() > 1.0 || value != "basic|left|line" {
            return Err(format!("preview at {x}, {width} wide, {value}"));
        }
        if !visible(&window, "SHL.SET.070.016.DSK").is_empty() {
            return Err("Space settings shows over the type's page".into());
        }
        schema.invoke_type_edit_set_layout("action".into(), "center".into(), "list".into(), true);
        wait(40).await;
        let (x, width, value) = card(&window)?;
        if width < 920.0 || x > 340.0 || value != "action|center|list|full" {
            return Err(format!("full width preview at {x}, {width} wide, {value}"));
        }

        window
            .window()
            .set_size(slint::LogicalSize::new(360.0, 480.0));
        wait(40).await;
        if !visible(&window, "CVS.SCM.210.120.DSK").is_empty() {
            return Err("the preview shows in the smallest window".into());
        }
        window
            .window()
            .set_size(slint::LogicalSize::new(1600.0, 900.0));
        wait(40).await;
        click(&window, "SHL.RAL.250.207.DSK@cancel").await?;
        if visible(&window, "SHL.SET.070.016.DSK").len() != 1 {
            return Err("Cancel did not bring Space settings back".into());
        }
        Ok(())
    });
}
