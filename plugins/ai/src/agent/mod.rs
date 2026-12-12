//! Agent chat provider layer (`AGT.RTR.210.202.COR`, `AGT.RTR.210.203.COR`).
//!
//! One [`ProviderRegistry`] and one [`AgentProvider`] trait for cloud presets and local
//! runtimes.

pub mod acp;
pub mod anthropic;
pub mod children;
pub mod gemini;
pub mod grants_ui;
pub mod mcp_client;
pub mod oneshot;
pub mod openai_compat;
pub mod outside_servers;
pub mod pepper;
pub mod policy;
pub mod presets;
pub mod provider;
pub mod registration;
pub mod rules;
pub mod run;
pub mod runtime;
pub mod sse;
pub mod tool_loop;
pub mod types;

pub use presets::{
    all_cloud_presets, cloud_preset_by_id, validate_all_presets, AuthHeaderStyle, CloudPreset,
    PresetValidationNote,
};
pub use provider::{
    build_provider, AgentProvider, ProviderCapabilities, ProviderConnection, ProviderEntry,
    ProviderEvent, ProviderKind, ProviderRegistry, ProviderRequest, ProviderStream, ProviderTier,
    ProviderUsage, ProviderWire,
};
pub use runtime::{
    LocalModel, LocalRuntime, LocalRuntimeEndpoint, LocalRuntimeError, LocalRuntimeHealth,
    RuntimeRegistry,
};
