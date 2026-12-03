pub mod anytype;
pub mod community;
pub mod finance;
pub mod pkm;
pub mod system;

use crate::types::{ObjectDoc, ObjectType, PropertyKind, PropertyValue, TypeSchema};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchemaValidationError {
    #[error("unknown object type schema: {0}")]
    UnknownType(String),
    #[error("missing required property '{property}' on object type '{object_type}'")]
    MissingRequiredProperty {
        object_type: String,
        property: String,
    },
    #[error("invalid value type for property '{property}' on object type '{object_type}'")]
    InvalidPropertyKind {
        object_type: String,
        property: String,
    },
}

#[derive(Debug, Clone, Default)]
pub struct SchemaRegistry {
    schemas: BTreeMap<ObjectType, TypeSchema>,
}

impl SchemaRegistry {
    pub fn with_builtins() -> Self {
        let mut registry = Self {
            schemas: BTreeMap::new(),
        };
        for schema in builtin_schemas() {
            registry.register(schema);
        }
        registry
    }

    pub fn register(&mut self, schema: TypeSchema) {
        self.schemas.insert(schema.object_type.clone(), schema);
    }

    pub fn get(&self, object_type: &ObjectType) -> Option<&TypeSchema> {
        self.schemas.get(object_type)
    }

    pub fn all_schemas(&self) -> impl Iterator<Item = &TypeSchema> {
        self.schemas.values()
    }

    pub fn validate(&self, doc: &ObjectDoc) -> Result<(), SchemaValidationError> {
        let schema = self.schemas.get(&doc.object_type).ok_or_else(|| {
            SchemaValidationError::UnknownType(doc.object_type.canonical_name().to_string())
        })?;

        for prop_def in &schema.properties {
            let val_opt = doc
                .public_properties
                .get(&prop_def.key)
                .or_else(|| doc.private_properties.get(&prop_def.key));

            match val_opt {
                None => {
                    if prop_def.required {
                        return Err(SchemaValidationError::MissingRequiredProperty {
                            object_type: doc.object_type.canonical_name().to_string(),
                            property: prop_def.key.clone(),
                        });
                    }
                }
                Some(val) => {
                    if !matches_kind(val, &prop_def.kind) {
                        return Err(SchemaValidationError::InvalidPropertyKind {
                            object_type: doc.object_type.canonical_name().to_string(),
                            property: prop_def.key.clone(),
                        });
                    }
                }
            }
        }
        Ok(())
    }
}

fn matches_kind(value: &PropertyValue, kind: &PropertyKind) -> bool {
    match value {
        PropertyValue::MultiValueConflict(branches) => {
            branches.iter().all(|branch| matches_kind(branch, kind))
        }
        PropertyValue::Text(_) => matches!(kind, PropertyKind::Text),
        PropertyValue::Number(_) => matches!(kind, PropertyKind::Number),
        PropertyValue::Boolean(_) => matches!(kind, PropertyKind::Boolean),
        PropertyValue::DateTime(_) => matches!(kind, PropertyKind::DateTime),
        PropertyValue::Select(selected) => match kind {
            PropertyKind::Select(options) => options.is_empty() || options.contains(selected),
            PropertyKind::Text => true,
            _ => false,
        },
        PropertyValue::MultiSelect(items) => match kind {
            PropertyKind::MultiSelect(options) => {
                options.is_empty() || items.iter().all(|item| options.contains(item))
            }
            _ => false,
        },
        PropertyValue::Relation(_) | PropertyValue::Objects(_) => {
            matches!(kind, PropertyKind::Relation(_))
        }
        PropertyValue::CidAttachment(_) | PropertyValue::Files(_) => {
            matches!(kind, PropertyKind::CidAttachment)
        }
        PropertyValue::Url(_) | PropertyValue::Email(_) | PropertyValue::Phone(_) => {
            matches!(kind, PropertyKind::Text)
        }
    }
}

pub fn builtin_schemas() -> Vec<TypeSchema> {
    let mut schemas = vec![
        pkm::person_schema(),
        pkm::task_schema(),
        pkm::note_schema(),
        pkm::project_schema(),
        pkm::time_block_schema(),
        pkm::media_file_schema(),
        finance::transaction_schema(),
        finance::invoice_schema(),
        finance::receipt_schema(),
        community::user_schema(),
        community::event_ticket_schema(),
        community::show_log_schema(),
        community::voting_topic_schema(),
        system::agent_schema(),
        system::view_schema(),
        system::template_schema(),
        system::connector_schema(),
        system::pack_schema(),
        system::share_grant_schema(),
    ];
    schemas.extend(anytype::anytype_builtin_schemas());
    schemas
}
