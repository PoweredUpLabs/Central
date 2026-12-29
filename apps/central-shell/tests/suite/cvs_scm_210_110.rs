//! Dewey: `CVS.SCM.210.110.DSK` — Object types page in space settings.
//! User types list first, System types after them; opening a User type gives
//! the editable sidebar with the layout preview, a System type a locked one.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{HeaderPosition, PropertiesViewMode, VaultManager};
use i_slint_backend_testing::ElementHandle;
use schema_ui::{drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle; // SchemaUiBridge global

/// Visible rows for a Dewey label, as (accessible value, handle).
pub fn visible_rows(
    window: &central_shell::CentralShell,
    label: &str,
) -> Vec<(String, ElementHandle)> {
    ElementHandle::find_by_accessible_label(window, label)
        .filter(|h| h.size().height > 0.5)
        .map(|h| (h.accessible_value().unwrap_or_default().to_string(), h))
        .collect()
}

/// "id|tier" for each row the page lists, in model order.
pub fn model_values(model: &slint::ModelRc<central_shell::UiContentModelRow>) -> Vec<String> {
    use slint::Model;
    (0..model.row_count())
        .filter_map(|i| model.row_data(i))
        .filter(|r| !r.binned)
        .map(|r| format!("{}|{}", r.id, r.tier))
        .collect()
}

/// The top row on screen is a User item.
pub fn first_visible_is_user(
    window: &central_shell::CentralShell,
    label: &str,
) -> Result<(), String> {
    match visible_rows(window, label).first() {
        Some((v, _)) if v.ends_with("|user") => Ok(()),
        other => Err(format!(
            "first row {:?} is not a User item",
            other.map(|(v, _)| v)
        )),
    }
}

/// Rows must be all User first, then all System, with at least one of each.
pub fn check_user_first(values: &[String]) -> Result<(), String> {
    let tiers: Vec<&str> = values
        .iter()
        .map(|v| v.rsplit('|').next().unwrap_or(""))
        .collect();
    let first_system = tiers.iter().position(|t| *t == "system");
    match first_system {
        None => Err(format!("no System rows in {tiers:?}")),
        Some(0) => Err(format!("no User rows before System in {tiers:?}")),
        Some(i) if tiers[i..].iter().any(|t| *t != "system") => {
            Err(format!("User row after System in {tiers:?}"))
        }
        Some(_) => Ok(()),
    }
}

pub fn cvs_scm_210_110_object_types_user_first_system_locked() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let deal = vault_mgr
        .create_type_object(SPACE, "deal", "Deal", "Deals", db_core::ObjectLayout::Basic)
        .expect("type");
    let vault = Arc::new(Mutex::new(vault_mgr));
    let check = vault.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_space_settings_open(true);
        bridge.set_space_settings_page("object_types".into());
        bridge.invoke_refresh_content_model();
        wait_ms(Duration::from_millis(120)).await;

        let values = model_values(&bridge.get_content_types());
        check_user_first(&values)?;
        first_visible_is_user(&window, "CVS.SCM.210.110.DSK")?;
        let rows = visible_rows(&window, "CVS.SCM.210.110.DSK");

        // Open the User type: editable sidebar.
        let (_, deal_row) = rows
            .iter()
            .find(|(v, _)| v.starts_with(&format!("{}|", deal.id)))
            .ok_or("Deal row missing")?;
        deal_row
            .single_click(slint::platform::PointerEventButton::Left)
            .await;
        wait_ms(Duration::from_millis(80)).await;
        if !bridge.get_type_editor_open() || bridge.get_type_edit_locked() {
            return Err("Deal should open an editable type sidebar".into());
        }
        bridge.invoke_type_edit_set_layout("profile".into(), "right".into(), "list".into(), true);
        wait_ms(Duration::from_millis(40)).await;
        let saved = check
            .lock()
            .unwrap()
            .type_layout_settings(&deal.id)
            .map_err(|e| e.to_string())?;
        if saved.header_position != HeaderPosition::Right
            || saved.properties_view != PropertiesViewMode::List
            || !saved.full_width
        {
            return Err(format!("layout not saved: {saved:?}"));
        }
        if bridge.get_type_edit_header_position() != "right"
            || bridge.get_type_edit_properties_view() != "list"
        {
            return Err("preview did not follow the new settings".into());
        }

        // Icon picker saves on a User type (SHL.RAL.310.202.DSK).
        bridge.invoke_type_edit_set_icon("star".into());
        wait_ms(Duration::from_millis(40)).await;
        if bridge.get_type_edit_icon() != "star" {
            return Err(format!(
                "icon did not update: {}",
                bridge.get_type_edit_icon()
            ));
        }

        // Delete on a User type opens the Keep / Bin objects dialog (SHL.RAL.250.208.DSK).
        if visible_rows(&window, "SHL.RAL.250.208.DSK").is_empty() {
            return Err("User type should show Delete type button".into());
        }
        bridge.invoke_type_edit_delete();
        wait_ms(Duration::from_millis(40)).await;
        if !bridge.get_type_delete_open() {
            return Err("Delete type should open Keep / Bin objects dialog".into());
        }
        bridge.invoke_type_delete_cancel();
        wait_ms(Duration::from_millis(20)).await;

        // A System type opens locked and has no Delete button.
        bridge.set_type_editor_open(false);
        let system_id = values
            .iter()
            .find(|v| v.ends_with("|system"))
            .and_then(|v| v.split('|').next())
            .ok_or("no System row")?
            .to_string();
        bridge.invoke_edit_type(system_id.into());
        wait_ms(Duration::from_millis(80)).await;
        if !bridge.get_type_editor_open() || !bridge.get_type_edit_locked() {
            return Err("System type should open a locked sidebar".into());
        }
        if !visible_rows(&window, "SHL.RAL.250.208.DSK").is_empty() {
            return Err("System type must not show Delete type button".into());
        }

        // New type opens the edit-type sidebar directly with no featured Status/Priority.
        bridge.set_type_editor_open(false);
        bridge.set_property_dialog_name("Cookbook".into());
        bridge.invoke_new_type();
        wait_ms(Duration::from_millis(80)).await;
        if !bridge.get_type_editor_open() || bridge.get_type_edit_name() != "Cookbook" {
            return Err("New type should open the edit-type sidebar for Cookbook".into());
        }
        let recipe_id = bridge.get_type_edit_id().to_string();
        {
            let v = check.lock().unwrap();
            let doc = v
                .get_object(&recipe_id)
                .map_err(|e| e.to_string())?
                .ok_or("recipe missing")?;
            let featured = db_core::model::type_featured_properties(&doc);
            if !featured.is_empty() {
                return Err(format!(
                    "new type should not feature status/priority: {featured:?}"
                ));
            }
        }

        // Second Space lists its own types, not the first Space's.
        let second_space_id = {
            let v = check.lock().unwrap();
            let sp = v.create_space("Studio", false).map_err(|e| e.to_string())?;
            v.create_type_object(
                &sp.space_id,
                "client",
                "Client",
                "Clients",
                db_core::ObjectLayout::Basic,
            )
            .map_err(|e| e.to_string())?;
            sp.space_id
        };
        bridge.set_type_editor_open(false);
        bridge.set_space_id(second_space_id.clone().into());
        bridge.invoke_refresh_content_model();
        wait_ms(Duration::from_millis(60)).await;
        let second_values = model_values(&bridge.get_content_types());
        if !second_values
            .iter()
            .any(|v| v.contains(&format!("{second_space_id}-type-client")))
        {
            return Err(format!("second space missing Client: {second_values:?}"));
        }
        if second_values.iter().any(|v| v.contains("-type-deal|")) {
            return Err(format!(
                "second space leaked first space type Deal: {second_values:?}"
            ));
        }
        Ok(())
    });
}
