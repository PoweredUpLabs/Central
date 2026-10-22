use crate::types::{ObjectType, PropertyDefinition, PropertyKind, TypeSchema};

pub fn user_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::User,
        display_name: "User".to_string(),
        description: "SubTerra community profile with cryptographically signed NTAG424 NFC tag UUID".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "handle".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Public SubTerra handle".to_string(),
            },
            PropertyDefinition {
                key: "ntag424_uid".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "7-byte NTAG424 DNA hardware UID (hex)".to_string(),
            },
            PropertyDefinition {
                key: "ntag424_signature".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Cryptographic signature over NTAG424 UID and user pubkey".to_string(),
            },
            PropertyDefinition {
                key: "role".to_string(),
                kind: PropertyKind::Select(vec![
                    "Member".to_string(),
                    "Artist".to_string(),
                    "Crew".to_string(),
                    "Authority".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "SubTerra Metro ACL role".to_string(),
            },
        ],
    }
}

pub fn event_ticket_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::EventTicket,
        display_name: "EventTicket".to_string(),
        description: "Solana compressed NFT (cNFT) event ticket metadata".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "event_name".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Show or event title".to_string(),
            },
            PropertyDefinition {
                key: "merkle_tree_pubkey".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Solana Bubblegum Merkle tree address".to_string(),
            },
            PropertyDefinition {
                key: "leaf_index".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "cNFT leaf index in Merkle tree".to_string(),
            },
            PropertyDefinition {
                key: "holder_user_id".to_string(),
                kind: PropertyKind::Relation(ObjectType::User),
                required: true,
                default_private: false,
                description: "Ticket owner User object".to_string(),
            },
            PropertyDefinition {
                key: "redeemed".to_string(),
                kind: PropertyKind::Boolean,
                required: false,
                default_private: false,
                description: "Whether scanned at venue gate via NTAG424 tap".to_string(),
            },
        ],
    }
}

pub fn show_log_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::ShowLog,
        display_name: "ShowLog".to_string(),
        description: "Live event attendance log and SubTerra Easter egg unlock record".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "venue".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Venue identifier".to_string(),
            },
            PropertyDefinition {
                key: "attended_at".to_string(),
                kind: PropertyKind::DateTime,
                required: true,
                default_private: false,
                description: "Check-in timestamp".to_string(),
            },
            PropertyDefinition {
                key: "easter_egg_code".to_string(),
                kind: PropertyKind::Text,
                required: false,
                default_private: false,
                description: "Unlocked hidden collectable identifier".to_string(),
            },
        ],
    }
}

pub fn voting_topic_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::VotingTopic,
        display_name: "VotingTopic".to_string(),
        description: "Axiom Project decentralized discourse and roadmap voting proposal".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "title".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Proposal title".to_string(),
            },
            PropertyDefinition {
                key: "upvotes".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Verified tally of upvotes".to_string(),
            },
            PropertyDefinition {
                key: "downvotes".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Verified tally of downvotes".to_string(),
            },
            PropertyDefinition {
                key: "stage".to_string(),
                kind: PropertyKind::Select(vec![
                    "RFC".to_string(),
                    "ActiveVote".to_string(),
                    "Ratified".to_string(),
                    "Archived".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Governance stage".to_string(),
            },
        ],
    }
}
