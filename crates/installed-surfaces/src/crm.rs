use crate::error::InstalledSurfaceError;
use crate::space::{
    basic_layout, ensure_labeled_object, number_property, pack_cid, pack_signature, public_text,
    record_installed_pack, select_property, set_public_text, text_property, write_type_layout,
    PERSONAL_SPACE,
};
use db_core::{
    ObjectDoc, ObjectLayout, ObjectType, PackManifest, PropertyDefinition, PropertyKind,
    PropertyValue, SchemaRegistry, TypeSchema, VaultManager, Visibility,
};

pub const CRM_PACK_ID: &str = "pack-sovereign-crm";
pub const CRM_STATUS_LABEL: &str = "injected:pack-sovereign-crm;types:crm_account,crm_deal;pipeline:Lead|Qualified|Proposal|Won|Lost";

const PIPELINE: &[(&str, &str)] = &[
    ("Lead", "color-label-blue"),
    ("Qualified", "color-label-violet"),
    ("Proposal", "color-label-amber"),
    ("Won", "color-label-green"),
    ("Lost", "color-label-red"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrmInjection {
    pub status_label: String,
}

pub fn crm_pack_manifest(space_id: &str) -> PackManifest {
    let stages: Vec<String> = PIPELINE
        .iter()
        .map(|(name, _)| (*name).to_string())
        .collect();
    PackManifest {
        pack_id: CRM_PACK_ID.to_string(),
        name: "Sovereign CRM".to_string(),
        version: "0.1.0".to_string(),
        description: "Account and deal types with a stage pipeline for a Central Space."
            .to_string(),
        cid: pack_cid(&[
            CRM_PACK_ID,
            "0.1.0",
            "crm_account",
            "crm_deal",
            &stages.join("|"),
        ]),
        author_pubkey: "central".to_string(),
        signature: pack_signature(CRM_PACK_ID),
        types: vec![account_schema(), deal_schema(&stages)],
        views: vec![db_core::ViewProperties {
            view_id: "view-sovereign-crm-pipeline".to_string(),
            name: "CRM Pipeline".to_string(),
            space_id: space_id.to_string(),
            layout_mode: db_core::LegacyViewMode::Kanban,
            target_type: Some(ObjectType::Custom("crm_deal".to_string())),
            filters: Vec::new(),
            sorts: Vec::new(),
            group_by: Some("pipeline_stage".to_string()),
        }],
        templates: Vec::new(),
        tools: Vec::new(),
        connectors: Vec::new(),
    }
}

pub fn inject_sovereign_crm(
    vault: &VaultManager,
    space_id: &str,
) -> Result<CrmInjection, InstalledSurfaceError> {
    let manifest = crm_pack_manifest(space_id);
    let account = basic_layout(
        "crm_account",
        "Account",
        "Accounts",
        ObjectLayout::Profile,
        &["name"],
        &["name", "domain", "owner"],
    );
    write_type_layout(
        vault,
        space_id,
        &account,
        &[
            text_property(space_id, "name", "Name"),
            text_property(space_id, "domain", "Domain"),
            text_property(space_id, "owner", "Owner"),
        ],
    )?;
    let deal = basic_layout(
        "crm_deal",
        "Deal",
        "Deals",
        ObjectLayout::Task,
        &["pipeline_stage"],
        &["title", "pipeline_stage", "amount", "account_id"],
    );
    write_type_layout(
        vault,
        space_id,
        &deal,
        &[
            text_property(space_id, "title", "Title"),
            select_property(space_id, "pipeline_stage", "Pipeline stage", PIPELINE),
            number_property(space_id, "amount", "Amount"),
            db_core::RegisteredProperty {
                property_id: format!("{space_id}-prop-account_id"),
                space_id: space_id.to_string(),
                key: "account_id".to_string(),
                name: "Account".to_string(),
                format: db_core::PropertyFormat::Objects,
                icon_token: "extension".to_string(),
                options: Vec::new(),
                is_system: false,
            },
        ],
    )?;

    let view_id = ensure_labeled_object(
        vault,
        space_id,
        ObjectType::View,
        "CRM Pipeline",
        "pck.crm.pipeline",
    )?;
    set_public_text(vault, &view_id, "layout_mode", "kanban")?;
    set_public_text(vault, &view_id, "group_by", "pipeline_stage")?;
    set_public_text(vault, &view_id, "target_type", "crm_deal")?;
    set_public_text(
        vault,
        &view_id,
        "view_json",
        &serde_json::to_string(&manifest.views[0]).map_err(db_core::VaultError::from)?,
    )?;
    record_installed_pack(vault, space_id, CRM_PACK_ID)?;
    Ok(CrmInjection {
        status_label: CRM_STATUS_LABEL.to_string(),
    })
}

fn account_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Custom("crm_account".to_string()),
        display_name: "Account".to_string(),
        description: "Organization tracked by the Sovereign CRM pack.".to_string(),
        properties: vec![
            required_text("name", "Account name"),
            optional_text("domain", "Account domain"),
            optional_text("owner", "Account owner"),
        ],
    }
}

fn deal_schema(stages: &[String]) -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Custom("crm_deal".to_string()),
        display_name: "Deal".to_string(),
        description: "Pipeline deal injected by the Sovereign CRM pack.".to_string(),
        properties: vec![
            required_text("title", "Deal title"),
            PropertyDefinition {
                key: "pipeline_stage".to_string(),
                kind: PropertyKind::Select(stages.to_vec()),
                required: true,
                default_private: false,
                description: "Pipeline stage".to_string(),
            },
            PropertyDefinition {
                key: "amount".to_string(),
                kind: PropertyKind::Number,
                required: false,
                default_private: false,
                description: "Deal amount".to_string(),
            },
            PropertyDefinition {
                key: "account_id".to_string(),
                kind: PropertyKind::Object(ObjectType::Custom("crm_account".to_string())),
                required: false,
                default_private: false,
                description: "Related account".to_string(),
            },
        ],
    }
}

fn required_text(key: &str, description: &str) -> PropertyDefinition {
    PropertyDefinition {
        key: key.to_string(),
        kind: PropertyKind::Text,
        required: true,
        default_private: false,
        description: description.to_string(),
    }
}

fn optional_text(key: &str, description: &str) -> PropertyDefinition {
    PropertyDefinition {
        key: key.to_string(),
        kind: PropertyKind::Text,
        required: false,
        default_private: false,
        description: description.to_string(),
    }
}

#[cfg(test)]
fn test_vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    (dir, vault)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PCK.CRM.110.201.DSK`
    #[test]
    fn pck_crm_110_201_sovereign_crm_pack_injection() {
        let (_dir, vault) = test_vault();
        let first = inject_sovereign_crm(&vault, PERSONAL_SPACE).unwrap();
        let second = inject_sovereign_crm(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(first.status_label, CRM_STATUS_LABEL);
        assert_eq!(second.status_label, CRM_STATUS_LABEL);

        let spaces = vault.list_spaces().unwrap();
        let personal = spaces
            .iter()
            .find(|space| space.space_id == PERSONAL_SPACE)
            .unwrap();
        assert_eq!(
            personal
                .installed_packs
                .iter()
                .filter(|id| *id == CRM_PACK_ID)
                .count(),
            1
        );

        let stage = vault
            .indexer()
            .get_registered_property(PERSONAL_SPACE, "pipeline_stage")
            .unwrap()
            .unwrap();
        assert_eq!(
            stage
                .options
                .iter()
                .map(|option| option.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Lead", "Qualified", "Proposal", "Won", "Lost"]
        );

        let views = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::View),
                &[],
                Some(&db_core::QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(views.len(), 1);
        assert_eq!(public_text(&views[0], "group_by"), Some("pipeline_stage"));
        assert_eq!(public_text(&views[0], "target_type"), Some("crm_deal"));

        let manifest = crm_pack_manifest(PERSONAL_SPACE);
        let mut registry = SchemaRegistry::with_builtins();
        for schema in &manifest.types {
            registry.register(schema.clone());
        }
        let mut deal = ObjectDoc::new(
            "deal-1",
            PERSONAL_SPACE,
            ObjectType::Custom("crm_deal".to_string()),
            Visibility::Private,
        );
        deal.public_properties.insert(
            "title".to_string(),
            PropertyValue::Text("Example".to_string()),
        );
        deal.public_properties.insert(
            "pipeline_stage".to_string(),
            PropertyValue::Select("Lead".to_string()),
        );
        registry.validate(&deal).unwrap();
        deal.public_properties.insert(
            "pipeline_stage".to_string(),
            PropertyValue::Select("Nope".to_string()),
        );
        assert!(registry.validate(&deal).is_err());
    }
}
