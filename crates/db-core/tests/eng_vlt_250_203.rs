//! Dewey: `ENG.VLT.250.203.COR` — Central seed library for a new Space.

use db_core::{
    FilterOperator, FilterPredicate, ObjectType, PropertyValue, QueryCapability, VaultManager,
    CENTRAL_SEED_NAMES, CENTRAL_SYSTEM_PROPERTY_NAMES,
};

#[test]
fn eng_vlt_250_203_central_seed_library() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Field", true).unwrap();

    let layouts = vault.list_types_with_counts(&space.space_id).unwrap();
    let names: Vec<String> = layouts
        .iter()
        .map(|(layout, _)| layout.singular_name.clone())
        .collect();
    for seed in CENTRAL_SEED_NAMES {
        assert!(
            names.iter().any(|name| name == seed),
            "missing Central seed {seed}"
        );
    }
    for name in &names {
        let lowered = name.to_ascii_lowercase();
        assert!(!lowered.contains("subterra"), "{name}");
        assert!(!lowered.contains("axiom"), "{name}");
    }
    let profile = layouts
        .iter()
        .find(|(layout, _)| layout.singular_name == "Profile")
        .expect("profile seed");
    assert_eq!(profile.0.object_type.canonical_name(), "profile");

    let properties = vault.list_registered_properties(&space.space_id).unwrap();
    for expected in CENTRAL_SYSTEM_PROPERTY_NAMES {
        let property = properties
            .iter()
            .find(|property| property.name == *expected)
            .unwrap_or_else(|| panic!("missing system property {expected}"));
        assert!(property.is_system, "{expected} should be a system property");
    }

    let page = vault
        .create_object(&space.space_id, ObjectType::Page, "Trip", None)
        .unwrap();
    vault
        .set_object_property(&page.id, "name", "text", "Coast", true)
        .unwrap();
    let found = vault
        .query_objects(
            &space.space_id,
            Some(&ObjectType::Page),
            &[FilterPredicate {
                property_key: "name".to_string(),
                operator: FilterOperator::Eq,
                value: PropertyValue::Text("Coast".to_string()),
            }],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0]
            .public_properties
            .get("name")
            .and_then(PropertyValue::as_text),
        Some("Coast")
    );
    let blocked = vault
        .query_objects(&space.space_id, Some(&ObjectType::Page), &[], None)
        .unwrap();
    assert!(blocked.is_empty());
}
