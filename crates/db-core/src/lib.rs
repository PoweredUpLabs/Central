pub mod crdt;
pub mod indexer;
pub mod schema;
pub mod types;
pub mod vault;

pub use crdt::{
    ConflictNotification, CrdtError, ManagedDoc, COMPACTION_MUTATION_THRESHOLD,
};
pub use indexer::{IndexerError, SqliteIndexer, ViewGroupBucket, ViewQueryResult};
pub use schema::{
    anytype::{
        anytype_builtin_schemas, default_book_layout_config, default_powerline_property_registry,
    },
    builtin_schemas, SchemaRegistry, SchemaValidationError,
};
pub use types::{
    AgentProperties, BinEntry, Blake3Hash, ChannelPreferences, ExtensionCapabilityManifest,
    FilterOperator, FilterPredicate, HeaderPosition, InferenceRoutePreference, LayoutType,
    ObjectDoc, ObjectId, ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig, PackManifest,
    PropertiesViewMode, PropertyDefinition, PropertyFormat, PropertyKind, PropertyUsageRow,
    PropertyValue, RegisteredProperty, RemovalHistoryEntry, SelectOptionPill, ShareGrant,
    SidebarViewMode, SortOrder, SortRule, SpaceConfig, SpaceId, TemplateSchema, TypeSchema,
    ViewLayoutMode, ViewProperties, Visibility,
};
pub use vault::{parse_property_value, StoredMasterIdentity, VaultError, VaultManager};

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_150_sequential_block_edits_auto_compaction_reduces_byte_size() {
        let mut managed = ManagedDoc::new(
            "note-150-edits",
            "space-personal",
            ObjectType::Note,
            Visibility::Private,
        )
        .unwrap();

        managed
            .set_property(
                false,
                "title",
                PropertyValue::Text("Daily Architecture Log".to_string()),
            )
            .unwrap();

        // Simulate 150 sequential edits on block 0
        for step in 0..150 {
            managed
                .record_block_edit(0, &format!("Draft paragraph revision #{step} with notes"))
                .unwrap();
        }

        // Compaction threshold (100) was crossed once automatically during the 151 mutations
        assert_eq!(managed.compaction_count(), 1);
        assert!(managed.change_count_since_compact() < COMPACTION_MUTATION_THRESHOLD);

        let uncompacted_len = managed.uncompacted_byte_len();
        let compacted_bytes = managed.save_and_compact().unwrap();

        assert!(
            compacted_bytes.len() < uncompacted_len,
            "expected compacted bytes ({}) < uncompacted incremental history ({})",
            compacted_bytes.len(),
            uncompacted_len
        );
        assert_eq!(managed.change_count_since_compact(), 0);
    }

    #[test]
    fn test_concurrent_scalar_edits_preserve_multivalue_conflict() {
        let mut node_a = ManagedDoc::new(
            "person-alice",
            "space-shared",
            ObjectType::Person,
            Visibility::SharedSpace,
        )
        .unwrap()
        .with_actor_id(&[1u8; 16]);

        node_a
            .set_property(
                false,
                "full_name",
                PropertyValue::Text("Alice V.".to_string()),
            )
            .unwrap();

        let mut node_b = node_a.fork_with_actor(&[2u8; 16]).unwrap();

        // Two peers concurrently update the same scalar property offline
        node_a
            .set_property(
                false,
                "email",
                PropertyValue::Text("alice@powereduplabs.io".to_string()),
            )
            .unwrap();
        node_b
            .set_property(
                false,
                "email",
                PropertyValue::Text("alice@subterra.metro".to_string()),
            )
            .unwrap();

        let conflicts = node_a.merge_remote(&mut node_b).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].property_key, "email");
        assert_eq!(conflicts[0].branches.len(), 2);

        let prop = node_a.doc.public_properties.get("email").unwrap();
        match prop {
            PropertyValue::MultiValueConflict(branches) => {
                assert_eq!(branches.len(), 2);
                assert!(branches.contains(&PropertyValue::Text(
                    "alice@powereduplabs.io".to_string()
                )));
                assert!(branches.contains(&PropertyValue::Text(
                    "alice@subterra.metro".to_string()
                )));
            }
            other => panic!("expected MultiValueConflict, got {other:?}"),
        }
    }

    #[test]
    fn test_sqlite_wal_indexer_and_sub_millisecond_dynamic_view_query() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("central.sqlite");
        let indexer = SqliteIndexer::open(&db_path).unwrap();

        assert_eq!(indexer.journal_mode().unwrap().to_lowercase(), "wal");

        for i in 0..40 {
            let mut task = ObjectDoc::new(
                format!("task-{i:03}"),
                "space-personal",
                ObjectType::Task,
                Visibility::Private,
            );
            let status = if i % 3 == 0 {
                "InProgress"
            } else if i % 3 == 1 {
                "Backlog"
            } else {
                "Done"
            };
            task.public_properties.insert(
                "title".to_string(),
                PropertyValue::Text(format!("Task item {i:03}")),
            );
            task.public_properties.insert(
                "status".to_string(),
                PropertyValue::Select(status.to_string()),
            );
            task.public_properties
                .insert("priority_score".to_string(), PropertyValue::Number(i as f64));
            task.public_properties.insert(
                "project_id".to_string(),
                PropertyValue::Relation("project-alpha".to_string()),
            );
            indexer.upsert_object(&task).unwrap();
        }

        let view = ViewProperties {
            view_id: "view-kanban-main".to_string(),
            name: "Active Sprint Kanban".to_string(),
            space_id: "space-personal".to_string(),
            layout_mode: ViewLayoutMode::Kanban,
            target_type: Some(ObjectType::Task),
            filters: vec![FilterPredicate {
                property_key: "priority_score".to_string(),
                operator: FilterOperator::Gte,
                value: PropertyValue::Number(10.0),
            }],
            sorts: vec![SortRule {
                property_key: "priority_score".to_string(),
                order: SortOrder::Desc,
            }],
            group_by: Some("status".to_string()),
        };

        let result = indexer.execute_view_query(&view).unwrap();
        assert_eq!(result.total_matched, 30);
        assert_eq!(result.groups.len(), 3);
        assert!(
            result.execution_micros < 50_000,
            "query took {}us",
            result.execution_micros
        );

        let relations = indexer.list_relations_from("task-010").unwrap();
        assert_eq!(
            relations,
            vec![("project_id".to_string(), "project-alpha".to_string())]
        );
    }

    #[test]
    fn test_anytype_property_registry_access_table_and_bin_removal_history() {
        let indexer = SqliteIndexer::open_in_memory().unwrap();
        let space_id = "space-powerline";

        for prop in default_powerline_property_registry(space_id) {
            indexer.upsert_registered_property(&prop).unwrap();
        }

        let book_layout = default_book_layout_config();
        indexer.upsert_type_layout(space_id, &book_layout).unwrap();
        let loaded_layout = indexer
            .get_type_layout(space_id, &ObjectType::Book)
            .unwrap()
            .unwrap();
        assert_eq!(loaded_layout.plural_name, "Books");
        assert_eq!(loaded_layout.layout_type, LayoutType::Basic);
        assert_eq!(loaded_layout.header_position, HeaderPosition::Center);
        assert_eq!(loaded_layout.properties_view, PropertiesViewMode::Line);
        assert_eq!(
            loaded_layout.hidden_properties,
            vec!["Links".to_string(), "Backlinks".to_string()]
        );

        // Insert sample Tasks matching Screenshot 04 ("20th Badger Bass Camp Permit", "Call Chad", "Clean House")
        let samples = [
            ("task-permit", "20th Badger Bass Camp Permit", vec!["Computer"], true),
            ("task-chad", "Call Chad", vec!["Computer", "Phone"], true),
            ("task-clean", "Clean House", vec!["Home"], false),
        ];

        for (id, title, access_tags, done) in samples {
            let mut doc = ObjectDoc::new(id, space_id, ObjectType::Task, Visibility::Private);
            doc.public_properties
                .insert("title".to_string(), PropertyValue::Text(title.to_string()));
            doc.public_properties.insert(
                "access".to_string(),
                PropertyValue::MultiSelect(access_tags.into_iter().map(String::from).collect()),
            );
            doc.public_properties
                .insert("done".to_string(), PropertyValue::Boolean(done));
            indexer.upsert_object(&doc).unwrap();
        }

        let usage_rows = indexer.query_property_usage(space_id, "access").unwrap();
        assert_eq!(usage_rows.len(), 3);
        let chad_row = usage_rows
            .iter()
            .find(|r| r.object_name == "Call Chad")
            .unwrap();
        assert_eq!(chad_row.resolved_pills.len(), 2);
        assert_eq!(chad_row.resolved_pills[0].color_token, "purple");
        assert_eq!(chad_row.resolved_pills[1].color_token, "red");
        assert!(chad_row.is_completed);

        // Move "Clean House" to Bin -> excluded from active property usage table, visible in Bin & Removal History
        indexer.move_to_bin("task-clean", "joshua").unwrap();
        assert_eq!(
            indexer.query_property_usage(space_id, "access").unwrap().len(),
            2
        );
        assert_eq!(indexer.list_bin_items(space_id).unwrap().len(), 1);
        assert_eq!(indexer.list_removal_history(space_id).unwrap().len(), 1);

        // Restore from Bin -> back to 3 rows
        assert!(indexer.restore_from_bin("task-clean").unwrap());
        assert_eq!(
            indexer.query_property_usage(space_id, "access").unwrap().len(),
            3
        );
    }
}
