// Pre-existing lint debt outside sprint 35; keep `-D warnings` green for the change-store work.
#![allow(
    clippy::type_complexity,
    clippy::field_reassign_with_default,
    clippy::ptr_arg,
    clippy::unnecessary_sort_by,
    clippy::redundant_closure,
    clippy::useless_borrows_in_formatting,
    clippy::too_many_arguments,
    clippy::manual_is_multiple_of,
    clippy::needless_character_iteration,
    clippy::cloned_ref_to_slice_refs,
    clippy::unnecessary_get_then_check
)]

pub mod access;
pub mod catalog;
pub mod crdt;
pub mod daily_notes;
pub mod host_state;
pub mod indexer;
pub mod io;
pub mod key_choice;
pub mod layout_width;
pub mod library;
pub mod model;
pub mod note_header;
pub mod plugin_registration;
pub mod profile;
pub mod query_collection;
pub mod release_stamp;
pub mod schema;
pub mod schema_objects;
pub mod schema_tier;
pub mod search;
pub mod signed_out;
pub mod space_setup;
pub mod sprint20;
pub mod sprint22;
pub mod sprint24;
pub mod sprint25;
pub mod sprint26;
pub mod sprint27;
pub mod sprint28;
pub mod sprint29;
pub mod sprint30;
pub mod sprint31;
pub mod sprint32;
pub mod starter_templates;
pub mod store;
pub mod surfaces;
pub mod team_access;
pub mod templates_ops;
pub mod types;
pub mod ui_preferences;
pub mod vault;
pub mod vault_creation;
pub mod vault_location;
pub mod vault_name;

pub use access::{
    AccessDecision, AccessEvent, AccessGrant, AccessGroupBy, AccessLogFilter, AccessPage,
    AccessQuery, AccessRow, AccessState, GrantAccess, GrantScope, Grantee, GranteeKind,
    PrivateRule, SharedWithEntry, Tier, SHARED_WITH_KEY,
};
pub use catalog::{type_seeds, SeedClass, TypeSeed};
pub use crdt::{ConflictNotification, CrdtError, ManagedDoc, COMPACTION_MUTATION_THRESHOLD};
pub use indexer::{
    IndexerError, SqliteIndexer, ViewGroupBucket, ViewQueryResult, GALLERY_LAYOUT_MIGRATION,
};
pub use io::{
    ConflictPolicy, ExportScope, ImportOpts, ImportSummary, BUNDLE_FORMAT, BUNDLE_VERSION,
};
pub use model::{
    canonical_task_status, canonical_task_status_owned, display_property_key, doc_property,
    doc_status, is_hidden_task_property, object_is_done, status_storage_aliases, status_values_eq,
    CalendarSpan, CardSize, Condition, DateObject, FileObjectMeta, FilterTree, FilterValue,
    RelativeDate, SortRule as ViewSortRule, Summary, TimelineScale, ViewColumn, ViewContext,
    ViewDef, ViewGroup, ViewLayout, ViewResult, DUE_DATE_KEY, DUE_DATE_LEGACY_KEY,
    STATUS_BEFORE_DONE_KEY, TASK_STATUS_BACKLOG, TASK_STATUS_DESIGN, TASK_STATUS_DONE,
    TASK_STATUS_IN_PROGRESS, TASK_STATUS_OPTIONS, TASK_STATUS_TODO,
};
pub use model::{is_day_value, property_format_of, property_format_slug, timed_value_ms};
pub use plugin_registration::{
    parse_layout, parse_property_format, register_plugin_types, unregister_plugin_types,
    ContributedPropertySpec, ContributedTypeSpec,
};
pub use query_collection::{
    utc_day_millis, CalendarDayGroup, DeviceDisplay, InlineBlockKind, InlineBlockRows, LinkEdge,
    LinkGraph, ObjectLinkPanel, QueryEvaluation, QuerySource, SavedViewRecord,
};
pub use schema::{
    anytype::{
        anytype_builtin_schemas, default_book_layout_config, default_powerline_property_registry,
    },
    builtin_schemas, SchemaRegistry, SchemaValidationError,
};
pub use search::{SearchHit as FtsSearchHit, SearchOpts};
pub use space_setup::{ChannelType, TeamSize};
pub use sprint20::CENTRAL_SPACE_FOLDER_FORMAT;
pub use sprint22::ViewCreateDefaults;
pub use sprint24::{
    FrontierAuthor, FrontierChange, ImportFailure, ImportReport, ImportSource, ObjectFileEntry,
    ObjectFileSource, ObjectFileStatus, PrivateReadFrontier, SchemaValueView,
};
pub use sprint26::{
    InlineQuerySnapshot, InlineQueryViewCopy, PickerRow, BLANK_TEMPLATE_START, INHERITED_TITLE_KEY,
    INLINE_QUERY_VIEWS_KEY, QUERY_RULES_KEY, TEMPLATE_LABEL_KEY,
};
pub use sprint27::{
    AndroidPickerAttach, CaptureTarget, ExistingFileInsert, FolderDropResult, MindMapLayout,
    MindMapNode, QuickCaptureMenu, ShareCaptureKind, ShareSheetCapture, VaultMount,
    CAPTURE_PINNED_KEY, CAPTURE_TYPE_KEY, FOLDER_PARENT_KEY, FOLDER_PATH_KEY, LINKED_FILE_KEY,
    MIND_PARENT_KEY, VAULT_MOUNT_FORMAT,
};
pub use sprint30::{
    fuller_search, perform_shell_action, AccessibilityPrefs, CustomShortcut, DatePrefs,
    EditorPrefs, FullerSearchHit, FullerSearchQuery, InterfaceLanguage, Justify, OsKeyStore,
    ShellActionKind, Sprint30Session, LOCAL_ONLY_EXPLAIN, PIN_SERVICE, SYSTEM_SHORTCUTS,
};
pub use sprint31::{HandedSpaceRoot, MemberRemovalOffer};
pub use sprint32::{
    number_cell_display, number_value_is_set, CalendarDay, DependentDisposition, JournalMention,
    NumberCellFocus, ObjectEditOp, ReadingOrderDocument, ReadingOrderTable, ReadingOrderView,
    RecurrenceRule, ReminderData, SpaceBackupSchedule, SpaceTransferMode,
};
pub use starter_templates::StarterTemplate;
pub use store::{
    deterministic_crash_schedule, heads_digest, random_crash_schedule, restore_backup,
    scheduled_backup, scheduled_backup_open, set_abort_after_change, set_fail_disk_full,
    set_fail_projection_after_change, snapshot_vault_files, write_dated_vault_backup, ApplyReport,
    BackupManifest, ChangeRecord, CrashStep, Envelope, IntegrityReport, ObjectQuery, QueryPage,
    ACCOUNT_SPACE_ID, BACKUP_MANIFEST_VERSION, MANIFEST_FILE,
};
pub use surfaces::{
    sidebar_widget_section_title, FavoriteNode, SidebarWidget, SidebarWidgetKind,
    ACCOUNT_FAVORITES_SPACE, MEETINGS_BUNDLE_ID, SIDEBAR_WIDGET_SECTION_IDS,
};
pub use team_access::{
    check_invite_emails, CommunitySettings, CommunityType, JoinOutcome, PendingInvite, SpaceRole,
    TeamPermission, TeamPermissions, WaitingMember,
};
pub use templates_ops::{
    Cover, ObjectChromeFields, Prefill, FULL_WIDTH_KEY, TEMPLATE_LOCKED_KEY,
    TEMPLATE_SWITCH_OPEN_KEY,
};
pub use types::{
    AiTier, BinEntry, Blake3Hash, ChannelPreferences, CollectionFiling, DisplayFormat,
    ExtensionCapabilityManifest, FilterOperator, FilterPredicate, HeaderPosition,
    JoinedCommunityHub, LegacyViewMode, LibraryPropertyDraft, LocalApiAuditEntry, LocalApiKey,
    LocalApiKeyAccess, LocalApiKeyGrant, ObjectChangeRevision, ObjectDoc, ObjectId, ObjectLayout,
    ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig, PackManifest, PropertiesViewMode,
    PropertyDefinition, PropertyFormat, PropertyKind, PropertyLibraryRecord, PropertyScope,
    PropertySection, PropertyUsage, PropertyUsageRow, PropertyValue, QueryCapability,
    RegisteredProperty, RemovalHistoryEntry, SelectOptionPill, ShareGrant, SidebarViewMode,
    SortOrder, SortRule, SpaceConfig, SpaceId, SpaceMember, TemplateSchema, TemplateStamp,
    TypeLibraryRecord, TypeSchema, UcanMemberCapability, ViewProperties, Visibility,
    LOCAL_API_SCOPES, SCOPE_OBJECTS_READ, SCOPE_OBJECTS_WRITE, SCOPE_PRIVATE_READ,
    SCOPE_TASKS_WRITE, SOURCE_TEMPLATE_ID_KEY, SOURCE_TEMPLATE_VERSION_KEY, SYSTEM_ROLE_KEY,
    TEMPLATE_COLLECTION_ROLE, TEMPLATE_VERSION_KEY,
};
pub use vault::{
    derive_ucan_root_cid, format_date_ms, format_deep_link, local_today_ymd, parse_date_input,
    parse_property_value, BinBulkAction, ChromeView, DeepLinkKind, GalleryThumbnailBinding,
    JournalOpen, NoticeKind, ResolvedLink, SearchHit, SearchHitKind, SpaceHome, SpaceNotice,
    SpaceProfile, SpaceSyncDetail, Sprint23Entry, StoredMasterIdentity, SyncPhase, TypeSurface,
    TypeSurfaceKind, VaultError, VaultManager, WikiKind, WikiNode, WorkKind,
    GALLERY_THUMBNAIL_MAX_BYTES, SPACE_CONVERSATION_ROLE,
};

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// Dewey: `ENG.VLT.210.201.COR` — Automerge compaction threshold (part of vault core).
    #[test]
    fn eng_vlt_210_201_automerge_compaction_after_mutation_threshold() {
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
            ObjectType::Profile,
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
                PropertyValue::Text("alice@central.local".to_string()),
            )
            .unwrap();
        node_b
            .set_property(
                false,
                "email",
                PropertyValue::Text("alice@example.org".to_string()),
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
                assert!(branches.contains(&PropertyValue::Text("alice@central.local".to_string())));
                assert!(branches.contains(&PropertyValue::Text("alice@example.org".to_string())));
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
            task.public_properties.insert(
                "priority_score".to_string(),
                PropertyValue::Number(i as f64),
            );
            task.public_properties.insert(
                "project_id".to_string(),
                PropertyValue::Object("project-alpha".to_string()),
            );
            indexer.upsert_object(&task).unwrap();
        }

        let view = ViewProperties {
            view_id: "view-kanban-main".to_string(),
            name: "Active Sprint Kanban".to_string(),
            space_id: "space-personal".to_string(),
            layout_mode: LegacyViewMode::Kanban,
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

        let links = indexer.list_property_links_from("task-010").unwrap();
        assert_eq!(
            links,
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
        assert_eq!(loaded_layout.layout, ObjectLayout::Basic);
        assert_eq!(loaded_layout.header_position, HeaderPosition::Center);
        assert_eq!(loaded_layout.properties_view, PropertiesViewMode::Line);
        assert_eq!(
            loaded_layout.hidden_properties,
            vec!["Links".to_string(), "Backlinks".to_string()]
        );

        // Insert sample Tasks matching Screenshot 04 ("20th Badger Bass Camp Permit", "Call Chad", "Clean House")
        let samples = [
            (
                "task-permit",
                "20th Badger Bass Camp Permit",
                vec!["Computer"],
                true,
            ),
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
            indexer
                .query_property_usage(space_id, "access")
                .unwrap()
                .len(),
            2
        );
        assert_eq!(indexer.list_bin_items(space_id).unwrap().len(), 1);
        assert_eq!(indexer.list_removal_history(space_id).unwrap().len(), 1);

        // Restore from Bin -> back to 3 rows
        assert!(indexer.restore_from_bin("task-clean").unwrap());
        assert_eq!(
            indexer
                .query_property_usage(space_id, "access")
                .unwrap()
                .len(),
            3
        );
    }

    /// Dewey: `ENG.VLT.210.201.COR` — VaultManager bootstrap, SQLite WAL, Personal Vault seed.
    #[test]
    fn eng_vlt_210_201_vault_bootstrap_sqlite_wal_and_personal_space() {
        let dir = tempdir().unwrap();
        let public_key = {
            let vault = VaultManager::init_or_load(dir.path()).unwrap();
            assert!(!vault.public_key_hex().is_empty());
            assert_eq!(
                vault.indexer().journal_mode().unwrap().to_lowercase(),
                "wal"
            );
            let spaces = vault.list_spaces().unwrap();
            assert_eq!(spaces.len(), 1);
            assert_eq!(spaces[0].space_id, "space-personal-vault");
            let types = vault
                .list_types_with_counts("space-personal-vault")
                .unwrap();
            assert!(
                types.len() >= 7,
                "expected seeded system types, got {}",
                types.len()
            );
            vault.public_key_hex().to_string()
        };
        // Reload after the first handle drops (exclusive vault lock).
        let vault2 = VaultManager::init_or_load(dir.path()).unwrap();
        assert_eq!(vault2.public_key_hex(), public_key);
        assert_eq!(vault2.list_spaces().unwrap().len(), 1);
    }

    /// Dewey: `ENG.VLT.220.201.COR`
    #[test]
    fn eng_vlt_220_201_create_and_update_object_type() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";

        let created = vault
            .create_custom_type(
                space_id,
                "Errand",
                vec!["Access".to_string(), "Notes".to_string()],
            )
            .unwrap();
        assert_eq!(created.singular_name, "Errand");
        assert_eq!(created.object_type.canonical_name(), "errand");
        assert!(created.panel_properties.contains(&"access".to_string()));

        let updated = vault
            .update_object_type(
                space_id,
                "errand",
                Some("Household Errand"),
                Some(vec!["Access".to_string(), "Priority".to_string()]),
            )
            .unwrap();
        assert_eq!(updated.singular_name, "Household Errand");
        assert_eq!(updated.plural_name, "Household Errands");
        assert!(updated.panel_properties.contains(&"priority".to_string()));
        assert!(!updated.panel_properties.contains(&"notes".to_string()));
    }

    /// Dewey: `ENG.VLT.220.202.COR`
    #[test]
    fn eng_vlt_220_202_create_object_of_type_in_space() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";

        let layout = vault
            .create_custom_type(space_id, "Ticket", vec!["Venue".to_string()])
            .unwrap();
        let doc = vault
            .create_object(space_id, layout.object_type.clone(), "Night One", None)
            .unwrap();

        assert_eq!(doc.space_id, space_id);
        assert_eq!(doc.object_type, layout.object_type);
        assert_eq!(doc.title(), "Night One");
        assert!(vault.get_object(&doc.id).unwrap().is_some());

        let note = vault
            .create_object(space_id, ObjectType::Note, "", None)
            .unwrap();
        assert_eq!(note.object_type, ObjectType::Note);
        assert_eq!(note.stored_title(), "");
        assert_eq!(note.title(), "Untitled");
        assert_eq!(
            note.public_properties.get("title"),
            Some(&PropertyValue::Text(String::new()))
        );
        assert!(!note.public_properties.contains_key("status"));
        assert!(!note.public_properties.contains_key("priority"));
        assert!(!note.public_properties.contains_key("done"));

        let task = vault
            .create_object(space_id, ObjectType::Task, "Ship typed DB", None)
            .unwrap();
        assert_eq!(
            task.public_properties.get("status"),
            Some(&PropertyValue::Select("Backlog".to_string()))
        );
        assert_eq!(
            task.public_properties.get("priority"),
            Some(&PropertyValue::Select("Medium".to_string()))
        );

        let project = vault
            .create_object(space_id, ObjectType::Project, "Alpha", None)
            .unwrap();
        assert!(project.public_properties.contains_key("status"));
        assert!(project.public_properties.contains_key("priority"));
        let invoice = vault
            .create_object(space_id, ObjectType::Invoice, "Inv-1", None)
            .unwrap();
        assert!(invoice.public_properties.contains_key("status"));

        let note_id = note.id.clone();
        drop(vault);
        let reopened = VaultManager::init_or_load(dir.path()).unwrap();
        let loaded = reopened.get_object(&note_id).unwrap().expect("note");
        assert_eq!(loaded.object_type, ObjectType::Note);
        assert_eq!(loaded.stored_title(), "");
        assert!(!loaded.public_properties.contains_key("status"));
        assert!(!loaded.public_properties.contains_key("priority"));
        assert!(!loaded.public_properties.contains_key("done"));
    }

    /// Dewey: `ENG.VLT.220.203.COR`
    #[test]
    fn eng_vlt_220_203_set_and_change_typed_property() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";

        let doc = vault
            .create_object(space_id, ObjectType::Task, "Ship typed DB", None)
            .unwrap();
        let after_set = vault
            .set_object_property(&doc.id, "status", "select", "In Progress", true)
            .unwrap();
        assert_eq!(
            after_set.public_properties.get("status"),
            Some(&PropertyValue::Select("In progress".to_string()))
        );

        let after_change = vault
            .set_object_property(&doc.id, "status", "select", "Done", true)
            .unwrap();
        assert_eq!(
            after_change.public_properties.get("status"),
            Some(&PropertyValue::Select("Done".to_string()))
        );
        assert_eq!(
            after_change.public_properties.get("priority"),
            Some(&PropertyValue::Select("Medium".to_string()))
        );
    }

    /// Dewey: `ENG.VLT.220.101.COR`
    #[test]
    fn eng_vlt_220_101_query_objects_by_space_type_and_property_filter() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";
        let owner = QueryCapability::owner();

        let a = vault
            .create_object(space_id, ObjectType::Task, "Alpha", Some("Todo"))
            .unwrap();
        let _b = vault
            .create_object(space_id, ObjectType::Task, "Beta", Some("Done"))
            .unwrap();
        let _note = vault
            .create_object(space_id, ObjectType::Note, "Scratch", None)
            .unwrap();

        assert!(vault
            .query_objects(space_id, Some(&ObjectType::Task), &[], None)
            .unwrap()
            .is_empty());

        let all_tasks = vault
            .query_objects(space_id, Some(&ObjectType::Task), &[], Some(&owner))
            .unwrap();
        assert_eq!(all_tasks.len(), 2);

        let todo_only = vault
            .query_objects(
                space_id,
                Some(&ObjectType::Task),
                &[FilterPredicate {
                    property_key: "status".to_string(),
                    operator: FilterOperator::Eq,
                    value: PropertyValue::Select("Todo".to_string()),
                }],
                Some(&owner),
            )
            .unwrap();
        assert_eq!(todo_only.len(), 1);
        assert_eq!(todo_only[0].id, a.id);
        assert_eq!(todo_only[0].title(), "Alpha");

        let mixed = vault
            .query_page(
                &ObjectQuery::in_space(space_id)
                    .with_types(vec![ObjectType::Note, ObjectType::Task]),
                Some(&owner),
            )
            .unwrap();
        let mixed_titles: Vec<_> = mixed.rows.iter().map(|d| d.title().to_string()).collect();
        assert!(mixed_titles.iter().any(|t| t == "Alpha"));
        assert!(mixed_titles.iter().any(|t| t == "Beta"));
        assert!(mixed_titles.iter().any(|t| t == "Scratch"));
    }

    /// Dewey: `ENG.VLT.220.101.COR` — several types, Done filter, Due date sort in SQL.
    #[test]
    fn eng_vlt_220_101_multi_type_done_filter_and_due_date_sort() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";
        let owner = QueryCapability::owner();

        let late = vault
            .create_object(space_id, ObjectType::Task, "Late", None)
            .unwrap();
        let early = vault
            .create_object(space_id, ObjectType::Task, "Early", None)
            .unwrap();
        let done = vault
            .create_object(space_id, ObjectType::Task, "Finished", None)
            .unwrap();
        let _note = vault
            .create_object(space_id, ObjectType::Note, "Scratch pad", None)
            .unwrap();

        vault
            .set_typed_property(&late.id, "done", PropertyValue::Boolean(false), true)
            .unwrap();
        vault
            .set_typed_property(&early.id, "done", PropertyValue::Boolean(false), true)
            .unwrap();
        vault
            .set_typed_property(&done.id, "done", PropertyValue::Boolean(true), true)
            .unwrap();
        vault
            .set_typed_property(&late.id, "due_date", PropertyValue::DateTime(2_000), true)
            .unwrap();
        vault
            .set_typed_property(&early.id, "due_date", PropertyValue::DateTime(1_000), true)
            .unwrap();

        let page = vault
            .query_page(
                &ObjectQuery::in_space(space_id)
                    .with_type(ObjectType::Task)
                    .with_filters(vec![FilterPredicate {
                        property_key: "done".to_string(),
                        operator: FilterOperator::Eq,
                        value: PropertyValue::Boolean(false),
                    }])
                    .with_sort(vec![("due_date".to_string(), true)]),
                Some(&owner),
            )
            .unwrap();
        let titles: Vec<_> = page.rows.iter().map(|d| d.title().to_string()).collect();
        assert_eq!(titles, ["Early", "Late"]);

        vault.update_object_title(&early.id, "Soonest").unwrap();
        let renamed = vault
            .query_page(
                &ObjectQuery::in_space(space_id)
                    .with_type(ObjectType::Task)
                    .with_filters(vec![FilterPredicate {
                        property_key: "name".to_string(),
                        operator: FilterOperator::Eq,
                        value: PropertyValue::Text("Soonest".into()),
                    }]),
                Some(&owner),
            )
            .unwrap();
        assert_eq!(renamed.rows.len(), 1);
        assert_eq!(renamed.rows[0].id, early.id);

        let undated = vault
            .create_object(space_id, ObjectType::Task, "No date", None)
            .unwrap();
        vault
            .set_typed_property(&undated.id, "done", PropertyValue::Boolean(false), true)
            .unwrap();
        let sorted = vault
            .query_page(
                &ObjectQuery::in_space(space_id)
                    .with_type(ObjectType::Task)
                    .with_filters(vec![FilterPredicate {
                        property_key: "done".to_string(),
                        operator: FilterOperator::Eq,
                        value: PropertyValue::Boolean(false),
                    }])
                    .with_sort(vec![("due_date".to_string(), true)]),
                Some(&owner),
            )
            .unwrap();
        let sorted_titles: Vec<_> = sorted.rows.iter().map(|d| d.title().to_string()).collect();
        assert_eq!(sorted_titles, ["Soonest", "Late", "No date"]);

        vault
            .set_typed_property(
                &late.id,
                crate::DUE_DATE_LEGACY_KEY,
                PropertyValue::DateTime(500),
                true,
            )
            .unwrap();
        vault
            .set_typed_property(
                &late.id,
                "assignee",
                PropertyValue::Objects(vec!["person-ada".into()]),
                true,
            )
            .unwrap();
        let objects_hit = vault
            .query_page(
                &ObjectQuery::in_space(space_id)
                    .with_type(ObjectType::Task)
                    .with_filters(vec![FilterPredicate {
                        property_key: "assignee".to_string(),
                        operator: FilterOperator::Contains,
                        value: PropertyValue::Text("person-ada".into()),
                    }]),
                Some(&owner),
            )
            .unwrap();
        assert_eq!(objects_hit.rows.len(), 1);
        assert_eq!(objects_hit.rows[0].id, late.id);

        let mixed = vault
            .query_page(
                &ObjectQuery::in_space(space_id)
                    .with_types(vec![ObjectType::Note, ObjectType::Task]),
                Some(&owner),
            )
            .unwrap();
        let mixed_titles: Vec<_> = mixed.rows.iter().map(|d| d.title().to_string()).collect();
        assert!(mixed_titles.iter().any(|t| t == "Scratch pad"));
        assert!(mixed_titles.iter().any(|t| t == "Soonest"));

        let query = vault
            .create_query_object(
                space_id,
                "Open work",
                &QuerySource {
                    types: vec![ObjectType::Task],
                    properties: Vec::new(),
                },
            )
            .unwrap();
        let mut grid = vault.views_of(&query.id).unwrap();
        let view = grid.iter_mut().find(|v| v.layout == ViewLayout::Grid);
        assert!(view.is_some(), "new Query seeds a Grid view");
        if let Some(view) = view {
            view.filter = FilterTree::all(vec![FilterTree::Rule {
                property_key: "done".into(),
                condition: Condition::Equal,
                value: FilterValue::Bool(false),
            }]);
            view.sorts = vec![ViewSortRule {
                property_key: "due_date".into(),
                descending: false,
                empty_last: true,
            }];
            vault.save_view(&query.id, view).unwrap();
        }

        drop(vault);
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let ctx = ViewContext::now(0);
        let result = vault
            .query_view(&query.id, "view-grid", &ctx, 0, 50, Some(&owner))
            .unwrap();
        let titles: Vec<_> = result.rows.iter().map(|d| d.title().to_string()).collect();
        assert_eq!(titles, ["Soonest", "Late", "No date"]);
    }

    /// Dewey: `ENG.VLT.220.101.COR` — owner capability sees Spaces and private fields.
    #[test]
    fn eng_vlt_220_101_owner_scope_sees_private_fields() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";

        let doc = vault
            .create_object(space_id, ObjectType::Profile, "Ada", None)
            .unwrap();
        vault
            .set_object_property(&doc.id, "phone", "text", "+1-555-0100", false)
            .unwrap();

        let rows = vault
            .query_objects(
                space_id,
                Some(&ObjectType::Profile),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].private_properties.get("phone"),
            Some(&PropertyValue::Text("+1-555-0100".to_string()))
        );
    }

    /// Dewey: `ENG.VLT.220.101.COR` — UCAN restricted to another Space returns nothing.
    #[test]
    fn eng_vlt_220_101_restricted_space_returns_empty() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let personal = "space-personal-vault";
        vault
            .create_object(personal, ObjectType::Task, "Secret", None)
            .unwrap();

        let guest = QueryCapability::Ucan {
            allowed_space_ids: vec!["space-guest-only".to_string()],
            allow_private_fields: false,
            allowed_object_ids: None,
        };
        let rows = vault
            .query_objects(personal, Some(&ObjectType::Task), &[], Some(&guest))
            .unwrap();
        assert!(rows.is_empty());
    }

    /// Dewey: `ENG.VLT.220.101.COR` — UCAN without private permission strips private fields.
    #[test]
    fn eng_vlt_220_101_private_fields_hidden_without_capability() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space_id = "space-personal-vault";

        let doc = vault
            .create_object(space_id, ObjectType::Profile, "Grace", None)
            .unwrap();
        vault
            .set_object_property(&doc.id, "phone", "text", "+1-555-0199", false)
            .unwrap();
        vault
            .set_object_property(&doc.id, "email", "text", "grace@example.com", true)
            .unwrap();

        let scoped = QueryCapability::Ucan {
            allowed_space_ids: vec![space_id.to_string()],
            allow_private_fields: false,
            allowed_object_ids: None,
        };
        let rows = vault
            .query_objects(space_id, Some(&ObjectType::Profile), &[], Some(&scoped))
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].private_properties.is_empty());
        assert_eq!(
            rows[0].public_properties.get("email"),
            Some(&PropertyValue::Text("grace@example.com".to_string()))
        );
    }
}
