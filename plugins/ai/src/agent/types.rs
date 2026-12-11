//! Agent object property model (moved from `db-core` in CNTRL-F-056 / #299).

use db_core::types::{ObjectId, SpaceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InferenceRoutePreference {
    LocalOnly,
    CloudOnly,
    HybridLocalFirst,
    HybridCloudFirst,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentProperties {
    pub agent_id: ObjectId,
    pub name: String,
    pub system_prompt: String,
    pub routing_preference: InferenceRoutePreference,
    pub local_model_id: String,
    pub cloud_model_id: String,
    pub temperature: f32,
    pub mcp_tool_grants: Vec<String>,
    pub scoped_spaces: Vec<SpaceId>,
    pub active_thread_ids: Vec<ObjectId>,
}
