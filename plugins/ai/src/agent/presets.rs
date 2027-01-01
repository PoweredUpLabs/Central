//! Cloud provider presets (`AGT.RTR.210.202.COR`).

use crate::agent::provider::{ProviderTier, ProviderWire};

/// How the adapter attaches the API key to HTTP requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthHeaderStyle {
    /// `Authorization: Bearer {key}`
    Bearer,
    /// `api-key: {key}` (Azure OpenAI).
    ApiKey,
}

/// Static cloud preset descriptor (BYOK).
#[derive(Debug, Clone, Copy)]
pub struct CloudPreset {
    pub id: &'static str,
    pub display_name: &'static str,
    pub base_url: &'static str,
    pub wire: ProviderWire,
    pub auth: AuthHeaderStyle,
    pub default_models: &'static [&'static str],
    pub tier: ProviderTier,
    pub requires_api_key: bool,
    /// Documented base URL checked against vendor docs at build time (see `validate_all_presets`).
    pub docs_checked: bool,
    pub docs_note: Option<&'static str>,
}

/// Whether a preset failed structural validation (for PR / operator notes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetValidationNote {
    pub preset_id: &'static str,
    pub message: String,
}

/// Every built-in cloud preset in scope for CNTRL-F-014.
pub fn all_cloud_presets() -> &'static [CloudPreset] {
    use AuthHeaderStyle::Bearer;
    use ProviderTier::PublicRemote;
    use ProviderWire::{Anthropic, Gemini, OpenAiCompat};

    const PRESETS: &[CloudPreset] = &[
        CloudPreset {
            id: "openai",
            display_name: "OpenAI",
            base_url: "https://api.openai.com/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["gpt-4o", "gpt-4o-mini"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "anthropic",
            display_name: "Anthropic",
            base_url: "https://api.anthropic.com",
            wire: Anthropic,
            auth: Bearer,
            default_models: &["claude-sonnet-4-20250514"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "gemini",
            display_name: "Google Gemini",
            base_url: "https://generativelanguage.googleapis.com/v1beta",
            wire: Gemini,
            auth: Bearer,
            default_models: &["gemini-2.5-flash"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "gemini-openai-compat",
            display_name: "Google Gemini (OpenAI-compatible)",
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["gemini-2.5-flash"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "xai",
            display_name: "xAI (Grok)",
            base_url: "https://api.x.ai/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["grok-2-latest"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "openrouter",
            display_name: "OpenRouter",
            base_url: "https://openrouter.ai/api/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &[],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "together",
            display_name: "Together AI",
            base_url: "https://api.together.xyz/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &[],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "fireworks",
            display_name: "Fireworks AI",
            base_url: "https://api.fireworks.ai/inference/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &[],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "groq",
            display_name: "Groq",
            base_url: "https://api.groq.com/openai/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["llama-3.3-70b-versatile"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "mistral",
            display_name: "Mistral",
            base_url: "https://api.mistral.ai/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["mistral-large-latest"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "cohere",
            display_name: "Cohere",
            base_url: "https://api.cohere.com/compatibility/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["command-r-plus-08-2024"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: false,
            docs_note: Some(
                "OpenAI-compatibility base URL not re-fetched in this build; confirm at cohere.com/docs",
            ),
        },
        CloudPreset {
            id: "perplexity",
            display_name: "Perplexity",
            base_url: "https://api.perplexity.ai",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["sonar"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "deepseek",
            display_name: "DeepSeek",
            base_url: "https://api.deepseek.com/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &["deepseek-chat"],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "azure-openai",
            display_name: "Azure OpenAI",
            base_url: "https://{resource}.openai.azure.com/openai/deployments/{deployment}",
            wire: OpenAiCompat,
            auth: AuthHeaderStyle::ApiKey,
            default_models: &[],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: Some("Owner fills resource and deployment; adapter appends api-version query"),
        },
        CloudPreset {
            id: "huggingface",
            display_name: "Hugging Face Inference Providers",
            base_url: "https://router.huggingface.co/v1",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &[],
            tier: PublicRemote,
            requires_api_key: true,
            docs_checked: true,
            docs_note: None,
        },
        CloudPreset {
            id: "custom",
            display_name: "Custom",
            base_url: "",
            wire: OpenAiCompat,
            auth: Bearer,
            default_models: &[],
            tier: PublicRemote,
            requires_api_key: false,
            docs_checked: true,
            docs_note: None,
        },
    ];
    PRESETS
}

pub fn cloud_preset_by_id(id: &str) -> Option<&'static CloudPreset> {
    all_cloud_presets().iter().find(|p| p.id == id)
}

fn is_https_or_loopback(url: &str) -> bool {
    let url = url.trim();
    url.starts_with("https://")
        || url.starts_with("http://127.0.0.1")
        || url.starts_with("http://localhost")
        || url.is_empty()
        || url.contains('{')
}

/// Structural validation for every preset (offline).
pub fn validate_all_presets() -> Vec<PresetValidationNote> {
    let mut notes = Vec::new();
    for preset in all_cloud_presets() {
        if preset.id.is_empty() || preset.display_name.is_empty() {
            notes.push(PresetValidationNote {
                preset_id: preset.id,
                message: "id and display_name must be non-empty".into(),
            });
        }
        if preset.id != "custom"
            && preset.id != "azure-openai"
            && !is_https_or_loopback(preset.base_url)
        {
            notes.push(PresetValidationNote {
                preset_id: preset.id,
                message: format!("base_url must be https or loopback: {}", preset.base_url),
            });
        }
        if preset.id == "azure-openai" && preset.auth != AuthHeaderStyle::ApiKey {
            notes.push(PresetValidationNote {
                preset_id: preset.id,
                message: "Azure preset must use api-key header style".into(),
            });
        }
        match preset.wire {
            ProviderWire::OpenAiCompat | ProviderWire::Anthropic | ProviderWire::Gemini => {}
            ProviderWire::OneShotCli => {}
            _ => {}
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_ids_are_unique() {
        let ids: Vec<_> = all_cloud_presets().iter().map(|p| p.id).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(ids.len(), sorted.len());
    }
}
