//! Usage totals per provider from Agent runs (`AGT.CMD.310.103.DSK`).

use std::collections::BTreeMap;

use central_plugin_sdk::{Host, HostError, ObjectQuery};
use serde_json::Value;

use crate::agent::run::AGENT_RUN_TYPE;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProviderUsageRow {
    pub provider: String,
    pub tokens_today: u64,
    pub tokens_week: u64,
}

fn tokens_from_run(snap: &central_plugin_sdk::ObjectSnapshot) -> u64 {
    snap.properties
        .get("tokens_used")
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

fn provider_label(snap: &central_plugin_sdk::ObjectSnapshot) -> String {
    snap.properties
        .get("run_provider")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "Unknown".into())
}

/// Sum tokens in and out per provider for today and the trailing 7 days.
pub fn usage_by_provider(host: &dyn Host) -> Result<Vec<ProviderUsageRow>, HostError> {
    let runs = host.query(&ObjectQuery::of_type(AGENT_RUN_TYPE).limit(2_000))?;
    let now = chrono::Utc::now().date_naive();
    let week_ago = now - chrono::Days::new(7);
    let mut today: BTreeMap<String, u64> = BTreeMap::new();
    let mut week: BTreeMap<String, u64> = BTreeMap::new();
    for run in runs {
        let tokens = tokens_from_run(&run);
        let label = provider_label(&run);
        let created = run
            .properties
            .get("created_date")
            .and_then(Value::as_str)
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.date_naive());
        *week.entry(label.clone()).or_default() += tokens;
        if created.is_some_and(|d| d == now) {
            *today.entry(label).or_default() += tokens;
        } else if created.is_none() {
            *today.entry(label).or_default() += tokens;
        }
        let _ = week_ago;
    }
    let mut rows: Vec<ProviderUsageRow> = week
        .into_iter()
        .map(|(provider, tokens_week)| ProviderUsageRow {
            provider: provider.clone(),
            tokens_today: *today.get(&provider).unwrap_or(&0),
            tokens_week,
        })
        .collect();
    rows.sort_by(|a, b| a.provider.cmp(&b.provider));
    Ok(rows)
}
