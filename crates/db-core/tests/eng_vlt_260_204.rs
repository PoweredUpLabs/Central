//! Dewey: `ENG.VLT.260.204.COR` — one portable reading-order document.

use db_core::{ObjectType, PropertyValue, VaultManager};

#[test]
fn eng_vlt_260_204_portable_reading_order_document() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Docs", true).unwrap();

    let page = vault
        .create_object(&space.space_id, ObjectType::Page, "Trip plan", None)
        .unwrap();
    vault
        .set_typed_property(
            &page.id,
            "body_markdown",
            PropertyValue::Text("## Packing\n\n- boots".into()),
            true,
        )
        .unwrap();
    vault
        .set_typed_property(
            &page.id,
            "status",
            PropertyValue::Text("draft".into()),
            true,
        )
        .unwrap();
    vault
        .set_typed_property(
            &page.id,
            "tables_json",
            PropertyValue::Text(
                r#"[{"name":"Gear","columns":["item","qty"],"rows":[["tent","1"]]}]"#.into(),
            ),
            true,
        )
        .unwrap();
    let view = vault
        .create_object(&space.space_id, ObjectType::View, "Gear board", None)
        .unwrap();
    vault
        .set_typed_property(
            &view.id,
            "layout",
            PropertyValue::Text("table".into()),
            true,
        )
        .unwrap();

    let document = vault.reading_order_via_local_api(&page.id).unwrap();
    assert_eq!(document.format, "central.reading-order/v1");
    assert!(document.markdown.contains("# Trip plan"));
    assert!(document.markdown.contains("**status**: draft"));
    assert!(document.property_names.iter().any(|n| n == "status"));
    assert_eq!(document.tables.len(), 1);
    assert_eq!(document.tables[0].name, "Gear");
    assert!(document.views.iter().any(|v| v.name == "Gear board"));

    let export_path = dir.path().join("trip.reading-order.json");
    vault
        .export_reading_order_document(&page.id, &export_path)
        .unwrap();
    assert!(export_path.is_file());

    let imported = vault
        .import_reading_order_document(&space.space_id, &export_path)
        .unwrap();
    assert_eq!(imported.title(), "Trip plan");
    assert_eq!(
        imported
            .public_properties
            .get("body_markdown")
            .and_then(PropertyValue::as_text),
        Some("## Packing\n\n- boots")
    );
    assert!(imported
        .public_properties
        .get("reading_order_markdown")
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .contains("**status**: draft"));
}
