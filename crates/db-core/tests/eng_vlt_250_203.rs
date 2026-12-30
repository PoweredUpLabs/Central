//! Dewey: `ENG.VLT.250.203.COR` — Central seed library for a new Space.

use db_core::catalog::{property_seeds, type_seeds, SeedClass};
use db_core::model::{
    property_key_of, property_name_of, read_id_list_prop, type_is_hidden, type_key_of,
};
use db_core::{
    FilterOperator, FilterPredicate, ObjectLayout, ObjectType, PropertyValue, QueryCapability,
    VaultManager,
};
use std::collections::BTreeSet;

const TYPES_MD: &str = include_str!("../../../docs/types-and-properties/types.md");
const PROPERTIES_MD: &str = include_str!("../../../docs/types-and-properties/properties.md");
const CATALOG_PROPERTIES_MD: &str = include_str!("../../../docs/catalog/properties.md");

/// System and Default rows of `docs/catalog/properties.md`, as `(code, name, SeedClass)`.
fn parse_catalog_property_rows(md: &str) -> Vec<(String, String, SeedClass)> {
    let mut rows = Vec::new();
    let mut class = None;
    for line in md.lines() {
        if line.starts_with("## ") {
            class = match line {
                "## System (COR)" => Some(SeedClass::System),
                "## Default (COR)" => Some(SeedClass::UserDefault),
                _ => None,
            };
            continue;
        }
        let cols: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        match class {
            Some(class) if cols.len() >= 3 && cols[0].starts_with("`ENG.VLT.320.") => rows.push((
                cols[0].trim_matches('`').to_string(),
                cols[1].trim_end_matches('*').to_string(),
                class,
            )),
            _ => {}
        }
    }
    rows
}

/// Parse Alpha `system` and `user (default)` rows from `docs/types-and-properties/properties.md`,
/// returning `(code, name, SeedClass)` tuples.
fn parse_alpha_property_rows(md: &str) -> Vec<(String, String, SeedClass)> {
    let mut rows = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cols.len() < 10 {
            continue;
        }
        let name = cols[0];
        let code = cols[1].trim_matches('`');
        let class_str = cols[2];
        let target = cols[9];
        if !code.starts_with("ENG.VLT.320.") || target != "Alpha" {
            continue;
        }
        let class = match class_str {
            "system" => SeedClass::System,
            "user (default)" => SeedClass::UserDefault,
            other => panic!("unexpected Alpha property class `{other}` for `{name}` ({code})"),
        };
        rows.push((code.to_string(), name.to_string(), class));
    }
    rows
}

/// Parse `system` and `user (default)` rows from `docs/types-and-properties/types.md`,
/// returning `(code, name, SeedClass)` tuples (excluding `Space`, which is a `SpaceConfig`).
fn parse_type_rows(md: &str) -> Vec<(String, String, SeedClass)> {
    let mut rows = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cols.len() < 9 {
            continue;
        }
        let name = cols[0];
        let code = cols[1].trim_matches('`');
        let class_str = cols[2];
        if !code.starts_with("ENG.VLT.310.") {
            continue;
        }
        // Space stays a SpaceConfig record with no type object (ENG.VLT.310.112.COR).
        if code == "ENG.VLT.310.112.COR" {
            continue;
        }
        let class = match class_str {
            "system" => SeedClass::System,
            "user (default)" => SeedClass::UserDefault,
            _ => continue,
        };
        rows.push((code.to_string(), name.to_string(), class));
    }
    rows
}

#[test]
fn eng_vlt_250_203_central_seed_library() {
    // 1. Docs (`types.md`) and `catalog::type_seeds()` cannot drift: every seed is a
    //    System or default row, and these are the only such rows a vault does not seed.
    let doc_rows = parse_type_rows(TYPES_MD);
    let seeds = type_seeds();
    for seed in &seeds {
        let (_, name, class) = doc_rows
            .iter()
            .find(|(code, _, _)| code == seed.code)
            .unwrap_or_else(|| {
                panic!(
                    "catalog.rs seeds `{}` ({}) which types.md does not list as system or user(default)",
                    seed.name, seed.code
                )
            });
        assert_eq!(seed.name, name.as_str(), "name drift for {}", seed.code);
        assert_eq!(seed.class, *class, "class drift for {}", seed.code);
    }
    let unseeded: BTreeSet<&str> = doc_rows
        .iter()
        .filter(|(code, _, _)| seeds.iter().all(|s| s.code != code.as_str()))
        .map(|(_, name, _)| name.as_str())
        .collect();
    assert_eq!(
        unseeded,
        BTreeSet::from([
            "Connector",
            "Conversation",
            "Discussion",
            "Pack",
            "Share grant",
        ]),
        "types.md system and default rows a vault does not seed"
    );

    // 2. Personal Vault (init_or_load) and a new Space (create_space) hold the exact same 14 keys.
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Field", true).unwrap();

    let expected_keys: BTreeSet<String> = seeds.iter().map(|s| s.key.to_string()).collect();
    let personal_keys: BTreeSet<String> = vault
        .type_objects("space-personal-vault")
        .unwrap()
        .into_iter()
        .filter_map(|doc| type_key_of(&doc))
        .collect();
    let new_space_keys: BTreeSet<String> = vault
        .type_objects(&space.space_id)
        .unwrap()
        .into_iter()
        .filter_map(|doc| type_key_of(&doc))
        .collect();

    assert_eq!(
        personal_keys, expected_keys,
        "Personal Vault type keys must match catalog"
    );
    assert_eq!(
        new_space_keys, expected_keys,
        "new Space type keys must match catalog"
    );

    // 3. No Later or pack types are seeded, and no junk Text stub properties exist.
    for forbidden in [
        "system/agent",
        "invoice",
        "participant",
        "person",
        "transaction",
    ] {
        assert!(
            !new_space_keys.contains(forbidden),
            "forbidden type `{forbidden}` should not be seeded"
        );
    }
    let prop_keys: BTreeSet<String> = vault
        .property_objects(&space.space_id)
        .unwrap()
        .into_iter()
        .filter_map(|doc| property_key_of(&doc))
        .collect();
    for junk in ["start_minute_24h", "duration_minutes", "lead_person"] {
        assert!(
            !prop_keys.contains(junk),
            "junk stub property `{junk}` should not be seeded"
        );
    }

    // 4. Meta types are hidden; visible types are not hidden.
    for hidden_key in [
        "system/type",
        "system/property",
        "system/option",
        "system/member",
        "system/template",
        "system/view",
    ] {
        let doc = vault
            .type_object_by_key(&space.space_id, hidden_key)
            .unwrap()
            .unwrap();
        assert!(type_is_hidden(&doc), "`{hidden_key}` must be hidden");
    }
    for visible_key in [
        "collection",
        "file",
        "image",
        "query",
        "note",
        "project",
        "task",
    ] {
        let doc = vault
            .type_object_by_key(&space.space_id, visible_key)
            .unwrap()
            .unwrap();
        assert!(!type_is_hidden(&doc), "`{visible_key}` must be visible");
    }

    // 5. Creating an Invoice or Agent object in a new Space still works via ensure_type_object.
    let inv = vault
        .create_object(&space.space_id, ObjectType::Invoice, "Inv-101", None)
        .unwrap();
    assert_eq!(inv.object_type, ObjectType::Invoice);
    assert!(vault
        .type_object_by_key(&space.space_id, "invoice")
        .unwrap()
        .is_some());

    // Agent type objects are registered by the AI plugin, not core seeding (#299).

    // 6. Property lists and `catalog::property_seeds()` cannot drift: each Alpha row of the
    //    older `properties.md` is seeded, and each seed is in it or in the catalog list;
    //    both Personal Vault and a new Space hold the exact catalog properties once each,
    //    with no duplicate keys, no lowercase System names, and no off-catalog defaults.
    let prop_doc_rows = parse_alpha_property_rows(PROPERTIES_MD);
    let prop_seeds = property_seeds();
    // Codes are matched with names: the older System codes repeat some catalog codes.
    for (code, name, class) in &prop_doc_rows {
        let seed = prop_seeds
            .iter()
            .find(|s| s.code == code.as_str() && s.name == name.as_str())
            .unwrap_or_else(|| {
                panic!("properties.md Alpha row `{name}` ({code}) missing from catalog.rs")
            });
        assert_eq!(seed.class, *class, "property class drift for {code}");
    }
    let catalog_rows = parse_catalog_property_rows(CATALOG_PROPERTIES_MD);
    for seed in &prop_seeds {
        let older = prop_doc_rows.iter().any(|(code, name, class)| {
            code == seed.code && name == seed.name && *class == seed.class
        });
        let catalog = catalog_rows.iter().any(|(code, name, class)| {
            code == seed.code && name.eq_ignore_ascii_case(seed.name) && *class == seed.class
        });
        assert!(
            older || catalog,
            "catalog.rs seeds property `{}` ({}) which neither property list has",
            seed.name,
            seed.code
        );
    }

    let expected_prop_keys: BTreeSet<String> =
        prop_seeds.iter().map(|s| s.key.to_string()).collect();
    assert_eq!(
        expected_prop_keys.len(),
        prop_seeds.len(),
        "duplicate property keys in catalog::property_seeds()"
    );
    for sp in ["space-personal-vault", space.space_id.as_str()] {
        let prop_docs = vault.property_objects(sp).unwrap();
        let mut seen = BTreeSet::new();
        for doc in &prop_docs {
            let key = property_key_of(doc).expect("property key");
            assert!(
                seen.insert(key.clone()),
                "duplicate property key `{key}` in `{sp}`"
            );
            if let Some(seed) = prop_seeds.iter().find(|s| s.key == key.as_str()) {
                if matches!(seed.class, SeedClass::System) {
                    let name = property_name_of(doc);
                    assert_eq!(
                        name, seed.name,
                        "System property `{key}` in `{sp}` must have catalog name `{}` (got `{name}`)",
                        seed.name
                    );
                }
            }
        }
        assert_eq!(
            seen, expected_prop_keys,
            "property keys in `{sp}` must match catalog::property_seeds()"
        );
        for off_catalog in ["amount", "related_object"] {
            assert!(
                !seen.contains(off_catalog),
                "off-catalog property `{off_catalog}` should not be seeded in `{sp}`"
            );
        }
    }

    // Assignee, Linked projects and Tasks exist and carry their allowed_type_ids.
    let assignee = vault
        .property_object_by_key(&space.space_id, "assignee")
        .unwrap()
        .expect("assignee");
    let assignee_allowed = read_id_list_prop(&assignee, "allowed_type_ids");
    assert!(
        assignee_allowed
            .iter()
            .any(|id| id.ends_with("-type-system/member")),
        "Assignee should allow system/member: {assignee_allowed:?}"
    );
    let linked_projects = vault
        .property_object_by_key(&space.space_id, "linked_projects")
        .unwrap()
        .expect("linked_projects");
    assert!(
        read_id_list_prop(&linked_projects, "allowed_type_ids")
            .iter()
            .any(|id| id.ends_with("-type-project")),
        "Linked projects should allow project"
    );
    let tasks_prop = vault
        .property_object_by_key(&space.space_id, "tasks")
        .unwrap()
        .expect("tasks");
    assert!(
        read_id_list_prop(&tasks_prop, "allowed_type_ids")
            .iter()
            .any(|id| id.ends_with("-type-task")),
        "Tasks should allow task"
    );

    let page = vault
        .create_object(&space.space_id, ObjectType::Page, "Trip", None)
        .unwrap();
    vault.update_object_title(&page.id, "Coast").unwrap();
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
    assert_eq!(found[0].title(), "Coast");
    let blocked = vault
        .query_objects(&space.space_id, Some(&ObjectType::Page), &[], None)
        .unwrap();
    assert!(blocked.is_empty());

    // 7. Existing vault fixture: keep pre-existing non-seeded types & objects intact,
    //    and gain any missing System types on reopen.
    let fixture_dir = tempfile::tempdir().unwrap();
    {
        let v = VaultManager::init_or_load(fixture_dir.path()).unwrap();
        // Simulate an older staging vault that had a custom/legacy `person` type and an object of it,
        // and was missing `collection` and `system/view` System types.
        let _ = v
            .create_type_object(
                "space-personal-vault",
                "person",
                "Person / Contact",
                "People",
                ObjectLayout::Profile,
            )
            .unwrap();
        let _ = v
            .create_object("space-personal-vault", ObjectType::Profile, "Ada", None)
            .unwrap();
        let to_remove: Vec<String> = ["collection", "system/view"]
            .into_iter()
            .filter_map(|missing_key| {
                v.type_object_by_key("space-personal-vault", missing_key)
                    .unwrap()
                    .map(|doc| doc.id)
            })
            .collect();
        drop(v);
        let conn = db_core::store::at_rest::open_database(fixture_dir.path()).unwrap();
        for id in to_remove {
            conn.execute("DELETE FROM objects WHERE id = ?1", [&id])
                .unwrap();
        }
    }
    let reopened = VaultManager::init_or_load(fixture_dir.path()).unwrap();
    assert!(
        reopened
            .type_object_by_key("space-personal-vault", "person")
            .unwrap()
            .is_some(),
        "existing non-seeded type must be preserved on reopen"
    );
    let people = reopened
        .query_objects(
            "space-personal-vault",
            Some(&ObjectType::Profile),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(people.len(), 1, "existing person object must remain intact");
    assert!(
        reopened
            .type_object_by_key("space-personal-vault", "collection")
            .unwrap()
            .is_some(),
        "missing System type `collection` must be added on reopen"
    );
    let view_type = reopened
        .type_object_by_key("space-personal-vault", "system/view")
        .unwrap()
        .expect("missing System type `system/view` must be added on reopen");
    assert!(type_is_hidden(&view_type));
}
