use std::time::Duration;

use super::{LocalModel, LocalRuntimeError, LocalRuntimeHealth};
use crate::agent::openai_compat::OpenAiCompatAdapter;

pub(crate) fn openai_models_url(base: &str) -> String {
    let base = base.trim_end_matches('/');
    format!("{base}/models")
}

pub(crate) fn probe_models(
    agent: &ureq::Agent,
    base_url: &str,
) -> (
    bool,
    LocalRuntimeHealth,
    Result<Vec<LocalModel>, LocalRuntimeError>,
) {
    let url = openai_models_url(base_url);
    match agent.get(&url).call() {
        Ok(resp) if resp.status() == 200 => {
            let body = resp
                .into_string()
                .map_err(|e| LocalRuntimeError::Http(e.to_string()));
            match body {
                Ok(text) => match parse_models_json(&text) {
                    Ok(models) => (true, LocalRuntimeHealth::Healthy, Ok(models)),
                    Err(e) => (
                        true,
                        LocalRuntimeHealth::Degraded,
                        Err(LocalRuntimeError::Http(e)),
                    ),
                },
                Err(e) => (true, LocalRuntimeHealth::Degraded, Err(e)),
            }
        }
        Ok(_) => (
            false,
            LocalRuntimeHealth::Unreachable,
            Err(LocalRuntimeError::Http("unexpected status".into())),
        ),
        Err(_) => (
            false,
            LocalRuntimeHealth::Unreachable,
            Err(LocalRuntimeError::Http("connection failed".into())),
        ),
    }
}

fn parse_models_json(text: &str) -> Result<Vec<LocalModel>, String> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("models json: {e}"))?;
    let data = v
        .get("data")
        .and_then(|d| d.as_array())
        .ok_or_else(|| "missing data array".to_string())?;
    Ok(data
        .iter()
        .filter_map(|row| {
            let id = row.get("id")?.as_str()?.to_string();
            Some(LocalModel {
                id,
                display_name: None,
            })
        })
        .collect())
}

#[allow(dead_code)]
pub(crate) fn default_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(500))
        .timeout_read(Duration::from_millis(500))
        .build()
}

#[allow(dead_code)]
pub(crate) fn _openai_adapter_for_runtime(base: &str) -> OpenAiCompatAdapter {
    OpenAiCompatAdapter::new(
        base,
        None,
        "local",
        crate::agent::presets::AuthHeaderStyle::Bearer,
    )
}
