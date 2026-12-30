use crate::types::{ObjectType, PropertyDefinition, PropertyKind, TypeSchema};

pub fn profile_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Profile,
        display_name: "Profile".to_string(),
        description: "A person or a bot, with private and public attributes".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "kind".to_string(),
                kind: PropertyKind::Select(vec!["Human".to_string(), "Bot".to_string()]),
                required: false,
                default_private: false,
                description: "Human or Bot".to_string(),
            },
            PropertyDefinition {
                key: "full_name".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Full display name".to_string(),
            },
            PropertyDefinition {
                key: "email".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: false,
                description: "Primary email address".to_string(),
            },
            PropertyDefinition {
                key: "phone".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: true,
                description: "Direct phone number".to_string(),
            },
            PropertyDefinition {
                key: "private_notes".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: true,
                description: "Private relationship notes".to_string(),
            },
            PropertyDefinition {
                key: "tax_id_ssn".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: true,
                description: "1099 Tax ID / EIN / SSN (strictly private)".to_string(),
            },
        ],
    }
}

pub fn task_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Task,
        display_name: "Task".to_string(),
        description: "Actionable work item with status, priority, and project property".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "title".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Task title".to_string(),
            },
            PropertyDefinition {
                key: "status".to_string(),
                kind: PropertyKind::Select(vec![
                    "Backlog".to_string(),
                    "InProgress".to_string(),
                    "Review".to_string(),
                    "Done".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Workflow stage".to_string(),
            },
            PropertyDefinition {
                key: "priority".to_string(),
                kind: PropertyKind::Select(vec![
                    "Low".to_string(),
                    "Medium".to_string(),
                    "High".to_string(),
                    "Urgent".to_string(),
                ]),
                required: false,
                default_private: false,
                description: "Task urgency".to_string(),
            },
            PropertyDefinition {
                key: "due_at".to_string(),
                kind: PropertyKind::DateTime,
                required: false,
                default_private: false,
                description: "Target completion timestamp".to_string(),
            },
            PropertyDefinition {
                key: "project_id".to_string(),
                kind: PropertyKind::Object(ObjectType::Project),
                required: false,
                default_private: false,
                description: "Parent project".to_string(),
            },
        ],
    }
}

pub fn note_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Note,
        display_name: "Note".to_string(),
        description: "Polymorphic block-tree document".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "title".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Note title".to_string(),
            },
            PropertyDefinition {
                key: "tags".to_string(),
                kind: PropertyKind::MultiSelect(vec![
                    "Research".to_string(),
                    "Procedure".to_string(),
                    "Journal".to_string(),
                    "Architecture".to_string(),
                ]),
                required: false,
                default_private: false,
                description: "Classification tags".to_string(),
            },
        ],
    }
}

pub fn project_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Project,
        display_name: "Project".to_string(),
        description: "Multi-task initiative and deliverable container".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "name".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Project title".to_string(),
            },
            PropertyDefinition {
                key: "status".to_string(),
                kind: PropertyKind::Select(vec![
                    "Planning".to_string(),
                    "Active".to_string(),
                    "Paused".to_string(),
                    "Completed".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Project status".to_string(),
            },
            PropertyDefinition {
                key: "lead_person_id".to_string(),
                kind: PropertyKind::Object(ObjectType::Profile),
                required: false,
                default_private: false,
                description: "Lead person".to_string(),
            },
        ],
    }
}

pub fn time_block_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::TimeBlock,
        display_name: "TimeBlock".to_string(),
        description: "24h radial clock time allocation block for freelance & deep work".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "label".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Time block activity label".to_string(),
            },
            PropertyDefinition {
                key: "start_minute_24h".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Start minute of day (0..1440)".to_string(),
            },
            PropertyDefinition {
                key: "duration_minutes".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Duration in minutes".to_string(),
            },
            PropertyDefinition {
                key: "billable".to_string(),
                kind: PropertyKind::Boolean,
                required: false,
                default_private: false,
                description: "Whether time block is billable to client".to_string(),
            },
            PropertyDefinition {
                key: "task_id".to_string(),
                kind: PropertyKind::Object(ObjectType::Task),
                required: false,
                default_private: false,
                description: "Associated Task".to_string(),
            },
        ],
    }
}

pub fn media_file_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::MediaFile,
        display_name: "MediaFile".to_string(),
        description: "Content-addressed binary asset wrapper with <20KB thumbnail".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "filename".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Original filename".to_string(),
            },
            PropertyDefinition {
                key: "mime_type".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "MIME content type".to_string(),
            },
            PropertyDefinition {
                key: "blob_cid".to_string(),
                kind: PropertyKind::CidAttachment,
                required: true,
                default_private: false,
                description: "32-byte BLAKE3 CID of full-resolution blob".to_string(),
            },
            PropertyDefinition {
                key: "thumbnail_cid".to_string(),
                kind: PropertyKind::CidAttachment,
                required: false,
                default_private: false,
                description: "32-byte BLAKE3 CID of <20KB preview thumbnail".to_string(),
            },
        ],
    }
}
