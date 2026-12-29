//! Agent Hub dashboard and delegation (`AGT.RUN.510.502.COR`, CNTRL-F-017 / #143).

pub mod bridge;
pub mod chat;
pub mod delegate;
pub mod dispatch;
pub mod dispatch_loop;
#[cfg(test)]
mod dispatch_tests;
pub mod fixture;
#[cfg(test)]
mod pages_tests;
pub mod runner;
pub mod usage;

pub const PLUGIN_ID: &str = "central-plugin-ai";
pub const SETTING_FRONT_DESK_AGENT: &str = "hub.front_desk_agent_id";
pub const AGENT_TASKS_QUERY_TITLE: &str = "Agent tasks";
pub const TASK_TYPE: &str = "task";

/// Property keys on delegated tasks (#143 decision 4).
pub const TASK_AGENT_KEY: &str = "task_agent";
pub const TASK_CONVERSATION_KEY: &str = "task_conversation";
pub const TASK_RUN_KEY: &str = "task_agent_run";
