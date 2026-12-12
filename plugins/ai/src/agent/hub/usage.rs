//! Usage per provider (`AGT.CMD.310.103.DSK`): tokens in and out for today and the last
//! seven days, summed from #141's Agent runs. No cost estimate.

use std::collections::BTreeMap;

use central_plugin_sdk::{serde_json::Value, Host, HostError, ObjectQuery, ObjectSnapshot};
use chrono::{DateTime, Duration, TimeZone, Utc};

use super::{str_prop, AGENT_RUN_TYPE};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UsageRow {
    pub provider: String,
    pub today_in: u64,
    pub today_out: u64,
    pub week_in: u64,
    pub week_out: u64,
}

impl UsageRow {
    pub fn today_total(&self) -> u64 {
        self.today_in + self.today_out
    }
    pub fn week_total(&self) -> u64 {
        self.week_in + self.week_out
    }
}

/// Totals per provider, sorted by provider name. `now` decides "today" (UTC day) and
/// "last 7 days" (now minus seven days).
pub fn usage_totals(host: &dyn Host, now: DateTime<Utc>) -> Result<Vec<UsageRow>, HostError> {
    let runs = host.query(&ObjectQuery::of_type(AGENT_RUN_TYPE).limit(5000))?;
    Ok(sum_runs(&runs, now))
}

pub fn sum_runs(runs: &[ObjectSnapshot], now: DateTime<Utc>) -> Vec<UsageRow> {
    let today = now.date_naive();
    let week_start = now - Duration::days(7);
    let mut rows: BTreeMap<String, UsageRow> = BTreeMap::new();
    for run in runs {
        let p = &run.properties;
        let Some(at) = run_time(p) else { continue };
        if at < week_start || at > now {
            continue;
        }
        let provider = str_prop(p, "provider")
            .unwrap_or("Unknown provider")
            .to_string();
        let (tin, tout) = tokens(p);
        let row = rows.entry(provider.clone()).or_insert_with(|| UsageRow {
            provider,
            ..UsageRow::default()
        });
        row.week_in += tin;
        row.week_out += tout;
        if at.date_naive() == today {
            row.today_in += tin;
            row.today_out += tout;
        }
    }
    rows.into_values().collect()
}

/// Tokens in and out. A run that only has **Tokens used** counts it as out.
fn tokens(p: &BTreeMap<String, Value>) -> (u64, u64) {
    let n = |k: &str| p.get(k).and_then(number).unwrap_or(0);
    let tin = n("tokens_in");
    let tout = n("tokens_out");
    if tin == 0 && tout == 0 {
        (0, n("tokens_used"))
    } else {
        (tin, tout)
    }
}

fn number(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64().or_else(|| n.as_f64().map(|f| f.max(0.0) as u64)),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn run_time(p: &BTreeMap<String, Value>) -> Option<DateTime<Utc>> {
    for key in ["started_at", "created_at", "createdDate"] {
        match p.get(key) {
            Some(Value::String(s)) => {
                if let Ok(t) = DateTime::parse_from_rfc3339(s) {
                    return Some(t.with_timezone(&Utc));
                }
            }
            Some(Value::Number(n)) => {
                if let Some(ms) = n.as_i64() {
                    if let Some(t) = Utc.timestamp_millis_opt(ms).single() {
                        return Some(t);
                    }
                }
            }
            _ => {}
        }
    }
    None
}
