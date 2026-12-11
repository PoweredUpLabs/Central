//! Dewey: `CVS.QRY.240.201.DSK` gallery layout migration and `CVS.QRY.240.102.DSK` thumbnail binding.

use db_core::model::view::ViewLayout;
use db_core::{
    schema::system::view_schema, LegacyViewMode, ObjectType, PropertyKind, QueryCapability,
    SortOrder, SortRule, VaultManager, ViewProperties, GALLERY_LAYOUT_MIGRATION,
    GALLERY_THUMBNAIL_MAX_BYTES,
};
use tempfile::tempdir;

#[test]
fn cvs_qry_240_201_view_layout_gallery_migration() {
    let dir = tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    assert!(vault
        .schema_migration_applied(GALLERY_LAYOUT_MIGRATION)
        .expect("migration lookup"));
    assert_eq!(LegacyViewMode::Gallery.as_slug(), "gallery");
    assert_eq!(
        LegacyViewMode::from_slug("gallery"),
        Some(LegacyViewMode::Gallery)
    );
    assert_eq!(ViewLayout::from_legacy_slug("gallery"), ViewLayout::Gallery);
    assert_eq!(ViewLayout::from_query_tab("gallery"), ViewLayout::Gallery);
    assert_eq!(ViewLayout::from_legacy_slug("table"), ViewLayout::Grid);
    assert_eq!(
        ViewLayout::from_legacy_slug("timeline24h"),
        ViewLayout::List
    );

    let schema = view_schema();
    let layout = schema
        .properties
        .iter()
        .find(|property| property.key == "layout_mode")
        .expect("layout_mode property");
    match &layout.kind {
        PropertyKind::Select(options) => {
            assert!(options.iter().any(|option| option == "gallery"));
        }
        other => panic!("layout_mode kind {other:?}"),
    }

    let saved = vault
        .save_query_view(&ViewProperties {
            view_id: String::new(),
            name: "Tasks view".to_string(),
            space_id: "space-personal-vault".to_string(),
            layout_mode: LegacyViewMode::Gallery,
            target_type: Some(ObjectType::Task),
            filters: Vec::new(),
            sorts: vec![SortRule {
                property_key: "updated_at".to_string(),
                order: SortOrder::Desc,
            }],
            group_by: Some("status".to_string()),
        })
        .expect("save gallery view");
    assert_eq!(
        vault.saved_view_layout(&saved.view_id).expect("layout"),
        Some(ViewLayout::Gallery)
    );

    drop(vault);
    let reopened = VaultManager::init_or_load(dir.path()).expect("reopen");
    assert!(reopened
        .schema_migration_applied(GALLERY_LAYOUT_MIGRATION)
        .unwrap());
    assert_eq!(
        reopened.saved_view_layout(&saved.view_id).unwrap(),
        Some(ViewLayout::Gallery)
    );

    let owner = QueryCapability::owner();
    let views = reopened
        .query_objects(
            "space-personal-vault",
            Some(&ObjectType::View),
            &[],
            Some(&owner),
        )
        .expect("query views");
    assert!(views.iter().any(|doc| {
        doc.id == saved.view_id
            && doc
                .public_properties
                .get("layout_mode")
                .and_then(|value| value.as_text())
                == Some("gallery")
    }));
}

#[test]
fn cvs_qry_240_102_gallery_cas_thumbnail_binding() {
    let dir = tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    assert!(
        vault
            .schema_migration_applied(GALLERY_LAYOUT_MIGRATION)
            .expect("gallery layout migration"),
        "CVS.QRY.240.201.DSK gallery layout must be applied before thumbnail binding"
    );
    let doc = vault
        .create_object(
            "space-personal-vault",
            ObjectType::Task,
            "Cover",
            Some("Backlog"),
        )
        .expect("task");
    let bytes = vec![7u8; 1024];
    let binding = vault
        .bind_gallery_thumbnail(&doc.id, &bytes)
        .expect("bind thumbnail");
    assert_eq!(binding.byte_len, 1024);
    assert!(binding.byte_len < GALLERY_THUMBNAIL_MAX_BYTES);

    let oversized = vec![1u8; GALLERY_THUMBNAIL_MAX_BYTES];
    assert!(vault.bind_gallery_thumbnail(&doc.id, &oversized).is_err());
    assert!(vault.bind_gallery_thumbnail(&doc.id, &[]).is_err());

    let owner = QueryCapability::owner();
    let rows = vault
        .query_objects(
            "space-personal-vault",
            Some(&ObjectType::Task),
            &[],
            Some(&owner),
        )
        .expect("query");
    let found = rows.iter().find(|row| row.id == doc.id).expect("row");
    let resolved = vault.gallery_thumbnail_binding(found).expect("binding");
    assert_eq!(resolved.cid, binding.cid);
    assert!(resolved.byte_len < GALLERY_THUMBNAIL_MAX_BYTES);

    drop(vault);
    let reopened = VaultManager::init_or_load(dir.path()).expect("reopen");
    let rows = reopened
        .query_objects(
            "space-personal-vault",
            Some(&ObjectType::Task),
            &[],
            Some(&owner),
        )
        .expect("query after reopen");
    let found = rows.iter().find(|row| row.id == doc.id).expect("row");
    let resolved = reopened
        .gallery_thumbnail_binding(found)
        .expect("binding survives reopen");
    assert_eq!(resolved.byte_len, 1024);
    assert_eq!(resolved.cid, binding.cid);
}
