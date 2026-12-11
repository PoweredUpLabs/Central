//! Dewey: `SHL.RSB.220.101.DSK`, `SHL.RSB.220.201.DSK`, `SHL.RSB.310.201.DSK` — the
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

/// A User type "Recipe" with one object, "Soup".
struct Fixture {
    type_id: String,
    soup: String,
}

fn fixture(vault: &VaultManager) -> Fixture {
    let ty = vault
        .create_type_object(SPACE, "recipe", "Recipe", "Recipes", ObjectLayout::Basic)
        .expect("recipe type");
    let soup = vault
        .create_object(SPACE, ObjectType::Custom("recipe".into()), "Soup", None)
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

/// The name or plural field (`SHL.RSB.310.201`, description `name` or `plural`).
fn field(window: &CentralShell, part: &str) -> Result<ElementHandle, String> {
    let hits: Vec<_> = visible(window, "SHL.RSB.310.201.DSK")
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
    click(window, "SHL.RSB.210.101.DSK@edit-type").await?;
    let mode = value_of(window, "SHL.RSB.010.001.DSK")?;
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

/// Dewey: `SHL.RSB.220.101.DSK` — Edit type in the properties sidebar shows the
/// editing type sidebar for the object's type in the right sidebar frame; the Types
/// panel's Edit opens the same sidebar for that type.
pub fn shl_rsb_220_101_editing_type_sidebar() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        let want = format!(
            "type:{};widgets:names,layout,templates,properties",
            fx.type_id
        );
        let value = value_of(&window, "SHL.RSB.220.101.DSK")?;
        if value != want {
            return Err(format!("sidebar value {value:?}, want {want:?}"));
        }
        if !visible(&window, "SHL.RSB.210.101.DSK@edit-type").is_empty() {
            return Err("properties sidebar still shows beside the editing type sidebar".into());
        }
        click(&window, "SHL.RSB.220.201.DSK@cancel").await?;
        let mode = value_of(&window, "SHL.RSB.010.001.DSK")?;
        if mode != "mode:properties" {
            return Err(format!("frame {mode:?} after Cancel"));
        }

        // The Types panel (content model) Edit opens the same sidebar.
        let schema = window.global::<central_shell::SchemaUiBridge>();
        schema.invoke_open_content_model();
        wait(40).await;
        click(&window, &format!("SHL.RSB.220.101.DSK@edit:{}", fx.type_id)).await?;
        if !schema.get_type_editor_open() {
            return Err("Types panel Edit did not open the sidebar".into());
        }
        let sidebars: Vec<_> = visible(&window, "SHL.RSB.220.101.DSK")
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

/// Dewey: `SHL.RSB.220.201.DSK` — Cancel leaves "Recipe"; Save renames it to "Dish"
/// in the vault, the Types panel and the open object's sidebar, and brings the
/// properties sidebar back. A refused Save shows why and keeps the sidebar open.
pub fn shl_rsb_220_201_save_and_cancel() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        field(&window, "name")?.set_accessible_value("Dish");
        wait(20).await;
        click(&window, "SHL.RSB.220.201.DSK@cancel").await?;
        if names(&vault, &fx.type_id).0 != "Recipe" {
            return Err("Cancel renamed the type".into());
        }
        if value_of(&window, "SHL.RSB.010.001.DSK")? != "mode:properties" {
            return Err("Cancel did not bring the properties sidebar back".into());
        }

        edit_type_beside(&window).await?;
        field(&window, "name")?.set_accessible_value("Dish");
        wait(20).await;
        click(&window, "SHL.RSB.220.201.DSK@save").await?;
        if names(&vault, &fx.type_id) != ("Dish".into(), "Dishs".into()) {
            return Err(format!("saved names {:?}", names(&vault, &fx.type_id)));
        }
        if value_of(&window, "SHL.RSB.010.001.DSK")? != "mode:properties" {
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

/// Dewey: `SHL.RSB.310.201.DSK` — a System type's name is read-only and its plural
/// saves; an empty plural on "Dish" saves as "Dishs".
pub fn shl_rsb_310_201_type_names() {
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
        click(&window, "SHL.RSB.220.201.DSK@save").await?;
        if names(&vault, &collection) != (before_name.clone(), "Collections edited".into()) {
            return Err(format!("Collection names {:?}", names(&vault, &collection)));
        }

        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        field(&window, "name")?.set_accessible_value("Dish");
        field(&window, "plural")?.set_accessible_value("");
        wait(20).await;
        click(&window, "SHL.RSB.220.201.DSK@save").await?;
        if names(&vault, &fx.type_id) != ("Dish".into(), "Dishs".into()) {
            return Err(format!("Dish names {:?}", names(&vault, &fx.type_id)));
        }
        Ok(())
    });
}
