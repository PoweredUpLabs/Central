use db_core::schema::community::voting_topic_schema;
use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId,
    Visibility,
};
use db_core::SchemaRegistry;

pub fn record_topic_vote(doc: &mut ObjectDoc, is_upvote: bool) -> i64 {
    let key = if is_upvote { "upvotes" } else { "downvotes" };
    let current = doc
        .public_properties
        .get(key)
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64;
    let updated = current + 1;
    doc.public_properties
        .insert(key.to_string(), PropertyValue::Number(updated as f64));

    let up = doc
        .public_properties
        .get("upvotes")
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64;
    let down = doc
        .public_properties
        .get("downvotes")
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64;
    up - down
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "tool-community-engine".to_string(),
        name: "Decentralized Discourse & Voting Engine".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::VotingTopic],
        allowed_emit_types: vec![ObjectType::VotingTopic],
        allowed_domains: vec![],
        required_packs: Vec::new(),
        required_ucan_capabilities: vec!["object/read".to_string(), "object/write".to_string()],
    }
}

pub const ROADMAP_STAGES: [&str; 4] = ["RFC", "ActiveVote", "Ratified", "Archived"];

/// Registers the built-in VotingTopic type on a space schema registry.
pub fn inject_voting_topic_schema(registry: &mut SchemaRegistry) -> db_core::TypeSchema {
    let schema = voting_topic_schema();
    registry.register(schema.clone());
    schema
}

pub fn create_voting_topic(
    topic_id: impl Into<ObjectId>,
    space_id: impl Into<SpaceId>,
    title: &str,
    upvotes: i64,
    downvotes: i64,
    stage: &str,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(
        topic_id,
        space_id,
        ObjectType::VotingTopic,
        Visibility::Private,
    );
    doc.public_properties
        .insert("title".to_string(), PropertyValue::Text(title.to_string()));
    doc.public_properties
        .insert("upvotes".to_string(), PropertyValue::Number(upvotes as f64));
    doc.public_properties.insert(
        "downvotes".to_string(),
        PropertyValue::Number(downvotes as f64),
    );
    doc.public_properties.insert(
        "stage".to_string(),
        PropertyValue::Select(stage.to_string()),
    );
    doc
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadmapTopic {
    pub id: String,
    pub title: String,
    pub upvotes: i64,
    pub downvotes: i64,
    pub stage: String,
}

pub fn net_votes(topic: &RoadmapTopic) -> i64 {
    topic.upvotes - topic.downvotes
}

pub fn advance_stage(stage: &str) -> &'static str {
    match stage {
        "RFC" => "ActiveVote",
        "ActiveVote" => "Ratified",
        "Ratified" => "Archived",
        _ => "Archived",
    }
}

/// Groups topic titles under the roadmap columns, including empty stages.
pub fn mount_roadmap(topics: &[RoadmapTopic]) -> Vec<(&'static str, Vec<&str>)> {
    ROADMAP_STAGES
        .into_iter()
        .map(|stage| {
            let titles = topics
                .iter()
                .filter(|topic| topic.stage == stage)
                .map(|topic| topic.title.as_str())
                .collect();
            (stage, titles)
        })
        .collect()
}

/// ActiveVote topics ordered by net score, then title.
pub fn top_active_polls(topics: &[RoadmapTopic], limit: usize) -> Vec<RoadmapTopic> {
    let mut active: Vec<RoadmapTopic> = topics
        .iter()
        .filter(|topic| topic.stage == "ActiveVote")
        .cloned()
        .collect();
    active.sort_by(|left, right| {
        net_votes(right)
            .cmp(&net_votes(left))
            .then_with(|| left.title.cmp(&right.title))
    });
    active.truncate(limit);
    active
}

pub fn sample_topics() -> Vec<RoadmapTopic> {
    vec![
        RoadmapTopic {
            id: "topic-native-shell".to_string(),
            title: "Native shell".to_string(),
            upvotes: 12,
            downvotes: 2,
            stage: "ActiveVote".to_string(),
        },
        RoadmapTopic {
            id: "topic-wasm-smoke".to_string(),
            title: "Wasm smoke".to_string(),
            upvotes: 4,
            downvotes: 3,
            stage: "ActiveVote".to_string(),
        },
        RoadmapTopic {
            id: "topic-ship-time-tools".to_string(),
            title: "Ship time tools".to_string(),
            upvotes: 3,
            downvotes: 0,
            stage: "RFC".to_string(),
        },
    ]
}
