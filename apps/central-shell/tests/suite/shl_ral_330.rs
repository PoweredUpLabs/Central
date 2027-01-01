//! Dewey: `SHL.RAL.330.101.DSK`, `SHL.RAL.330.201.DSK`, `SHL.RAL.330.202.DSK` — the
//! Templates panel in the editing type sidebar (#205). Cards list the type's
//! templates; plus adds one; the default pick waits for Save.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::{ObjectLayout, ObjectType, PropertyValue, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

/// A User type "Cookbook" with one object, "Soup", and, when asked, templates "Alpha"
/// (default) and "Beta" (body starts "Summary:").
struct Fixture {
    type_id: String,
    soup: String,
    alpha: String,
    beta: String,
}

fn fixture(vault: &VaultManager, templates: bool) -> Fixture {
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
    let (mut alpha, mut beta) = (String::new(), String::new());
    if templates {
        let body = |text: &str| BTreeMap::from([("body".into(), PropertyValue::Text(text.into()))]);
        alpha = vault
            .create_type_template(SPACE, "cookbook", "Alpha", body("Alpha body"), true)
            .expect("alpha")
            .id;
        beta = vault
            .create_type_template(
                SPACE,
                "cookbook",
                "Beta",
                body("Summary: soup\nSecond line"),
                false,
            )
            .expect("beta")
            .id;
    }
    Fixture {
        type_id: ty.id,
        soup,
        alpha,
        beta,
    }
}

/// Open an object in Zone 4 the way the app does, leaving the right sidebar alone.
fn show_object(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>, object_id: &str) {
    let mut vault = vault.lock().expect("vault");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    );
    bind_snapshot_to_slint(window, &snapshot);
}

fn open(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>, object_id: &str) {
    show_object(window, vault, object_id);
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

async fn click(window: &CentralShell, key: &str) -> Result<(), String> {
    let hits = visible(window, key);
    if hits.len() != 1 {
        return Err(format!("expected 1 visible {key}, found {}", hits.len()));
    }
    hits[0].single_click(PointerEventButton::Left).await;
    wait(60).await;
    Ok(())
}

fn value_of(window: &CentralShell, key: &str) -> Result<String, String> {
    match visible(window, key).as_slice() {
        [one] => Ok(one.accessible_value().unwrap_or_default().to_string()),
        other => Err(format!("expected 1 visible {key}, found {}", other.len())),
    }
}

/// The Templates panel's card list (`SHL.RAL.330.101`, value `cards:…;default:…`).
fn cards(window: &CentralShell) -> Result<String, String> {
    let hits: Vec<_> = visible(window, "SHL.RAL.330.101.DSK")
        .into_iter()
        .filter_map(|h| h.accessible_value())
        .map(|v| v.to_string())
        .filter(|v| v.starts_with("cards:"))
        .collect();
    match hits.as_slice() {
        [one] => Ok(one.clone()),
        other => Err(format!("expected 1 template list, found {}", other.len())),
    }
}

async fn edit_type_beside(window: &CentralShell) -> Result<(), String> {
    click(window, "SHL.RAL.270.001.DSK@edit-type").await?;
    let mode = value_of(window, "SHL.RAL.040.001.DSK")?;
    if mode != "mode:edit-type" {
        return Err(format!("frame {mode:?} after Edit type"));
    }
    Ok(())
}

fn active_id(window: &CentralShell) -> String {
    window
        .global::<central_shell::CentralUiBridge>()
        .get_active_object()
        .id
        .to_string()
}

fn run<F, Fut>(templates: bool, body: F)
where
    F: FnOnce(CentralShell, Arc<Mutex<VaultManager>>, Fixture) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let fx = fixture(&vault, templates);
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            wire_schema_ui(&window, vault.clone());
            // The app's open-object path, as the runtime wires it.
            {
                let (weak, vault) = (window.as_weak(), vault.clone());
                window
                    .global::<central_shell::CentralUiBridge>()
                    .on_open_object(move |id| {
                        if let Some(window) = weak.upgrade() {
                            show_object(&window, &vault, id.as_str());
                        }
                    });
            }
            window.show().map_err(|e| e.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1100.0));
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

/// Dewey: `SHL.RAL.330.101.DSK` — the type's templates as cards in title order, the
/// default named in the list's value, a card showing the start of its body; a click
/// opens the template while the editing type sidebar stays.
pub fn shl_ral_330_101_template_cards() {
    run(true, |window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        let want = format!("cards:{},{};default:{}", fx.alpha, fx.beta, fx.alpha);
        let got = cards(&window)?;
        if got != want {
            return Err(format!("cards {got:?}, want {want:?}"));
        }
        let beta_card = visible(&window, &format!("SHL.RAL.330.101.DSK@{}", fx.beta));
        let text = beta_card
            .first()
            .and_then(|h| h.accessible_description())
            .map(|d| d.to_string())
            .unwrap_or_default();
        if !text.starts_with("Beta") || !text.contains("Summary:") {
            return Err(format!("Beta card text {text:?}"));
        }
        click(&window, &format!("SHL.RAL.330.101.DSK@{}", fx.beta)).await?;
        if active_id(&window) != fx.beta {
            return Err(format!(
                "active object {} after opening Beta",
                active_id(&window)
            ));
        }
        let mode = value_of(&window, "SHL.RAL.040.001.DSK")?;
        if mode != "mode:edit-type" {
            return Err(format!("frame {mode:?} after opening a template"));
        }
        Ok(())
    });
}

/// Opening a template hides the full-screen Type Editor only; unsaved type draft picks stay.
pub fn shl_ral_330_101_type_draft_survives_opening_template() {
    run(true, |window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        click(&window, &format!("SHL.RAL.330.202.DSK@{}", fx.beta)).await?;
        let want_draft = format!("cards:{},{};default:{}", fx.alpha, fx.beta, fx.beta);
        if cards(&window)? != want_draft {
            return Err(format!("draft pick not shown {:?}", cards(&window)?));
        }
        click(&window, &format!("SHL.RAL.330.101.DSK@{}", fx.alpha)).await?;
        if active_id(&window) != fx.alpha {
            return Err("template did not open in Zone 4".into());
        }
        if cards(&window)? != want_draft {
            return Err(format!(
                "default-template draft lost after opening a template: {:?}",
                cards(&window)?
            ));
        }
        if value_of(&window, "SHL.RAL.040.001.DSK")? != "mode:edit-type" {
            return Err("editing type sidebar should stay open with its draft".into());
        }
        Ok(())
    });
}

/// Space settings must not cover the template editor after opening a template from it.
pub fn shl_ral_330_101_space_settings_hides_when_template_opens() {
    run(true, |window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        let schema = window.global::<central_shell::SchemaUiBridge>();
        schema.set_space_settings_open(true);
        schema.set_space_settings_page(SharedString::from("object_types"));
        schema.invoke_edit_type(fx.type_id.clone().into());
        schema.set_type_editor_open(true);
        wait(40).await;
        if !schema.get_space_settings_open() {
            return Err("space settings should start open for this scenario".into());
        }
        click(&window, &format!("SHL.RAL.330.101.DSK@{}", fx.beta)).await?;
        if schema.get_space_settings_open() {
            return Err("space settings stayed open after opening a template".into());
        }
        if active_id(&window) != fx.beta {
            return Err(format!(
                "active object {} after opening template from space settings",
                active_id(&window)
            ));
        }
        Ok(())
    });
}

/// Dewey: `SHL.RAL.330.201.DSK` — plus adds "New Cookbook", opens it and makes it the
/// default when the type had no template; a second plus adds one that is not.
pub fn shl_ral_330_201_add_template() {
    run(false, |window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        if cards(&window)? != "cards:;default:" {
            return Err(format!("empty panel {:?}", cards(&window)?));
        }
        click(&window, "SHL.RAL.330.201.DSK@add").await?;
        let templates = vault
            .lock()
            .unwrap()
            .list_type_templates(SPACE, "cookbook", &db_core::QueryCapability::owner())
            .map_err(|e| e.to_string())?;
        let first = match templates.as_slice() {
            [one] if one.title() == "New Cookbook" => one.id.clone(),
            other => return Err(format!("{} templates after plus", other.len())),
        };
        let want = format!("cards:{first};default:{first}");
        if cards(&window)? != want {
            return Err(format!("cards {:?}, want {want:?}", cards(&window)?));
        }
        if active_id(&window) != first {
            return Err("plus did not open the new template".into());
        }
        if value_of(&window, "SHL.RAL.040.001.DSK")? != "mode:edit-type" {
            return Err("editing type sidebar closed after plus".into());
        }
        click(&window, "SHL.RAL.330.201.DSK@add").await?;
        let got = cards(&window)?;
        if got.matches(',').count() != 1 || !got.ends_with(&format!(";default:{first}")) {
            return Err(format!("second plus {got:?}"));
        }
        let default = vault
            .lock()
            .unwrap()
            .default_template_id(SPACE, "cookbook")
            .map_err(|e| e.to_string())?;
        if default.as_deref() != Some(first.as_str()) {
            return Err(format!("default {default:?} after second plus"));
        }
        let _ = fx.type_id;
        Ok(())
    });
}

/// Dewey: `SHL.RAL.330.202.DSK` — the default pick waits for Save: Cancel keeps the
/// old default; Save sets it, and a new object of the type starts from it.
pub fn shl_ral_330_202_set_default_template() {
    run(true, |window, vault, fx| async move {
        open(&window, &vault, &fx.soup);
        wait(40).await;
        edit_type_beside(&window).await?;
        click(&window, &format!("SHL.RAL.330.202.DSK@{}", fx.beta)).await?;
        if !cards(&window)?.ends_with(&format!(";default:{}", fx.beta)) {
            return Err(format!("pick not shown {:?}", cards(&window)?));
        }
        let stored = |vault: &Arc<Mutex<VaultManager>>| {
            vault
                .lock()
                .unwrap()
                .default_template_id(SPACE, "cookbook")
                .unwrap()
        };
        if stored(&vault).as_deref() != Some(fx.alpha.as_str()) {
            return Err("default changed before Save".into());
        }
        click(&window, "SHL.RAL.250.207.DSK@cancel").await?;
        if stored(&vault).as_deref() != Some(fx.alpha.as_str()) {
            return Err("Cancel kept the new default".into());
        }

        edit_type_beside(&window).await?;
        if !cards(&window)?.ends_with(&format!(";default:{}", fx.alpha)) {
            return Err(format!("reopened with {:?}", cards(&window)?));
        }
        click(&window, &format!("SHL.RAL.330.202.DSK@{}", fx.beta)).await?;
        click(&window, "SHL.RAL.250.207.DSK@save").await?;
        let default = stored(&vault);
        if default.as_deref() != Some(fx.beta.as_str()) {
            return Err(format!("default {default:?} after Save"));
        }
        let guard = vault.lock().unwrap();
        let made = guard
            .create_object_from_type_template(SPACE, &fx.beta, Some("Stew"))
            .map_err(|e| e.to_string())?;
        let body = made
            .public_properties
            .get("body")
            .and_then(PropertyValue::as_text)
            .unwrap_or_default()
            .to_string();
        if !body.starts_with("Summary:") {
            return Err(format!("new object body {body:?}"));
        }
        let stamp = guard.template_stamp(&made.id).map_err(|e| e.to_string())?;
        if stamp.template_id != fx.beta {
            return Err(format!("stamp {}", stamp.template_id));
        }
        Ok(())
    });
}
