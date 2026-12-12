//! Agent type pack registration and Space Agents sidebar (`PLG.AIX.110.201.COR`, `SHL.SPC.210.*`).

use std::collections::BTreeMap;

use central_plugin_sdk::{
    serde_json::json, ContributedProperty, ContributedType, Host, ObjectQuery, PluginError,
    SpaceSection, SpaceSectionRow, TypeRegistration,
};

const AGENT_TYPE: &str = "system/agent";
const AGENT_PANEL: &str = "agt.hq";

pub struct AgentTypeRegistration;

impl TypeRegistration for AgentTypeRegistration {
    fn types(&self) -> Vec<ContributedType> {
        vec![
            ContributedType::new(AGENT_TYPE, "Agent", "Agents", "stars_filled", "profile")
                .with_property_keys(vec![
                    "system_prompt".to_string(),
                    "routing_preference".to_string(),
                    "temperature".to_string(),
                ])
                .with_opens_panel(AGENT_PANEL),
        ]
    }

    fn properties(&self) -> Vec<ContributedProperty> {
        vec![
            ContributedProperty::new("routing_preference", "routing_preference", "select")
                .with_options(vec![
                    "local_only".to_string(),
                    "cloud_only".to_string(),
                    "hybrid_local_first".to_string(),
                    "hybrid_cloud_first".to_string(),
                ])
                .with_default(json!("hybrid_local_first"))
                .with_description("Model routing preference"),
            ContributedProperty::new("system_prompt", "system_prompt", "long_text")
                .with_description("Base system instructions"),
            ContributedProperty::new("temperature", "temperature", "number")
                .with_default(json!(0.2))
                .with_description("Sampling temperature"),
            // Agent Hub (#143): who does a delegated Task, and the chat it came from. Both
            // can be set on any Task; with the plugin off they are hidden and values kept.
            ContributedProperty::new(crate::agent::hub::PROP_AGENT, "Agent", "objects")
                .with_description("The agent that does this task"),
            ContributedProperty::new(
                crate::agent::hub::PROP_CONVERSATION,
                "Conversation",
                "objects",
            )
            .with_description("The chat this task came from"),
        ]
    }
}

pub struct AgentsSpaceSection;

impl SpaceSection for AgentsSpaceSection {
    fn section_id(&self) -> &str {
        "agents"
    }

    fn title(&self) -> &str {
        "Agents"
    }

    fn header_dewey(&self) -> &str {
        "SHL.SPC.210.101.DSK"
    }

    fn row_dewey(&self) -> &str {
        "SHL.SPC.210.201.DSK"
    }

    fn add_dewey(&self) -> &str {
        "SHL.SPC.210.202.DSK"
    }

    fn rows(&self, host: &dyn Host, space_id: &str) -> Vec<SpaceSectionRow> {
        let Ok(docs) = host.query(
            &ObjectQuery::of_type(AGENT_TYPE)
                .in_space(space_id)
                .limit(200),
        ) else {
            return Vec::new();
        };
        docs.into_iter()
            .map(|snap| {
                SpaceSectionRow::new(
                    snap.id,
                    snap.title,
                    snap.properties
                        .get("routing_preference")
                        .and_then(|v| v.as_str())
                        .unwrap_or("hybrid_local_first"),
                )
            })
            .collect()
    }

    fn summary(&self, host: &dyn Host, space_id: &str) -> String {
        let rows = self.rows(host, space_id);
        if rows.is_empty() {
            return "0".to_string();
        }
        if rows.len() == 1 {
            return format!("1 · {}", rows[0].title);
        }
        format!("{} · {}", rows.len(), rows[0].title)
    }

    fn create(&self, host: &dyn Host, space_id: &str, title: &str) -> Result<String, PluginError> {
        let mut props = BTreeMap::new();
        props.insert("title".into(), json!(title));
        props.insert("routing_preference".into(), json!("hybrid_local_first"));
        props.insert("temperature".into(), json!(0.2));
        props.insert("status".into(), json!("Backlog"));
        host.create_object(space_id, AGENT_TYPE, props)
            .map_err(PluginError::from)
    }

    fn open_row(&self, host: &dyn Host, object_id: &str) -> Result<(), PluginError> {
        host.open_panel(AGENT_PANEL);
        let _ = object_id;
        Ok(())
    }
}
