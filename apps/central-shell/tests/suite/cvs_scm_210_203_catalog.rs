//! Dewey: `CVS.SCM.210.203.DSK` and `CVS.SCM.230.101.DSK` — the Object type and Property
//! catalogs list every type or property A to Z, add one with a click or from the keyboard,
//! and close with Escape.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{CentralShell, SchemaUiBridge};
use db_core::{PropertyFormat, VaultManager};
use schema_ui::{accessible_value, dewey_select, drive_schema_ui, wait_ms, SPACE};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

const ROW: &str = "CVS.SCM.310.102.DSK";
const STRIP: &str = "SHL.ENT.011.144.DSK";
const PAGE: &str = "CVS.SCM.210.203.DSK";

async fn press(window: &CentralShell, text: impl Into<SharedString>) {
    let text = text.into();
    let events = window.window();
    events.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    events.dispatch_event(WindowEvent::KeyReleased { text });
    wait_ms(Duration::from_millis(30)).await;
}

fn row(
    window: &CentralShell,
    value: &str,
) -> Result<i_slint_backend_testing::ElementHandle, String> {
    dewey_select(window, &format!("{ROW}@{value}"))
        .into_iter()
        .next()
        .ok_or_else(|| {
            let shown: Vec<_> = dewey_select(window, ROW)
                .iter()
                .map(|row| row.accessible_value().unwrap_or_default().to_string())
                .collect();
            format!("no row {value:?} in {shown:?}")
        })
}

fn selected(window: &CentralShell) -> String {
    dewey_select(window, ROW)
        .iter()
        .find(|row| row.accessible_item_selected() == Some(true))
        .and_then(|row| row.accessible_value())
        .unwrap_or_default()
        .to_string()
}

async fn open(window: &CentralShell) {
    let bridge = window.global::<SchemaUiBridge>();
    // The hidden test probe shares the page's code.
    bridge.set_harness_probes(false);
    bridge.invoke_open_content_model();
    wait_ms(Duration::from_millis(60)).await;
}

fn vault() -> (tempfile::TempDir, Arc<Mutex<VaultManager>>) {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, Arc::new(Mutex::new(vault)))
}

fn has_type(vault: &Arc<Mutex<VaultManager>>, key: &str) -> bool {
    vault
        .lock()
        .expect("vault")
        .list_type_library(SPACE, false)
        .expect("types")
        .iter()
        .any(|row| row.type_key == key && !row.hidden)
}

pub fn cvs_scm_210_203_catalog_adds_and_opens_with_the_mouse() {
    let (_dir, vault) = vault();
    let after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        open(&window).await;
        let bridge = window.global::<SchemaUiBridge>();
        if bridge.get_space_settings_open() {
            return Err("the settings window opened too".into());
        }
        let page = accessible_value(&window, PAGE)?;
        if !page.starts_with("types|") {
            return Err(format!("page says {page:?}"));
        }

        // Add sits in the last 72px of the row.
        let account = row(&window, "Account|Finance|add")?;
        let (at, size) = (account.absolute_position(), account.size());
        let position =
            slint::LogicalPosition::new(at.x + size.width - 36.0, at.y + size.height / 2.0);
        let button = PointerEventButton::Left;
        window
            .window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        window
            .window()
            .dispatch_event(WindowEvent::PointerPressed { position, button });
        window
            .window()
            .dispatch_event(WindowEvent::PointerReleased { position, button });
        wait_ms(Duration::from_millis(60)).await;
        row(&window, "Account|Finance|added")?;
        if bridge.get_type_editor_open() {
            return Err("Add opened the editor".into());
        }

        // A click on an added row opens the type.
        let account = row(&window, "Account|Finance|added")?;
        account.single_click(button).await;
        wait_ms(Duration::from_millis(60)).await;
        if !bridge.get_type_editor_open() || bridge.get_type_edit_name() != "Account" {
            return Err(format!("editor shows {:?}", bridge.get_type_edit_name()));
        }
        // Escape goes back to the catalog.
        press(&window, Key::Escape).await;
        if bridge.get_type_editor_open() || bridge.get_catalog_open() != "types" {
            return Err("Escape did not go back to the catalog".into());
        }
        Ok(())
    });
    assert!(has_type(&after, "account"));
}

pub fn cvs_scm_210_203_catalog_works_from_the_keyboard() {
    let (_dir, vault) = vault();
    let after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        open(&window).await;
        press(&window, Key::DownArrow).await;
        if !selected(&window).starts_with("Account|") {
            return Err(format!("Down first selects {:?}", selected(&window)));
        }
        press(&window, Key::DownArrow).await;
        if !selected(&window).starts_with("Affiliate link|") {
            return Err(format!("Down then selects {:?}", selected(&window)));
        }
        press(&window, "i").await;
        let on_i = selected(&window);
        if !on_i.starts_with('I') || accessible_value(&window, STRIP)? != "I" {
            return Err(format!("typing i selects {on_i:?}"));
        }
        while !selected(&window).starts_with("Invoice|") {
            if !selected(&window).starts_with('I') {
                return Err("Invoice is missing under I".into());
            }
            press(&window, Key::DownArrow).await;
        }
        press(&window, Key::Return).await;
        if selected(&window) != "Invoice|Finance|added" {
            return Err(format!("Enter left {:?}", selected(&window)));
        }
        press(&window, Key::End).await;
        let last = selected(&window);
        press(&window, Key::DownArrow).await;
        if selected(&window) != last || !last.starts_with('W') {
            return Err(format!(
                "End selects {last:?}, then {:?}",
                selected(&window)
            ));
        }
        press(&window, Key::Escape).await;
        if !window
            .global::<SchemaUiBridge>()
            .get_catalog_open()
            .is_empty()
        {
            return Err("Escape left the catalog open".into());
        }
        Ok(())
    });
    assert!(has_type(&after, "invoice"));
}

pub fn cvs_scm_230_101_property_catalog_adds_and_opens() {
    let (_dir, vault) = vault();
    let after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        open(&window).await;
        let bridge = window.global::<SchemaUiBridge>();
        bridge.invoke_open_property_catalog();
        wait_ms(Duration::from_millis(60)).await;
        let page = accessible_value(&window, "CVS.SCM.230.101.DSK")?;
        if !page.starts_with("properties|") {
            return Err(format!("page says {page:?}"));
        }
        if !dewey_select(&window, PAGE).is_empty() {
            return Err("the Object type catalog is still there".into());
        }

        // System properties are in every space.
        row(&window, "Access|Select|added")?;
        let address = row(&window, "Answer|Text|add")?;
        let (at, size) = (address.absolute_position(), address.size());
        let position =
            slint::LogicalPosition::new(at.x + size.width - 36.0, at.y + size.height / 2.0);
        let button = PointerEventButton::Left;
        window
            .window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        window
            .window()
            .dispatch_event(WindowEvent::PointerPressed { position, button });
        window
            .window()
            .dispatch_event(WindowEvent::PointerReleased { position, button });
        wait_ms(Duration::from_millis(60)).await;
        row(&window, "Answer|Text|added")?;
        if bridge.get_property_editor_open() {
            return Err("Add opened the editor".into());
        }

        // From the keyboard: b jumps to B, Enter adds. (Birthday is a default property
        // every vault already has, so the test adds Billing date.)
        press(&window, "b").await;
        while !selected(&window).starts_with("Billing date|") {
            if !selected(&window).starts_with('B') {
                return Err("Billing date is missing under B".into());
            }
            press(&window, Key::DownArrow).await;
        }
        press(&window, Key::Return).await;
        if selected(&window) != "Billing date|Date|added" {
            return Err(format!("Enter left {:?}", selected(&window)));
        }
        press(&window, Key::Home).await;

        // A click on an added row opens the property.
        row(&window, "Answer|Text|added")?
            .single_click(button)
            .await;
        wait_ms(Duration::from_millis(60)).await;
        if !bridge.get_property_editor_open() || bridge.get_property_edit_name() != "Answer" {
            return Err(format!(
                "editor shows {:?}",
                bridge.get_property_edit_name()
            ));
        }
        // Escape closes the panel first, then the catalog.
        press(&window, Key::Escape).await;
        if bridge.get_property_editor_open() || bridge.get_catalog_open() != "properties" {
            return Err("Escape did not go back to the catalog".into());
        }
        press(&window, Key::Escape).await;
        if !bridge.get_catalog_open().is_empty() {
            return Err("Escape left the catalog open".into());
        }
        Ok(())
    });
    let vault = after.lock().expect("vault");
    for (key, format) in [
        ("address", PropertyFormat::Text),
        ("birthday", PropertyFormat::Date),
    ] {
        let property = vault
            .library_property(SPACE, key)
            .expect("read")
            .expect(key);
        assert_eq!(property.format, format, "{key}");
    }
}

pub fn shl_ent_011_144_strip_jumps_to_a_letter() {
    let (_dir, vault) = vault();
    drive_schema_ui(vault, |window| async move {
        open(&window).await;
        let strip = schema_ui::find_label(&window, STRIP)?;
        let (at, size) = (strip.absolute_position(), strip.size());
        // The middle of the 14th letter, N.
        let position = slint::LogicalPosition::new(
            at.x + size.width / 2.0,
            at.y + 8.0 + 13.0 * (size.height - 16.0) / 25.0,
        );
        let button = PointerEventButton::Left;
        window
            .window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        window
            .window()
            .dispatch_event(WindowEvent::PointerPressed { position, button });
        window
            .window()
            .dispatch_event(WindowEvent::PointerReleased { position, button });
        wait_ms(Duration::from_millis(60)).await;
        if accessible_value(&window, STRIP)? != "N" {
            return Err(format!(
                "strip shows {:?}",
                accessible_value(&window, STRIP)?
            ));
        }
        row(&window, "Network|Home lab|add")?;
        if dewey_select(&window, &format!("{ROW}@Account*")).len() != 0 {
            return Err("the list did not move".into());
        }
        Ok(())
    });
}
