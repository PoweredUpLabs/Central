use crate::types::{ObjectType, PropertyDefinition, PropertyKind, TypeSchema};

pub fn agent_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Agent,
        display_name: "Agent".to_string(),
        description:
            "First-class AI agent object (system/agent) with routing, tools, and memory scopes"
                .to_string(),
        properties: vec![
            PropertyDefinition {
                key: "name".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Agent persona name".to_string(),
            },
            PropertyDefinition {
                key: "system_prompt".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Base system instructions".to_string(),
            },
            PropertyDefinition {
                key: "routing_preference".to_string(),
                kind: PropertyKind::Select(vec![
                    "local_only".to_string(),
                    "cloud_only".to_string(),
                    "hybrid_local_first".to_string(),
                    "hybrid_cloud_first".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Model routing preference".to_string(),
            },
            PropertyDefinition {
                key: "temperature".to_string(),
                kind: PropertyKind::Number,
                required: false,
                default_private: false,
                description: "Sampling temperature".to_string(),
            },
        ],
    }
}

pub fn view_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::View,
        display_name: "View".to_string(),
        description: "Saved visual query object (system/view)".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "name".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "View display title".to_string(),
            },
            PropertyDefinition {
                key: "layout_mode".to_string(),
                kind: PropertyKind::Select(vec![
                    "kanban".to_string(),
                    "table".to_string(),
                    "timeline24h".to_string(),
                    "gallery".to_string(),
                    "double_entry_ledger".to_string(),
                    "receipt_inspector".to_string(),
                    "invoice_preview".to_string(),
                    "roadmap_voting".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Presentation layout mode".to_string(),
            },
        ],
    }
}

pub fn template_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Template,
        display_name: "Template".to_string(),
        description: "Pre-configured block tree and property set (system/template)".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "name".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Template name".to_string(),
            },
            PropertyDefinition {
                key: "target_type".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Object type instantiated by this template".to_string(),
            },
        ],
    }
}

pub fn connector_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Connector,
        display_name: "Connector".to_string(),
        description: "Sandboxed external API bridge with locally encrypted credentials".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "provider".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "External service name (SimpleFIN, Teller, Plaid, Gmail, GCal)"
                    .to_string(),
            },
            PropertyDefinition {
                key: "encrypted_oauth_token".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: true,
                description: "Locally encrypted API token (never leaves personal vault)"
                    .to_string(),
            },
        ],
    }
}

pub fn pack_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Pack,
        display_name: "Pack".to_string(),
        description: "Signed, content-addressed marketplace bundle".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "pack_id".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Unique pack slug".to_string(),
            },
            PropertyDefinition {
                key: "version".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Semantic version".to_string(),
            },
            PropertyDefinition {
                key: "manifest_cid".to_string(),
                kind: PropertyKind::CidAttachment,
                required: true,
                default_private: false,
                description: "BLAKE3 CID of the pack bundle".to_string(),
            },
        ],
    }
}

pub fn share_grant_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::ShareGrant,
        display_name: "ShareGrant".to_string(),
        description: "Two-way shared object projection and UCAN revocation record".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "object_id".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Shared ObjectId".to_string(),
            },
            PropertyDefinition {
                key: "target_space".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Recipient SpaceId".to_string(),
            },
            PropertyDefinition {
                key: "ucan_token_cid".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "CID of authorizing UCAN token".to_string(),
            },
        ],
    }
}
