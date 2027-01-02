//! Scheduled and triggered agent runs (`AGT.CMD.210.204.DSK`, `AGT.CMD.220.201.DSK`, #145 Part A).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use central_plugin_sdk::{Host, HostError, ObjectQuery, ObjectSnapshot, SettingValue};
use chrono::{DateTime, Datelike, Local, NaiveTime, TimeZone, Timelike, Utc, Weekday};
use serde_json::{json, Value};

use super::hub::dispatch::TaskDispatcher;
use crate::assistant::AI_ENABLED;
use crate::voice::app::host_ctx::with_ai_host;

pub const SCHEDULE_TYPE: &str = "system/agent_schedule";
pub const TRIGGER_TYPE: &str = "system/agent_trigger";
pub const DEVICE_TYPE: &str = "system/device";
pub const ACCOUNT_SPACE: &str = "space-account";

pub const PROP_AGENT: &str = "schedule_agent";
pub const PROP_PROMPT: &str = "schedule_prompt";
pub const PROP_REPEAT: &str = "schedule_repeat";
pub const PROP_RUN_ON_DEVICE: &str = "schedule_run_on_device";
pub const PROP_NEXT_RUN: &str = "schedule_next_run";
pub const PROP_LAST_RUN: &str = "schedule_last_run";
pub const PROP_ENABLED: &str = "schedule_enabled";

pub const PROP_TRIGGER_WHEN: &str = "trigger_when";
pub const PROP_TRIGGER_WATCH_TYPE: &str = "trigger_watch_type";
pub const PROP_TRIGGER_WATCH_SPACE: &str = "trigger_watch_space";

pub const SETTING_THIS_DEVICE: &str = "schedule.this_device_id";

const TICK: Duration = Duration::from_secs(60);

/// Parsed cadence from **Repeat** (`daily 08:00`, `weekdays 08:00`, `every 2h`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepeatRule {
    Daily { hour: u32, minute: u32 },
    Weekdays { hour: u32, minute: u32 },
    EveryHours(u32),
}

/// Parse a repeat string; returns `None` when the text is empty or invalid.
pub fn parse_repeat(text: &str) -> Option<RepeatRule> {
    let raw = text.trim().to_lowercase();
    if raw.is_empty() {
        return None;
    }
    if let Some(rest) = raw.strip_prefix("daily ") {
        return parse_clock(rest).map(|(hour, minute)| RepeatRule::Daily { hour, minute });
    }
    if let Some(rest) = raw.strip_prefix("weekdays ") {
        return parse_clock(rest).map(|(hour, minute)| RepeatRule::Weekdays { hour, minute });
    }
    if let Some(rest) = raw.strip_prefix("every ") {
        let rest = rest.trim();
        if let Some(hours) = rest.strip_suffix('h') {
            let n: u32 = hours.trim().parse().ok()?;
            return (n > 0).then_some(RepeatRule::EveryHours(n));
        }
    }
    None
}

fn parse_clock(s: &str) -> Option<(u32, u32)> {
    let t = NaiveTime::parse_from_str(s.trim(), "%H:%M").ok()?;
    Some((t.hour(), t.minute()))
}

/// Next run instant at or after `from` for a rule.
pub fn next_run_after(rule: &RepeatRule, from: DateTime<Local>) -> DateTime<Local> {
    match rule {
        RepeatRule::EveryHours(h) => from + chrono::Duration::hours(i64::from(*h)),
        RepeatRule::Daily { hour, minute } => next_clock(from, *hour, *minute, |_| true),
        RepeatRule::Weekdays { hour, minute } => next_clock(from, *hour, *minute, |wd| {
            !matches!(wd, Weekday::Sat | Weekday::Sun)
        }),
    }
}

fn next_clock(
    from: DateTime<Local>,
    hour: u32,
    minute: u32,
    accept_day: impl Fn(Weekday) -> bool,
) -> DateTime<Local> {
    let mut day = from.date_naive();
    for _ in 0..370 {
        if accept_day(day.weekday()) {
            if let Some(dt) = day
                .and_hms_opt(hour, minute, 0)
                .and_then(|ndt| Local.from_local_datetime(&ndt).single())
            {
                if dt > from {
                    return dt;
                }
            }
        }
        day += chrono::Duration::days(1);
    }
    from + chrono::Duration::days(1)
}

pub fn format_next_run(dt: DateTime<Local>) -> String {
    dt.to_rfc3339()
}

pub fn parse_next_run(s: &str) -> Option<DateTime<Local>> {
    if s.trim().is_empty() {
        return None;
    }
    DateTime::parse_from_rfc3339(s.trim())
        .ok()
        .map(|dt| dt.with_timezone(&Local))
        .or_else(|| {
            s.trim()
                .parse::<i64>()
                .ok()
                .and_then(|ms| Utc.timestamp_millis_opt(ms).single())
                .map(|u| u.with_timezone(&Local))
        })
}

/// Whether a schedule should execute on this tick (`due` includes missed while offline).
pub fn schedule_due(
    enabled: bool,
    run_on_device: &str,
    this_device: &str,
    next_run: Option<DateTime<Local>>,
    now: DateTime<Local>,
) -> bool {
    enabled
        && !run_on_device.is_empty()
        && run_on_device == this_device
        && next_run.is_some_and(|nr| nr <= now)
}

#[derive(Default)]
pub struct TriggerBaseline {
    ready: bool,
    statuses: HashMap<String, String>,
}

impl TriggerBaseline {
    pub fn observe(&mut self, object_id: &str, status: &str) -> bool {
        if !self.ready {
            self.statuses
                .insert(object_id.to_string(), status.to_string());
            return false;
        }
        let prior = self.statuses.get(object_id).cloned();
        self.statuses
            .insert(object_id.to_string(), status.to_string());
        prior != Some(status.to_string())
    }

    pub fn mark_ready(&mut self) {
        self.ready = true;
    }
}

pub struct ScheduleEngine {
    dispatcher: TaskDispatcher,
    baseline: Mutex<TriggerBaseline>,
}

impl Default for ScheduleEngine {
    fn default() -> Self {
        Self {
            dispatcher: TaskDispatcher::new(),
            baseline: Mutex::new(TriggerBaseline::default()),
        }
    }
}

impl ScheduleEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self, host: &dyn Host, now: DateTime<Local>) -> Result<(), HostError> {
        if !ai_enabled(host) {
            return Ok(());
        }
        let this_device = resolve_this_device_id(host);
        self.run_due_schedules(host, &this_device, now)?;
        self.poll_triggers(host, &this_device)?;
        Ok(())
    }

    /// One missed run after wake when `next_run` lapsed while this device was offline.
    pub fn on_wake(&self, host: &dyn Host, now: DateTime<Local>) -> Result<(), HostError> {
        if !ai_enabled(host) {
            return Ok(());
        }
        let this_device = resolve_this_device_id(host);
        self.run_due_schedules(host, &this_device, now)?;
        Ok(())
    }

    fn run_due_schedules(
        &self,
        host: &dyn Host,
        this_device: &str,
        now: DateTime<Local>,
    ) -> Result<(), HostError> {
        let schedules = host.query(&ObjectQuery::of_type(SCHEDULE_TYPE).limit(500))?;
        for snap in schedules {
            if !schedule_enabled(&snap) {
                continue;
            }
            let run_on = text_prop(&snap, PROP_RUN_ON_DEVICE);
            let next = parse_next_run(&text_prop(&snap, PROP_NEXT_RUN));
            if !schedule_due(true, &run_on, this_device, next, now) {
                continue;
            }
            self.run_schedule_object(host, &snap, now)?;
        }
        Ok(())
    }

    fn run_schedule_object(
        &self,
        host: &dyn Host,
        snap: &ObjectSnapshot,
        now: DateTime<Local>,
    ) -> Result<(), HostError> {
        let agent_id = text_prop(snap, PROP_AGENT);
        let prompt = text_prop(snap, PROP_PROMPT);
        if agent_id.is_empty() || prompt.trim().is_empty() {
            return Ok(());
        }
        // Move Next run on first: a run that fails, or a schedule with no repeat, must not
        // call the provider again on every tick.
        let next = match parse_repeat(&text_prop(snap, PROP_REPEAT)) {
            Some(rule) => format_next_run(next_run_after(&rule, now)),
            None => String::new(),
        };
        if next != text_prop(snap, PROP_NEXT_RUN) {
            host.update_properties(&snap.id, [(PROP_NEXT_RUN.to_string(), json!(next))].into())?;
        }
        match self
            .dispatcher
            .run_scheduled(host, &snap.space_id, &agent_id, &prompt)
        {
            Ok(Some(run_id)) if !run_id.is_empty() => {
                host.update_properties(
                    &snap.id,
                    [(PROP_LAST_RUN.to_string(), json!(run_id))].into(),
                )?;
            }
            Ok(_) => {}
            // One failing schedule must not hold up the others.
            Err(e) => tracing::warn!(schedule = %snap.id, "scheduled agent run: {e}"),
        }
        Ok(())
    }

    fn poll_triggers(&self, host: &dyn Host, this_device: &str) -> Result<(), HostError> {
        let triggers = host.query(&ObjectQuery::of_type(TRIGGER_TYPE).limit(200))?;
        let mut baseline = self.baseline.lock().expect("baseline");
        for trig in triggers {
            if !schedule_enabled(&trig) {
                continue;
            }
            let run_on = text_prop(&trig, PROP_RUN_ON_DEVICE);
            if !run_on.is_empty() && run_on != this_device {
                continue;
            }
            let when = text_prop(&trig, PROP_TRIGGER_WHEN);
            let watch_type = text_prop(&trig, PROP_TRIGGER_WATCH_TYPE);
            let watch_space = text_prop(&trig, PROP_TRIGGER_WATCH_SPACE);
            if when.is_empty() || watch_type.is_empty() || watch_space.is_empty() {
                continue;
            }
            let q = ObjectQuery::of_type(&watch_type)
                .in_space(&watch_space)
                .limit(500);
            let rows = host.query(&q)?;
            for row in rows {
                let status = row
                    .properties
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let changed = baseline.observe(&row.id, status);
                if !baseline.ready {
                    continue;
                }
                let fire = match when.as_str() {
                    "status_changed" => changed && status == "Done",
                    "object_created" => false, // handled on create in a later pass
                    "property_changed" => changed,
                    _ => false,
                };
                if fire {
                    self.run_schedule_object(host, &trig, Local::now())?;
                }
            }
        }
        baseline.mark_ready();
        Ok(())
    }
}

static ENGINE: OnceLock<ScheduleEngine> = OnceLock::new();

pub fn engine() -> &'static ScheduleEngine {
    ENGINE.get_or_init(ScheduleEngine::new)
}

/// Minimal wake hook (#145; does not use plugin bento seam from #326).
pub fn spawn_schedule_loop() {
    static START: OnceLock<()> = OnceLock::new();
    START.get_or_init(|| {
        thread::spawn(|| {
            let mut woke = false;
            loop {
                thread::sleep(TICK);
                let _ = with_ai_host(|host| {
                    let now = Local::now();
                    if !woke {
                        engine().on_wake(host, now)?;
                        woke = true;
                    }
                    engine().tick(host, now)
                });
            }
        });
    });
}

pub fn ai_enabled(host: &dyn Host) -> bool {
    matches!(host.setting(AI_ENABLED), Some(SettingValue::Bool(true)))
}

pub fn resolve_this_device_id(host: &dyn Host) -> String {
    if let Some(SettingValue::Text(id)) = host.setting(SETTING_THIS_DEVICE) {
        if !id.is_empty() {
            return id;
        }
    }
    host.query(&ObjectQuery::of_type(DEVICE_TYPE).limit(50))
        .ok()
        .and_then(|rows| rows.first().map(|r| r.id.clone()))
        .unwrap_or_else(|| "device-self".into())
}

fn text_prop(snap: &ObjectSnapshot, key: &str) -> String {
    snap.properties
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn schedule_enabled(snap: &ObjectSnapshot) -> bool {
    snap.properties
        .get(PROP_ENABLED)
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

/// Summaries for Agents Central (`AGT.CMD.220.201.DSK`): `id|title|agent|next|device|on`.
pub fn schedules_summary(host: &dyn Host) -> Result<String, HostError> {
    let rows = host.query(&ObjectQuery::of_type(SCHEDULE_TYPE).limit(20))?;
    let mut parts = Vec::new();
    for row in rows {
        let on = schedule_enabled(&row);
        parts.push(format!(
            "{}|{}|{}|{}|{}|{}",
            row.id,
            row.title,
            text_prop(&row, PROP_AGENT),
            text_prop(&row, PROP_NEXT_RUN),
            text_prop(&row, PROP_RUN_ON_DEVICE),
            if on { "on" } else { "off" }
        ));
    }
    Ok(parts.join("\n"))
}

/// Device picker line for schedule objects (`AGT.CMD.210.204.DSK`).
pub fn device_picker_summary(host: &dyn Host, selected: &str) -> Result<String, HostError> {
    let devices = host
        .query(
            &ObjectQuery::of_type(DEVICE_TYPE)
                .in_space(ACCOUNT_SPACE)
                .limit(20),
        )
        .or_else(|_| host.query(&ObjectQuery::of_type(DEVICE_TYPE).limit(20)))?;
    let this = resolve_this_device_id(host);
    let mut parts = Vec::new();
    for dev in devices {
        let online = dev.id == this;
        parts.push(format!(
            "{}|{}|{}|{}",
            dev.id,
            dev.title,
            if online { "online" } else { "offline" },
            if dev.id == selected { "selected" } else { "" }
        ));
    }
    Ok(parts.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_repeat_patterns() {
        assert_eq!(
            parse_repeat("daily 08:00"),
            Some(RepeatRule::Daily { hour: 8, minute: 0 })
        );
        assert_eq!(
            parse_repeat("weekdays 08:30"),
            Some(RepeatRule::Weekdays {
                hour: 8,
                minute: 30
            })
        );
        assert_eq!(parse_repeat("every 2h"), Some(RepeatRule::EveryHours(2)));
    }

    #[test]
    fn schedule_due_respects_device() {
        let now = Local::now();
        let past = now - chrono::Duration::minutes(5);
        assert!(schedule_due(true, "device-a", "device-a", Some(past), now));
        assert!(!schedule_due(true, "device-b", "device-a", Some(past), now));
    }

    #[test]
    fn trigger_baseline_skips_startup() {
        let mut b = TriggerBaseline::default();
        assert!(!b.observe("t1", "To do"));
        assert!(!b.observe("t1", "Done"));
        b.mark_ready();
        assert!(b.observe("t1", "In progress"));
        assert!(b.observe("t1", "Done"));
    }
}
