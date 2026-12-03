//! Dewey: `CVS.QRY.250.202.DSK`
//! A saved view stores shared filters, sorts, and columns.
//! Device-only display choices stay on the device.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{click_label, label, show_sprint17, SPACE};
use db_core::{
    DeviceDisplay, FilterOperator, FilterPredicate, PropertyValue, SortOrder, SortRule,
    VaultManager,
};

/// Dewey: `CVS.QRY.250.202.DSK`
pub fn cvs_qry_250_202_saved_view_stores_shared_fields_device_choices_stay_local() {
    let dir = tempfile::tempdir().expect("vault dir");
    let path = dir.path().to_path_buf();
    let vault = VaultManager::init_or_load(&path).expect("vault");
    let filters = vec![FilterPredicate {
        property_key: "status".to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Select("Done".to_string()),
    }];
    let sorts = vec![SortRule {
        property_key: "title".to_string(),
        order: SortOrder::Asc,
    }];
    let columns = vec!["name".to_string(), "status".to_string()];
    let record = vault
        .save_shared_view(SPACE, None, "Done tasks", &filters, &sorts, &columns)
        .expect("save");
    let mut device = DeviceDisplay::on_device_default();
    device.show_icons = false;
    vault
        .set_device_display(&record.view_id, &device)
        .expect("device");

    let stored = vault
        .get_object(&record.view_id)
        .expect("view")
        .expect("some");
    let blob = format!("{:?}", stored.public_properties);
    assert!(blob.contains("status"));
    assert!(blob.contains("name"));
    assert!(!blob.contains("density"));
    assert!(!blob.contains("show_icons"));
    assert!(!blob.contains("comfortable"));
    assert!(!stored.private_properties.contains_key("density"));
    let loaded = vault.read_shared_view(&record.view_id).expect("read");
    assert_eq!(loaded.filters, filters);
    assert_eq!(loaded.sorts, sorts);
    assert_eq!(loaded.columns, columns);
    assert!(!loaded.filters.is_empty());

    let view_id = record.view_id.clone();
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    let record_ui = record.clone();
    let device_ui = device.clone();
    common::with_shell(move |window| async move {
        show_sprint17(&window);
        central_shell::publish_saved(&window, &record_ui, &device_ui);
        central_shell::wire_saved_view(&window, vault_ui.clone());
        let control = label(&window, "CVS.QRY.250.202.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("filters:status=Done|sorts:title:asc|columns:name,status|device:comfortable,icons:0")
        );
        assert!(control[0].size().height > 20.0);
        click_label(&window, "CVS.QRY.250.202.DSK").await;
        let control = label(&window, "CVS.QRY.250.202.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("filters:status=Done|sorts:title:asc|columns:name,status|device:compact,icons:0")
        );
        let vault = vault_ui.borrow();
        let after = vault.device_display(&record_ui.view_id).expect("device");
        assert_eq!(after.density, "compact");
        assert!(!after.show_icons);
        let shared = vault.read_shared_view(&record_ui.view_id).expect("shared");
        assert_eq!(shared.filters, record_ui.filters);
        assert_eq!(shared.sorts, record_ui.sorts);
        assert_eq!(shared.columns, record_ui.columns);
        let doc = vault
            .get_object(&record_ui.view_id)
            .expect("doc")
            .expect("some");
        let blob = format!("{:?}", doc.public_properties);
        assert!(!blob.contains("compact"));
        assert!(!blob.contains("density"));
        assert!(!blob.contains("show_icons"));
    });

    let vault = match Rc::try_unwrap(vault) {
        Ok(cell) => cell.into_inner(),
        Err(still_held) => {
            panic!(
                "saved-view UI still holds the vault (strong={})",
                Rc::strong_count(&still_held)
            );
        }
    };
    drop(vault);
    let reloaded = VaultManager::init_or_load(&path).expect("reload");
    let device = reloaded.device_display(&view_id).expect("device");
    assert_eq!(device.density, "compact");
    assert!(!device.show_icons);
    let shared = reloaded.read_shared_view(&view_id).expect("shared");
    assert_eq!(shared.filters[0].property_key, "status");
    assert_eq!(shared.columns, columns);
    let doc = reloaded.get_object(&view_id).expect("doc").expect("some");
    assert!(!doc.public_properties.contains_key("density"));
    assert!(!doc.private_properties.contains_key("show_icons"));
}
