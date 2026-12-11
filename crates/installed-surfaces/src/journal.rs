use crate::error::InstalledSurfaceError;
use crate::space::{
    basic_layout, ensure_labeled_object, load_object, pack_cid, pack_signature, public_text,
    record_installed_pack, select_property, set_public_text, text_property, write_type_layout,
    PERSONAL_SPACE,
};
use db_core::{
    ObjectLayout, ObjectType, PackManifest, PropertyDefinition, PropertyKind, PropertyValue,
    TemplateSchema, TypeSchema, VaultError, VaultManager,
};
use std::collections::BTreeMap;

pub const JOURNAL_PACK_ID: &str = "pack-second-brain-journal";
pub const JOURNAL_STATUS_LABEL: &str =
    "injected:pack-second-brain-journal;templates:daily-log,weekly-review,source-note";

struct JournalTemplate {
    key: &'static str,
    title: &'static str,
    body: &'static str,
}

const TEMPLATES: &[JournalTemplate] = &[
    JournalTemplate {
        key: "daily-log",
        title: "Daily log",
        body: "# Daily log\n## Intention\n## Log\n## Grateful\n",
    },
    JournalTemplate {
        key: "weekly-review",
        title: "Weekly review",
        body: "# Weekly review\n## Wins\n## Stuck\n## Next\n",
    },
    JournalTemplate {
        key: "source-note",
        title: "Source note",
        body: "# Source note\n## Source\n## Extract\n## Link\n",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalInjection {
    pub template_object_ids: Vec<String>,
    pub status_label: String,
}

pub fn journal_pack_manifest(space_id: &str) -> PackManifest {
    PackManifest {
        pack_id: JOURNAL_PACK_ID.to_string(),
        name: "Second-Brain Journal".to_string(),
        version: "0.1.0".to_string(),
        description: "Journal entry type and daily, weekly, and source-note templates.".to_string(),
        cid: pack_cid(&[
            JOURNAL_PACK_ID,
            "0.1.0",
            "journal_entry",
            "daily-log",
            "weekly-review",
            "source-note",
        ]),
        author_pubkey: "central".to_string(),
        signature: pack_signature(JOURNAL_PACK_ID),
        types: vec![journal_schema()],
        views: Vec::new(),
        templates: TEMPLATES
            .iter()
            .map(|template| template_schema(template, space_id))
            .collect(),
        tools: Vec::new(),
        connectors: Vec::new(),
    }
}

pub fn inject_journal_pack(
    vault: &VaultManager,
    space_id: &str,
) -> Result<JournalInjection, InstalledSurfaceError> {
    let mut layout = basic_layout(
        "journal_entry",
        "Journal entry",
        "Journal entries",
        ObjectLayout::Basic,
        &["journal_template"],
        &["title", "journal_template", "entry_body", "journal_mood"],
    );
    write_type_layout(
        vault,
        space_id,
        &layout,
        &[
            text_property(space_id, "title", "Title"),
            select_property(
                space_id,
                "journal_template",
                "Template",
                &[
                    ("daily-log", "color-label-blue"),
                    ("weekly-review", "color-label-violet"),
                    ("source-note", "color-label-teal"),
                ],
            ),
            text_property(space_id, "entry_body", "Entry"),
            select_property(
                space_id,
                "journal_mood",
                "Mood",
                &[
                    ("Focused", "color-label-green"),
                    ("Neutral", "color-label-amber"),
                    ("Scattered", "color-label-orange"),
                ],
            ),
        ],
    )?;

    let mut template_object_ids = Vec::new();
    for template in TEMPLATES {
        let object_id = ensure_labeled_object(
            vault,
            space_id,
            ObjectType::Template,
            template.title,
            &format!("pck.jrn.template.{}", template.key),
        )?;
        set_public_text(vault, &object_id, "template_key", template.key)?;
        set_public_text(vault, &object_id, "entry_body", template.body)?;
        template_object_ids.push(object_id);
    }
    layout.template_ids = template_object_ids.clone();
    vault
        .seed_type_object_for_layout(space_id, &layout)
        .map_err(VaultError::from)?;
    if let Some(type_doc) = vault
        .type_object_by_key(space_id, "journal_entry")
        .map_err(VaultError::from)?
    {
        let ids = template_object_ids.clone();
        vault
            .apply_local(&type_doc.id, |managed| {
                managed.set_property(false, "template_ids", PropertyValue::Objects(ids.clone()))?;
                if let Some(first) = ids.first() {
                    managed.set_property(
                        false,
                        "default_template_id",
                        PropertyValue::Text(first.clone()),
                    )?;
                }
                Ok(())
            })
            .map_err(VaultError::from)?;
    }
    if vault
        .indexer()
        .schema_table_exists("type_layouts")
        .map_err(VaultError::from)?
    {
        vault
            .indexer()
            .upsert_type_layout(space_id, &layout)
            .map_err(VaultError::from)?;
    }
    record_installed_pack(vault, space_id, JOURNAL_PACK_ID)?;
    Ok(JournalInjection {
        template_object_ids,
        status_label: JOURNAL_STATUS_LABEL.to_string(),
    })
}

fn journal_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Custom("journal_entry".to_string()),
        display_name: "Journal entry".to_string(),
        description: "Second-brain journal entry.".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "title".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Entry title".to_string(),
            },
            PropertyDefinition {
                key: "journal_template".to_string(),
                kind: PropertyKind::Select(vec![
                    "daily-log".to_string(),
                    "weekly-review".to_string(),
                    "source-note".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Template key".to_string(),
            },
            PropertyDefinition {
                key: "entry_body".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: false,
                description: "Markdown body".to_string(),
            },
        ],
    }
}

fn template_schema(template: &JournalTemplate, _space_id: &str) -> TemplateSchema {
    let mut defaults = BTreeMap::new();
    defaults.insert(
        "journal_template".to_string(),
        PropertyValue::Select(template.key.to_string()),
    );
    defaults.insert(
        "entry_body".to_string(),
        PropertyValue::Text(template.body.to_string()),
    );
    TemplateSchema {
        template_id: format!("template-{}", template.key),
        name: template.title.to_string(),
        target_type: ObjectType::Custom("journal_entry".to_string()),
        default_public_properties: defaults,
        default_private_properties: BTreeMap::new(),
        initial_markdown_blocks: template.body.lines().map(str::to_string).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::PERSONAL_SPACE;
    use db_core::QueryCapability;

    /// Dewey: `PCK.JRN.110.201.DSK`
    #[test]
    fn pck_jrn_110_201_second_brain_journal_templates() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let first = inject_journal_pack(&vault, PERSONAL_SPACE).unwrap();
        let second = inject_journal_pack(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(first.status_label, JOURNAL_STATUS_LABEL);
        assert_eq!(first.template_object_ids, second.template_object_ids);
        assert_eq!(first.template_object_ids.len(), 3);

        let layout = vault
            .indexer()
            .get_type_layout(
                PERSONAL_SPACE,
                &ObjectType::Custom("journal_entry".to_string()),
            )
            .unwrap()
            .unwrap();
        assert_eq!(layout.template_ids, first.template_object_ids);

        let daily = load_object(&vault, &first.template_object_ids[0]).unwrap();
        assert_eq!(public_text(&daily, "template_key"), Some("daily-log"));
        assert!(public_text(&daily, "entry_body")
            .unwrap()
            .contains("# Daily log"));

        let templates = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Template),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(templates.len(), 3);
        let manifest = journal_pack_manifest(PERSONAL_SPACE);
        assert_eq!(manifest.templates.len(), 3);
        assert_eq!(manifest.templates[2].template_id, "template-source-note");
    }
}
