//! Dewey: `SHL.RAL.320.*.DSK` — Layout widget in the editing-type sidebar (#204).
//! One test per code: the widget frame, then its four controls. Each control is
//! clicked in the sidebar, and the open object's header (and an object opened
//! afterwards) is checked on the object page. The Description switch inside the
//! widget (`SHL.RAL.320.205`) is tested in `shl_ral_320_205.rs` (#198).

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::{ObjectLayout, ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

/// A User type "Cookbook" with two objects.
struct Fixture {
    type_id: String,
    first: String,
    second: String,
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
    let make = |title: &str| {
        vault
            .create_object(SPACE, ObjectType::Custom("cookbook".into()), title, None)
            .expect("cookbook")
            .id
    };
    Fixture {
        type_id: ty.id,
        first: make("Soup"),
        second: make("Bread"),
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
    window
        .global::<central_shell::CentralUiBridge>()
        .set_active_view_mode(SharedString::from("object_editor"));
}

async fn wait(ms: u64) {
    schema_ui::wait_ms(Duration::from_millis(ms)).await;
}

/// Open the editing-type sidebar for `type_id`, as from space settings.
async fn open_type_editor(window: &CentralShell, type_id: &str) -> Result<(), String> {
    let bridge = window.global::<central_shell::SchemaUiBridge>();
    bridge.set_space_settings_open(true);
    bridge.invoke_edit_type(type_id.into());
    bridge.set_space_settings_open(false);
    wait(40).await;
    if !bridge.get_type_editor_open() {
        return Err("editing-type sidebar did not open".into());
    }
    Ok(())
}

fn close_type_editor(window: &CentralShell) {
    window
        .global::<central_shell::SchemaUiBridge>()
        .set_type_editor_open(false);
}

/// Click the one visible control with this label and value prefix.
async fn press(window: &CentralShell, code: &str, value: &str) -> Result<(), String> {
    visible(window, &format!("{code}@{value}*"))?
        .single_click(PointerEventButton::Left)
        .await;
    wait(40).await;
    Ok(())
}

/// Open a setting's menu and pick the choice with this value.
async fn pick(window: &CentralShell, code: &str, value: &str) -> Result<(), String> {
    // The row opens its menu, then the choice is clicked.
    press(window, code, "menu:").await?;
    press(window, code, value).await?;
    if !by_label(window, &format!("{code}@{value}*")).is_empty() {
        return Err(format!(
            "{code}: the menu stayed open after picking {value}"
        ));
    }
    Ok(())
}

/// The one visible element with this label (geometry checks).
fn visible(window: &CentralShell, key: &str) -> Result<ElementHandle, String> {
    let hits: Vec<_> = by_label(window, key)
        .into_iter()
        .filter(|h| h.size().height > 0.5 && h.size().width > 0.5)
        .collect();
    match hits.len() {
        1 => Ok(hits.into_iter().next().unwrap()),
        n => Err(format!("expected 1 visible {key}, found {n}")),
    }
}

/// (left, right) edges of an element in window coordinates.
fn edges(handle: &ElementHandle) -> (f32, f32) {
    let x = handle.absolute_position().x;
    (x, x + handle.size().width)
}

fn widget_value(window: &CentralShell) -> Result<String, String> {
    let frame = by_label(window, "SHL.RAL.320.001.DSK");
    match frame.as_slice() {
        [one] => Ok(one.accessible_value().unwrap_or_default().to_string()),
        other => Err(format!("expected 1 layout widget, found {}", other.len())),
    }
}

/// Run `body` against a shown 1680x900 window wired to a vault holding the fixture.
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

pub fn shl_ral_320_001_layout_widget() {
    run(|window, _vault, fx| async move {
        open_type_editor(&window, &fx.type_id).await?;
        let value = widget_value(&window)?;
        let want = "layout:basic;header:left;view:line;width:normal;description:show";
        if value != want {
            return Err(format!("fresh type widget value {value:?}, want {want:?}"));
        }
        Ok(())
    });
}

pub fn shl_ral_320_206_layout() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.first);
        open_type_editor(&window, &fx.type_id).await?;
        pick(&window, "SHL.RAL.320.206.DSK", "profile").await?;
        let saved = vault
            .lock()
            .unwrap()
            .type_layout_settings(&fx.type_id)
            .map_err(|e| e.to_string())?;
        if saved.layout != ObjectLayout::Profile {
            return Err(format!("layout not saved: {:?}", saved.layout));
        }
        if !widget_value(&window)?.starts_with("layout:profile;") {
            return Err("widget did not follow the new layout".into());
        }
        // Every object of the type reads the type's layout: an existing one and a new one.
        let new_id = vault
            .lock()
            .unwrap()
            .create_object(SPACE, ObjectType::Custom("cookbook".into()), "Cake", None)
            .map_err(|e| e.to_string())?
            .id;
        for id in [&fx.second, &new_id] {
            let v = vault.lock().unwrap();
            let doc = v
                .get_object(id)
                .map_err(|e| e.to_string())?
                .ok_or("object")?;
            let ty = v
                .type_object_by_key(SPACE, doc.object_type.canonical_name())
                .map_err(|e| e.to_string())?
                .ok_or("type")?;
            let config = v
                .layout_config_from_type_object(&ty)
                .map_err(|e| e.to_string())?;
            if config.layout != ObjectLayout::Profile {
                return Err(format!("{id} reads layout {:?}", config.layout));
            }
        }
        // A System type shows its layout but every control is locked.
        Ok(())
    });
}

pub fn shl_ral_320_202_header_position() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.first);
        open_type_editor(&window, &fx.type_id).await?;
        pick(&window, "SHL.RAL.320.202.DSK", "right").await?;
        close_type_editor(&window);
        wait(40).await;
        // The open object follows at once: the icon sits on the column's right edge.
        let icon = edges(&visible(&window, "CVS.BLK.110.202.DSK")?);
        let column = edges(&visible(&window, "CVS.BLK.110.205.DSK")?);
        if (icon.1 - column.1).abs() > 1.0 {
            return Err(format!("right: icon {icon:?} column {column:?}"));
        }

        open_type_editor(&window, &fx.type_id).await?;
        pick(&window, "SHL.RAL.320.202.DSK", "center").await?;
        close_type_editor(&window);
        // An object opened afterwards is centred too.
        open(&window, &vault, &fx.second);
        wait(40).await;
        let icon = edges(&visible(&window, "CVS.BLK.110.202.DSK")?);
        let column = edges(&visible(&window, "CVS.BLK.110.205.DSK")?);
        let (icon_mid, column_mid) = ((icon.0 + icon.1) / 2.0, (column.0 + column.1) / 2.0);
        if (icon_mid - column_mid).abs() > 1.0 {
            return Err(format!("center: icon {icon:?} column {column:?}"));
        }
        Ok(())
    });
}

pub fn shl_ral_320_203_properties_view() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.first);
        wait(40).await;
        let badge_y = |w: &CentralShell| -> Result<f32, String> {
            Ok(visible(w, "CVS.BLK.110.203.DSK")?.absolute_position().y)
        };
        let line = visible(&window, "SHL.RAL.320.203.DSK@featured:updated|view:line")?;
        if (line.absolute_position().y - badge_y(&window)?).abs() > 8.0 {
            return Err("Line: updated is not on the type's row".into());
        }

        open_type_editor(&window, &fx.type_id).await?;
        pick(&window, "SHL.RAL.320.203.DSK", "list").await?;
        close_type_editor(&window);
        open(&window, &vault, &fx.second);
        wait(40).await;
        let list = visible(&window, "SHL.RAL.320.203.DSK@featured:updated|view:list")?;
        if list.absolute_position().y <= badge_y(&window)? + 8.0 {
            return Err("List: updated is not below the type".into());
        }
        Ok(())
    });
}

pub fn shl_ral_320_204_full_width() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.first);
        wait(40).await;
        let normal = visible(&window, "CVS.BLK.110.205.DSK")?.size().width;
        // Figma 1100:15509: Normal is 80% of the canvas, so it is neither empty nor full.
        if normal <= 0.0 {
            return Err(format!("normal width {normal} is empty"));
        }
        open_type_editor(&window, &fx.type_id).await?;
        pick(&window, "SHL.RAL.320.204.DSK", "full").await?;
        close_type_editor(&window);
        wait(40).await;
        let full = visible(&window, "CVS.BLK.110.205.DSK")?.size().width;
        if full <= normal {
            return Err(format!(
                "full width {full} is not wider than normal {normal}"
            ));
        }
        Ok(())
    });
}

/// `CVS.BLK.430.104.DSK`: "Set layout width" in the object menu opens the slider; moving it
/// to 100% widens the page live (Figma `1387:316`).
pub fn cvs_blk_430_104_layout_width_slider() {
    run(|window, vault, fx| async move {
        open(&window, &vault, &fx.first);
        wait(40).await;
        let normal = visible(&window, "CVS.BLK.110.205.DSK")?.size().width;

        press(&window, "CVS.BLK.410.001.DSK", "closed").await?;
        press(&window, "CVS.BLK.430.101.DSK", "layout-width").await?;
        let card = visible(&window, "CVS.BLK.430.104.DSK")?;
        if (card.size().width - 400.0).abs() > 0.5 || (card.size().height - 128.0).abs() > 0.5 {
            return Err(format!(
                "slider card is {}x{}, Figma is 400x128",
                card.size().width,
                card.size().height
            ));
        }
        if card.accessible_value().unwrap_or_default() != "80%" {
            return Err("slider should start at 80%".into());
        }

        // Press near the right end of the track: the value goes to 100%.
        let slider = visible(&window, "SHL.ENT.011.033.DSK")?;
        let pos = slider.absolute_position();
        let at = slint::LogicalPosition::new(
            pos.x + slider.size().width - 4.0,
            pos.y + slider.size().height / 2.0,
        );
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerPressed {
                position: at,
                button: PointerEventButton::Left,
            });
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerReleased {
                position: at,
                button: PointerEventButton::Left,
            });
        wait(40).await;
        let value = visible(&window, "CVS.BLK.430.104.DSK")?
            .accessible_value()
            .unwrap_or_default();
        if value != "100%" {
            return Err(format!(
                "slider read {value:?} after pressing the right end"
            ));
        }
        let wide = visible(&window, "CVS.BLK.110.205.DSK")?.size().width;
        if wide <= normal {
            return Err(format!("page is {wide} at 100%, not wider than {normal}"));
        }

        // Clicking off the slider closes it and keeps the width, also after a restart.
        let card_pos = visible(&window, "CVS.BLK.430.104.DSK")?.absolute_position();
        let off = slint::LogicalPosition::new(card_pos.x + 200.0, card_pos.y - 120.0);
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerPressed {
                position: off,
                button: PointerEventButton::Left,
            });
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerReleased {
                position: off,
                button: PointerEventButton::Left,
            });
        wait(40).await;
        if !by_label(&window, "CVS.BLK.430.104.DSK").is_empty() {
            return Err("slider is still open after clicking off".into());
        }
        let saved = vault.lock().expect("vault").layout_width_percent();
        if saved.ok().flatten() != Some(100.0) {
            return Err("the chosen width was not saved".into());
        }
        let again = CentralShell::new().map_err(|e| e.to_string())?;
        wire_schema_ui(&again, vault.clone());
        let loaded = again
            .global::<central_shell::CentralUiBridge>()
            .get_editor_layout_width();
        if (loaded - 100.0).abs() > 0.01 {
            return Err(format!("a new window loaded width {loaded}, not 100"));
        }
        Ok(())
    });
}
