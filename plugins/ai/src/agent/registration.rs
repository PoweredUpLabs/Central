//! Agent type pack registration and Space Agents sidebar (`PLG.AIX.110.201.COR`, `SHL.SPC.210.*`).

use std::collections::BTreeMap;

use central_plugin_sdk::{
    serde_json::json, ContributedProperty, ContributedType, Host, ObjectQuery, PluginError,
    SpaceSection, SpaceSectionRow, TypeRegistration,
};

use super::rules::{RULE_PROPERTY_KEYS, RULE_TYPE};
use super::run::{RunStatus, AGENT_RUN_PROPERTY_KEYS, AGENT_RUN_TYPE};
use super::schedule::{
    PROP_AGENT, PROP_ENABLED, PROP_LAST_RUN, PROP_NEXT_RUN, PROP_PROMPT, PROP_REPEAT,
    PROP_RUN_ON_DEVICE, PROP_TRIGGER_WATCH_SPACE, PROP_TRIGGER_WATCH_TYPE, PROP_TRIGGER_WHEN,
    SCHEDULE_TYPE, TRIGGER_TYPE,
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
            ContributedType::new(
                AGENT_RUN_TYPE,
                "Agent run",
                "Agent runs",
                "schedule",
                "basic",
            )
            .with_property_keys(AGENT_RUN_PROPERTY_KEYS.map(str::to_string).to_vec()),
            ContributedType::new(RULE_TYPE, "Rule", "Rules", "description", "note")
                .with_property_keys(RULE_PROPERTY_KEYS.map(str::to_string).to_vec()),
            ContributedType::new(SCHEDULE_TYPE, "Schedule", "Schedules", "schedule", "page")
                .with_property_keys(vec![
                    PROP_AGENT.into(),
                    PROP_PROMPT.into(),
                    PROP_REPEAT.into(),
                    PROP_RUN_ON_DEVICE.into(),
                    PROP_NEXT_RUN.into(),
                    PROP_LAST_RUN.into(),
                    PROP_ENABLED.into(),
                ]),
            ContributedType::new(TRIGGER_TYPE, "Trigger", "Triggers", "zap", "page")
                .with_property_keys(vec![
                    PROP_AGENT.into(),
                    PROP_PROMPT.into(),
                    PROP_RUN_ON_DEVICE.into(),
                    PROP_LAST_RUN.into(),
                    PROP_ENABLED.into(),
                    PROP_TRIGGER_WHEN.into(),
                    PROP_TRIGGER_WATCH_TYPE.into(),
                    PROP_TRIGGER_WATCH_SPACE.into(),
                ]),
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
            // Agent run (#141).
            ContributedProperty::new("run_agent", "run_agent", "text")
                .with_description("Agent that ran"),
            ContributedProperty::new("run_provider", "run_provider", "text")
                .with_description("Provider connector used"),
            ContributedProperty::new("provider_grantee", "provider_grantee", "text")
                .with_description("Provider grantee on Privacy & sharing; Undo needs it on"),
            ContributedProperty::new("run_model", "run_model", "text")
                .with_description("Model used"),
            ContributedProperty::new("run_status", "run_status", "select")
                .with_options(RunStatus::ALL.map(|s| s.as_str().to_string()).to_vec())
                .with_default(json!(RunStatus::Running.as_str()))
                .with_description("Where the run stands"),
            ContributedProperty::new("tool_calls", "tool_calls", "long_text")
                .with_private()
                .with_description("Tool calls, arguments without credentials, and changes"),
            ContributedProperty::new("changed_objects", "changed_objects", "long_text")
                .with_description("Objects the run created or changed"),
            ContributedProperty::new("approvals", "approvals", "long_text")
                .with_private()
                .with_description("Approval cards and the owner's answers"),
            ContributedProperty::new("tokens_used", "tokens_used", "number")
                .with_default(json!(0))
                .with_description("Tokens the run used"),
            ContributedProperty::new("run_conversation", "run_conversation", "text")
                .with_description("Conversation the run belongs to"),
            // Rule (#141).
            ContributedProperty::new("rule_text", "rule_text", "long_text")
                .with_description("The instruction agents follow"),
            ContributedProperty::new("rule_agent", "rule_agent", "text")
                .with_description("Agent the rule is for; empty means every agent"),
            ContributedProperty::new("task_agent", "task_agent", "text")
                .with_description("Agent assigned to run this task (#143)"),
            ContributedProperty::new("task_conversation", "task_conversation", "text")
                .with_description("Conversation the delegated task came from (#143)"),
            ContributedProperty::new("task_agent_run", "task_agent_run", "text")
                .with_description("Agent run that completed this delegated task (#143)"),
            // Schedule & trigger (#145).
            ContributedProperty::new(PROP_AGENT, PROP_AGENT, "text")
                .with_description("Agent that runs on this schedule or trigger"),
            ContributedProperty::new(PROP_PROMPT, PROP_PROMPT, "long_text")
                .with_description("Prompt sent to the agent each run"),
            ContributedProperty::new(PROP_REPEAT, PROP_REPEAT, "short_text")
                .with_description("Cadence: daily 08:00, weekdays 08:00, every 2h"),
            ContributedProperty::new(PROP_RUN_ON_DEVICE, PROP_RUN_ON_DEVICE, "select")
                .with_description("Device that runs this schedule or trigger"),
            ContributedProperty::new(PROP_NEXT_RUN, PROP_NEXT_RUN, "date")
                .with_description("Next scheduled run (app-set)"),
            ContributedProperty::new(PROP_LAST_RUN, PROP_LAST_RUN, "text")
                .with_description("Last Agent run object id"),
            ContributedProperty::new(PROP_ENABLED, PROP_ENABLED, "checkbox")
                .with_default(json!(true))
                .with_description("When off, the schedule or trigger is paused"),
            ContributedProperty::new(PROP_TRIGGER_WHEN, PROP_TRIGGER_WHEN, "select")
                .with_options(vec![
                    "object_created".into(),
                    "property_changed".into(),
                    "status_changed".into(),
                ])
                .with_description("What event fires the trigger"),
            ContributedProperty::new(PROP_TRIGGER_WATCH_TYPE, PROP_TRIGGER_WATCH_TYPE, "text")
                .with_description("Type key to watch"),
            ContributedProperty::new(PROP_TRIGGER_WATCH_SPACE, PROP_TRIGGER_WATCH_SPACE, "text")
                .with_description("Space id to watch"),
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
