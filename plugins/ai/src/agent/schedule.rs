//! Scheduled agent runs and event triggers (`AGT.CMD.220.201.DSK`, `AGT.CMD.210.204.DSK`, #145).
//!
//! Schedules and Triggers are `pack` objects registered by the AI plugin. This module holds the
//! pure logic (parse Repeat, compute Next run, decide whether a tick runs on this device, match
//! vault changes for Triggers) and a [`Scheduler`] that reads the objects through the plugin's
//! [`Host`] and hands due work to a [`ScheduledRunner`]. The runner is #143's dispatcher; until it
//! lands the scheduler only keeps Next run current and runs nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use central_plugin_sdk::{
    serde_json::{json, Value},
    ContributedProperty, ContributedType, Host, HostError, ObjectQuery, ObjectSnapshot,
};
use chrono::{Datelike, Duration, NaiveDateTime, NaiveTime, Timelike, Weekday};

/// Plugin id the scheduler reads objects as (`Host::query_for_plugin`).
pub const PLUGIN_ID: &str = "central-plugin-ai";
pub const SCHEDULE_TYPE: &str = "system/schedule";
pub const TRIGGER_TYPE: &str = "system/trigger";

pub const PROP_AGENT: &str = "agent";
pub const PROP_PROMPT: &str = "prompt";
pub const PROP_REPEAT: &str = "repeat";
pub const PROP_RUN_ON_DEVICE: &str = "run_on_device";
pub const PROP_NEXT_RUN: &str = "next_run";
pub const PROP_LAST_RUN: &str = "last_run";
pub const PROP_ENABLED: &str = "enabled";
pub const PROP_WHEN: &str = "when";
pub const PROP_WATCH_TYPE: &str = "watch_type";
pub const PROP_WATCH_SPACE: &str = "watch_space";
pub const PROP_WATCH_VALUE: &str = "watch_value";

/// Stored format of Next run: local wall-clock time, minute precision.
pub const NEXT_RUN_FORMAT: &str = "%Y-%m-%dT%H:%M";

const WHEN_CREATED: &str = "Object created";
const WHEN_PROPERTY: &str = "Property changed";
const WHEN_STATUS: &str = "Status changed";

/// A device counts as online when it was seen within this many minutes.
pub const ONLINE_WINDOW_MINUTES: i64 = 5;

// ---------------------------------------------------------------------------
// Content model
// ---------------------------------------------------------------------------

/// Schedule and Trigger types (`pack`, suggested pack "AI plugin").
pub fn types() -> Vec<ContributedType> {
    vec![
        ContributedType::new(SCHEDULE_TYPE, "Schedule", "Schedules", "clock", "basic")
            .with_property_keys(keys(&[
                PROP_AGENT,
                PROP_PROMPT,
                PROP_REPEAT,
                PROP_RUN_ON_DEVICE,
                PROP_NEXT_RUN,
                PROP_LAST_RUN,
                PROP_ENABLED,
            ]))
            .with_opens_panel("agt.hq"),
        ContributedType::new(TRIGGER_TYPE, "Trigger", "Triggers", "zap", "basic")
            .with_property_keys(keys(&[
                PROP_AGENT,
                PROP_PROMPT,
                PROP_WHEN,
                PROP_WATCH_TYPE,
                PROP_WATCH_SPACE,
                PROP_WATCH_VALUE,
                PROP_RUN_ON_DEVICE,
                PROP_LAST_RUN,
                PROP_ENABLED,
            ]))
            .with_opens_panel("agt.hq"),
    ]
}

/// Properties of Schedule and Trigger (`pack`, plugin-registered).
pub fn properties() -> Vec<ContributedProperty> {
    vec![
        ContributedProperty::new(PROP_AGENT, "Agent", "objects")
            .with_description("The agent that does the work"),
        ContributedProperty::new(PROP_PROMPT, "Prompt", "long_text")
            .with_description("What the agent is asked to do on each run"),
        ContributedProperty::new(PROP_REPEAT, "Repeat", "text").with_description(
            "When it runs: daily 08:00, weekdays 08:00, or every 2h / every 30m",
        ),
        ContributedProperty::new(PROP_RUN_ON_DEVICE, "Run on device", "select")
            .with_description("Which of the owner's devices runs this work"),
        ContributedProperty::new(PROP_NEXT_RUN, "Next run", "date")
            .with_description("When it runs next; set by the app"),
        ContributedProperty::new(PROP_LAST_RUN, "Last run", "objects")
            .with_description("The Agent run the last run left"),
        ContributedProperty::new(PROP_ENABLED, "Enabled", "checkbox")
            .with_default(json!(true))
            .with_description("Whether it runs at all"),
        ContributedProperty::new(PROP_WHEN, "When", "select")
            .with_options(vec![
                WHEN_CREATED.to_string(),
                WHEN_PROPERTY.to_string(),
                WHEN_STATUS.to_string(),
            ])
            .with_description("Which vault change fires the Trigger"),
        ContributedProperty::new(PROP_WATCH_TYPE, "Watch type", "text")
            .with_description("Type key of the objects the Trigger watches"),
        ContributedProperty::new(PROP_WATCH_SPACE, "Watch Space", "text")
            .with_description("Space the Trigger watches; empty means the Trigger's own Space"),
        ContributedProperty::new(PROP_WATCH_VALUE, "Watch value", "text").with_description(
            "Property changed: key=value or key; Status changed: the new status. Empty matches any change",
        ),
    ]
}

fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|k| (*k).to_string()).collect()
}

// ---------------------------------------------------------------------------
// Repeat
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repeat {
    /// Every day at a time.
    Daily(NaiveTime),
    /// Monday to Friday at a time.
    Weekdays(NaiveTime),
    /// A fixed gap, at least one minute.
    Every(Duration),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    #[error("Repeat is empty")]
    EmptyRepeat,
    #[error("Repeat `{0}` isn't one of: daily 08:00, weekdays 08:00, every 2h, every 30m")]
    BadRepeat(String),
}

impl Repeat {
    pub fn parse(raw: &str) -> Result<Self, ScheduleError> {
        let text = raw.trim().to_ascii_lowercase();
        if text.is_empty() {
            return Err(ScheduleError::EmptyRepeat);
        }
        let bad = || ScheduleError::BadRepeat(raw.trim().to_string());
        let mut parts = text.split_whitespace();
        let head = parts.next().ok_or_else(bad)?;
        let arg = parts.next().ok_or_else(bad)?;
        if parts.next().is_some() {
            return Err(bad());
        }
        match head {
            "daily" => Ok(Self::Daily(parse_clock(arg).ok_or_else(bad)?)),
            "weekdays" => Ok(Self::Weekdays(parse_clock(arg).ok_or_else(bad)?)),
            "every" => {
                let (num, unit) = arg.split_at(arg.len().saturating_sub(1));
                let n: i64 = num.parse().map_err(|_| bad())?;
                if n <= 0 {
                    return Err(bad());
                }
                let gap = match unit {
                    "m" => Duration::minutes(n),
                    "h" => Duration::hours(n),
                    "d" => Duration::days(n),
                    _ => return Err(bad()),
                };
                Ok(Self::Every(gap))
            }
            _ => Err(bad()),
        }
    }

    /// First run strictly after `now`, at minute precision.
    pub fn next_after(&self, now: NaiveDateTime) -> NaiveDateTime {
        let now = truncate_minute(now);
        match self {
            Self::Every(gap) => now + *gap,
            Self::Daily(at) => {
                let today = now.date().and_time(*at);
                if today > now {
                    today
                } else {
                    today + Duration::days(1)
                }
            }
            Self::Weekdays(at) => {
                let mut day = now.date();
                loop {
                    let candidate = day.and_time(*at);
                    let weekday = !matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
                    if weekday && candidate > now {
                        return candidate;
                    }
                    day = day.succ_opt().expect("calendar has a next day");
                }
            }
        }
    }
}

fn parse_clock(raw: &str) -> Option<NaiveTime> {
    let (h, m) = raw.split_once(':')?;
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

fn truncate_minute(t: NaiveDateTime) -> NaiveDateTime {
    t.with_second(0)
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(t)
}

pub fn format_next_run(t: NaiveDateTime) -> String {
    t.format(NEXT_RUN_FORMAT).to_string()
}

pub fn parse_next_run(raw: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(raw.trim(), NEXT_RUN_FORMAT).ok()
}

// ---------------------------------------------------------------------------
// Schedule objects and the tick decision
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    pub id: String,
    pub space_id: String,
    pub title: String,
    pub agent_id: String,
    pub prompt: String,
    pub repeat: String,
    pub run_on_device: String,
    pub next_run: Option<NaiveDateTime>,
    pub last_run: String,
    pub enabled: bool,
}

impl Schedule {
    pub fn from_snapshot(snap: &ObjectSnapshot) -> Self {
        let p = &snap.properties;
        Self {
            id: snap.id.clone(),
            space_id: snap.space_id.clone(),
            title: snap.title.clone(),
            agent_id: text(p, PROP_AGENT),
            prompt: text(p, PROP_PROMPT),
            repeat: text(p, PROP_REPEAT),
            run_on_device: text(p, PROP_RUN_ON_DEVICE),
            next_run: parse_next_run(&text(p, PROP_NEXT_RUN)),
            last_run: text(p, PROP_LAST_RUN),
            enabled: flag(p, PROP_ENABLED, true),
        }
    }
}

/// What one tick does with one Schedule on this device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TickDecision {
    /// Switched off.
    Disabled,
    /// No Run on device picked yet; nothing runs anywhere.
    NoDevice,
    /// Another device runs it.
    OtherDevice,
    /// Repeat can't be read; nothing runs.
    Invalid(String),
    /// Next run was empty: store it, run nothing.
    SetNextRun(NaiveDateTime),
    /// Not due yet.
    NotDue,
    /// Due: run once, then store `next_run`. Runs missed while the device was off collapse into
    /// this one run.
    Run {
        due_at: NaiveDateTime,
        next_run: NaiveDateTime,
    },
}

pub fn decide_tick(schedule: &Schedule, this_device: &str, now: NaiveDateTime) -> TickDecision {
    if !schedule.enabled {
        return TickDecision::Disabled;
    }
    if schedule.run_on_device.trim().is_empty() {
        return TickDecision::NoDevice;
    }
    if schedule.run_on_device != this_device {
        return TickDecision::OtherDevice;
    }
    let repeat = match Repeat::parse(&schedule.repeat) {
        Ok(r) => r,
        Err(e) => return TickDecision::Invalid(e.to_string()),
    };
    match schedule.next_run {
        None => TickDecision::SetNextRun(repeat.next_after(now)),
        Some(due) if due <= now => TickDecision::Run {
            due_at: due,
            next_run: repeat.next_after(now),
        },
        Some(_) => TickDecision::NotDue,
    }
}

// ---------------------------------------------------------------------------
// Runner hook (#143 dispatcher)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOrigin {
    Schedule,
    Trigger { object_id: String },
}

/// One unattended run handed to the dispatcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledRunRequest {
    pub source_id: String,
    pub space_id: String,
    pub agent_id: String,
    pub prompt: String,
    pub origin: RunOrigin,
    /// Always true: nobody is there, so the policy gate (#141) must never auto-allow an `Outside`
    /// tool; such a call waits in Waiting on you.
    pub unattended: bool,
}

/// The dispatcher that runs an agent turn and returns the Agent run's object id, if one was left.
pub trait ScheduledRunner {
    fn run(&self, request: &ScheduledRunRequest) -> Result<Option<String>, String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickReport {
    pub schedule_id: String,
    pub decision: TickDecision,
    /// Agent run id, or the runner's error.
    pub outcome: Option<Result<Option<String>, String>>,
}

// ---------------------------------------------------------------------------
// Pending edits from Pepper HQ
// ---------------------------------------------------------------------------

/// A change the owner made in Pepper HQ, applied at the next host call (the plugin window holds
/// no host).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleEdit {
    SetEnabled {
        schedule_id: String,
        enabled: bool,
    },
    SetDevice {
        schedule_id: String,
        device_id: String,
    },
}

static PENDING_EDITS: Mutex<Vec<ScheduleEdit>> = Mutex::new(Vec::new());

pub fn queue_edit(edit: ScheduleEdit) {
    PENDING_EDITS.lock().expect("schedule edits").push(edit);
}

pub fn take_pending_edits() -> Vec<ScheduleEdit> {
    std::mem::take(&mut *PENDING_EDITS.lock().expect("schedule edits"))
}

pub fn apply_edits(host: &dyn Host, edits: &[ScheduleEdit]) -> Result<(), HostError> {
    for edit in edits {
        let (id, key, value) = match edit {
            ScheduleEdit::SetEnabled {
                schedule_id,
                enabled,
            } => (schedule_id, PROP_ENABLED, json!(enabled)),
            ScheduleEdit::SetDevice {
                schedule_id,
                device_id,
            } => (schedule_id, PROP_RUN_ON_DEVICE, json!(device_id)),
        };
        let mut props = BTreeMap::new();
        props.insert(key.to_string(), value);
        if matches!(edit, ScheduleEdit::SetDevice { .. }) {
            // A new device recomputes Next run from its own clock.
            props.insert(PROP_NEXT_RUN.to_string(), Value::Null);
        }
        match host.update_properties(id, props) {
            // The Schedule was deleted since the edit; drop it.
            Ok(()) | Err(HostError::NotFound(_)) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Scheduler
// ---------------------------------------------------------------------------

pub struct Scheduler {
    pub device_id: String,
}

impl Scheduler {
    pub fn new(device_id: impl Into<String>) -> Self {
        Self {
            device_id: device_id.into(),
        }
    }

    /// Every Schedule the plugin may read.
    pub fn schedules(&self, host: &dyn Host) -> Result<Vec<Schedule>, HostError> {
        Ok(host
            .query_for_plugin(PLUGIN_ID, &ObjectQuery::of_type(SCHEDULE_TYPE).limit(500))?
            .iter()
            .map(Schedule::from_snapshot)
            .collect())
    }

    /// One pass: apply queued Pepper HQ edits, then decide every Schedule. With no runner (before
    /// #143's dispatcher), due Schedules stay due and nothing is written for them.
    pub fn tick(
        &self,
        host: &dyn Host,
        runner: Option<&dyn ScheduledRunner>,
        now: NaiveDateTime,
    ) -> Result<Vec<TickReport>, HostError> {
        apply_edits(host, &take_pending_edits())?;
        let mut reports = Vec::new();
        for schedule in self.schedules(host)? {
            let decision = decide_tick(&schedule, &self.device_id, now);
            let mut outcome = None;
            match &decision {
                TickDecision::SetNextRun(next) => {
                    write(
                        host,
                        &schedule.id,
                        PROP_NEXT_RUN,
                        json!(format_next_run(*next)),
                    )?;
                }
                TickDecision::Run { next_run, .. } => {
                    if let Some(runner) = runner {
                        let request = ScheduledRunRequest {
                            source_id: schedule.id.clone(),
                            space_id: schedule.space_id.clone(),
                            agent_id: schedule.agent_id.clone(),
                            prompt: schedule.prompt.clone(),
                            origin: RunOrigin::Schedule,
                            unattended: true,
                        };
                        let result = runner.run(&request);
                        let mut props = BTreeMap::new();
                        props.insert(PROP_NEXT_RUN.to_string(), json!(format_next_run(*next_run)));
                        if let Ok(Some(run_id)) = &result {
                            props.insert(PROP_LAST_RUN.to_string(), json!(run_id));
                        }
                        host.update_properties(&schedule.id, props)?;
                        outcome = Some(result);
                    }
                }
                _ => {}
            }
            reports.push(TickReport {
                schedule_id: schedule.id,
                decision,
                outcome,
            });
        }
        Ok(reports)
    }
}

fn write(host: &dyn Host, id: &str, key: &str, value: Value) -> Result<(), HostError> {
    let mut props = BTreeMap::new();
    props.insert(key.to_string(), value);
    host.update_properties(id, props)
}

// ---------------------------------------------------------------------------
// Triggers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriggerWhen {
    ObjectCreated,
    PropertyChanged,
    StatusChanged,
}

impl TriggerWhen {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            WHEN_CREATED => Some(Self::ObjectCreated),
            WHEN_PROPERTY => Some(Self::PropertyChanged),
            WHEN_STATUS => Some(Self::StatusChanged),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trigger {
    pub id: String,
    pub space_id: String,
    pub agent_id: String,
    pub prompt: String,
    pub when: Option<TriggerWhen>,
    pub watch_type: String,
    pub watch_space: String,
    pub watch_value: String,
    pub run_on_device: String,
    pub enabled: bool,
}

impl Trigger {
    pub fn from_snapshot(snap: &ObjectSnapshot) -> Self {
        let p = &snap.properties;
        let watch_space = text(p, PROP_WATCH_SPACE);
        Self {
            id: snap.id.clone(),
            space_id: snap.space_id.clone(),
            agent_id: text(p, PROP_AGENT),
            prompt: text(p, PROP_PROMPT),
            when: TriggerWhen::parse(&text(p, PROP_WHEN)),
            watch_type: text(p, PROP_WATCH_TYPE),
            watch_space: if watch_space.is_empty() {
                snap.space_id.clone()
            } else {
                watch_space
            },
            watch_value: text(p, PROP_WATCH_VALUE),
            run_on_device: text(p, PROP_RUN_ON_DEVICE),
            enabled: flag(p, PROP_ENABLED, true),
        }
    }

    /// Property key whose change this Trigger cares about, if any.
    fn watched_key(&self) -> Option<&str> {
        match self.when {
            Some(TriggerWhen::StatusChanged) => Some("status"),
            Some(TriggerWhen::PropertyChanged) => {
                let key = self.watch_value.split('=').next().unwrap_or("").trim();
                (!key.is_empty()).then_some(key)
            }
            _ => None,
        }
    }

    fn wanted_value(&self) -> Option<&str> {
        let raw = match self.when {
            Some(TriggerWhen::StatusChanged) => self.watch_value.trim(),
            Some(TriggerWhen::PropertyChanged) => self.watch_value.split_once('=')?.1.trim(),
            _ => return None,
        };
        (!raw.is_empty()).then_some(raw)
    }
}

/// A change the watcher saw between two polls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultChange {
    Created {
        object_id: String,
    },
    PropertyChanged {
        object_id: String,
        key: String,
        new: String,
    },
}

/// Whether `change` fires `trigger` on this device.
pub fn trigger_fires(trigger: &Trigger, change: &VaultChange, this_device: &str) -> bool {
    if !trigger.enabled || trigger.run_on_device != this_device {
        return false;
    }
    match (&trigger.when, change) {
        (Some(TriggerWhen::ObjectCreated), VaultChange::Created { .. }) => true,
        (
            Some(TriggerWhen::PropertyChanged | TriggerWhen::StatusChanged),
            VaultChange::PropertyChanged { key, new, .. },
        ) => {
            let Some(watched) = trigger.watched_key() else {
                return matches!(trigger.when, Some(TriggerWhen::PropertyChanged));
            };
            watched == key && trigger.wanted_value().is_none_or(|want| want == new)
        }
        _ => false,
    }
}

/// Polls the objects each Trigger watches and reports changes since the last poll. The first poll
/// of a Trigger only records a baseline, so nothing fires on app start.
#[derive(Default)]
pub struct TriggerWatcher {
    /// trigger id → object id → property key → value as text.
    baselines: BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>,
}

impl TriggerWatcher {
    pub fn triggers(host: &dyn Host) -> Result<Vec<Trigger>, HostError> {
        Ok(host
            .query_for_plugin(PLUGIN_ID, &ObjectQuery::of_type(TRIGGER_TYPE).limit(500))?
            .iter()
            .map(Trigger::from_snapshot)
            .collect())
    }

    /// Changes for one Trigger since its last poll (empty on the first poll).
    pub fn poll(&mut self, trigger: &Trigger, objects: &[ObjectSnapshot]) -> Vec<VaultChange> {
        let current: BTreeMap<String, BTreeMap<String, String>> = objects
            .iter()
            .map(|o| {
                let props = o
                    .properties
                    .iter()
                    .map(|(k, v)| (k.clone(), value_text(v)))
                    .collect();
                (o.id.clone(), props)
            })
            .collect();
        let Some(before) = self.baselines.insert(trigger.id.clone(), current.clone()) else {
            return Vec::new();
        };
        let mut changes = Vec::new();
        for (id, props) in &current {
            match before.get(id) {
                None => changes.push(VaultChange::Created {
                    object_id: id.clone(),
                }),
                Some(old) => {
                    let keys: BTreeSet<&String> = props.keys().chain(old.keys()).collect();
                    for key in keys {
                        let new = props.get(key).cloned().unwrap_or_default();
                        if old.get(key).cloned().unwrap_or_default() != new {
                            changes.push(VaultChange::PropertyChanged {
                                object_id: id.clone(),
                                key: key.clone(),
                                new,
                            });
                        }
                    }
                }
            }
        }
        changes
    }

    /// One pass over every Trigger on this device: poll, match, and hand each firing to the
    /// runner. Without a runner, changes are still consumed (so they never fire late).
    pub fn tick(
        &mut self,
        host: &dyn Host,
        this_device: &str,
        runner: Option<&dyn ScheduledRunner>,
    ) -> Result<Vec<(String, VaultChange)>, HostError> {
        let mut fired = Vec::new();
        for trigger in Self::triggers(host)? {
            if !trigger.enabled
                || trigger.run_on_device != this_device
                || trigger.watch_type.is_empty()
            {
                continue;
            }
            let objects = host.query_for_plugin(
                PLUGIN_ID,
                &ObjectQuery::of_type(trigger.watch_type.clone())
                    .in_space(trigger.watch_space.clone())
                    .limit(1000),
            )?;
            for change in self.poll(&trigger, &objects) {
                if !trigger_fires(&trigger, &change, this_device) {
                    continue;
                }
                if let Some(runner) = runner {
                    let object_id = match &change {
                        VaultChange::Created { object_id }
                        | VaultChange::PropertyChanged { object_id, .. } => object_id.clone(),
                    };
                    let request = ScheduledRunRequest {
                        source_id: trigger.id.clone(),
                        space_id: trigger.space_id.clone(),
                        agent_id: trigger.agent_id.clone(),
                        prompt: trigger.prompt.clone(),
                        origin: RunOrigin::Trigger { object_id },
                        unattended: true,
                    };
                    if let Ok(Some(run_id)) = runner.run(&request) {
                        write(host, &trigger.id, PROP_LAST_RUN, json!(run_id))?;
                    }
                }
                fired.push((trigger.id.clone(), change));
            }
        }
        Ok(fired)
    }
}

// ---------------------------------------------------------------------------
// Devices
// ---------------------------------------------------------------------------

/// One of the owner's devices that can run scheduled work (`AGT.CMD.210.204.DSK`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub last_seen: Option<NaiveDateTime>,
}

impl DeviceInfo {
    pub fn online(&self, now: NaiveDateTime) -> bool {
        self.last_seen
            .is_some_and(|seen| now - seen <= Duration::minutes(ONLINE_WINDOW_MINUTES))
    }

    /// "Online", or "Last seen 3h ago" / "Never seen".
    pub fn presence(&self, now: NaiveDateTime) -> String {
        if self.online(now) {
            return "Online".into();
        }
        let Some(seen) = self.last_seen else {
            return "Never seen".into();
        };
        let gap = now - seen;
        if gap < Duration::hours(1) {
            format!("Last seen {}m ago", gap.num_minutes())
        } else if gap < Duration::days(1) {
            format!("Last seen {}h ago", gap.num_hours())
        } else {
            format!("Last seen {}d ago", gap.num_days())
        }
    }
}

/// This device's id for Run on device: `CENTRAL_DEVICE_ID`, else the host name.
pub fn this_device_id() -> String {
    if let Ok(id) = std::env::var("CENTRAL_DEVICE_ID") {
        if !id.trim().is_empty() {
            return id.trim().to_string();
        }
    }
    for var in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(name) = std::env::var(var) {
            if !name.trim().is_empty() {
                return name.trim().to_string();
            }
        }
    }
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "this-device".into())
}

/// Devices to offer in the picker: this device (online now), plus every other device a Schedule
/// already names (no presence yet; the shell's device list seam is a follow-up in #159).
pub fn known_devices(
    schedules: &[Schedule],
    this_device: &str,
    now: NaiveDateTime,
) -> Vec<DeviceInfo> {
    let mut out = vec![DeviceInfo {
        id: this_device.to_string(),
        name: format!("{this_device} (this device)"),
        last_seen: Some(now),
    }];
    let mut seen: BTreeSet<String> = BTreeSet::from([this_device.to_string()]);
    for s in schedules {
        let id = s.run_on_device.trim();
        if !id.is_empty() && seen.insert(id.to_string()) {
            out.push(DeviceInfo {
                id: id.to_string(),
                name: id.to_string(),
                last_seen: None,
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn text(props: &BTreeMap<String, Value>, key: &str) -> String {
    props.get(key).map(value_text).unwrap_or_default()
}

fn flag(props: &BTreeMap<String, Value>, key: &str, default: bool) -> bool {
    match props.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => matches!(s.as_str(), "true" | "yes" | "1"),
        _ => default,
    }
}

fn value_text(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(value_text).collect::<Vec<_>>().join(","),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, mo, d)
            .unwrap()
            .and_hms_opt(h, mi, 0)
            .unwrap()
    }

    fn schedule(repeat: &str, device: &str, next: Option<NaiveDateTime>) -> Schedule {
        Schedule {
            id: "s1".into(),
            space_id: "space".into(),
            title: "Sort mail".into(),
            agent_id: "agent-inbox".into(),
            prompt: "Sort my mail".into(),
            repeat: repeat.into(),
            run_on_device: device.into(),
            next_run: next,
            last_run: String::new(),
            enabled: true,
        }
    }

    #[test]
    fn repeat_parses_the_three_forms() {
        let eight = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        assert_eq!(Repeat::parse("daily 08:00"), Ok(Repeat::Daily(eight)));
        assert_eq!(
            Repeat::parse(" Weekdays 8:00 "),
            Ok(Repeat::Weekdays(eight))
        );
        assert_eq!(
            Repeat::parse("every 2h"),
            Ok(Repeat::Every(Duration::hours(2)))
        );
        assert_eq!(
            Repeat::parse("every 30m"),
            Ok(Repeat::Every(Duration::minutes(30)))
        );
        assert_eq!(Repeat::parse(""), Err(ScheduleError::EmptyRepeat));
        for bad in [
            "hourly",
            "daily 25:00",
            "every 0m",
            "every 2x",
            "daily 08:00 extra",
        ] {
            assert!(Repeat::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn next_after_rolls_daily_and_skips_weekends() {
        let daily = Repeat::parse("daily 08:00").unwrap();
        // Friday 2026-12-11.
        assert_eq!(
            daily.next_after(at(2026, 12, 11, 7, 59)),
            at(2026, 12, 11, 8, 0)
        );
        assert_eq!(
            daily.next_after(at(2026, 12, 11, 8, 0)),
            at(2026, 12, 12, 8, 0)
        );
        let weekdays = Repeat::parse("weekdays 08:00").unwrap();
        assert_eq!(
            weekdays.next_after(at(2026, 12, 11, 9, 0)),
            at(2026, 12, 14, 8, 0)
        );
        let every = Repeat::parse("every 2h").unwrap();
        assert_eq!(
            every.next_after(at(2026, 12, 11, 9, 30)),
            at(2026, 12, 11, 11, 30)
        );
    }

    #[test]
    fn tick_runs_only_on_its_device_and_collapses_missed_runs() {
        let now = at(2026, 12, 11, 12, 0);
        let due = schedule("every 1h", "deandra", Some(at(2026, 12, 11, 8, 0)));
        assert_eq!(
            decide_tick(&due, "deandra", now),
            TickDecision::Run {
                due_at: at(2026, 12, 11, 8, 0),
                next_run: at(2026, 12, 11, 13, 0),
            }
        );
        assert_eq!(decide_tick(&due, "laptop", now), TickDecision::OtherDevice);
        assert_eq!(
            decide_tick(&schedule("every 1h", "", None), "deandra", now),
            TickDecision::NoDevice
        );
        let fresh = schedule("daily 08:00", "deandra", None);
        assert_eq!(
            decide_tick(&fresh, "deandra", now),
            TickDecision::SetNextRun(at(2026, 12, 12, 8, 0))
        );
        let later = schedule("daily 08:00", "deandra", Some(at(2026, 12, 12, 8, 0)));
        assert_eq!(decide_tick(&later, "deandra", now), TickDecision::NotDue);
        let mut off = due.clone();
        off.enabled = false;
        assert_eq!(decide_tick(&off, "deandra", now), TickDecision::Disabled);
        assert!(matches!(
            decide_tick(&schedule("whenever", "deandra", None), "deandra", now),
            TickDecision::Invalid(_)
        ));
    }

    #[test]
    fn trigger_on_done_fires_once_per_change_and_not_on_start() {
        let mut snap = ObjectSnapshot::new("t1", "space", TRIGGER_TYPE, "Review done tasks");
        snap.properties.insert(PROP_WHEN.into(), json!(WHEN_STATUS));
        snap.properties
            .insert(PROP_WATCH_TYPE.into(), json!("task"));
        snap.properties
            .insert(PROP_WATCH_VALUE.into(), json!("Done"));
        snap.properties
            .insert(PROP_RUN_ON_DEVICE.into(), json!("deandra"));
        let trigger = Trigger::from_snapshot(&snap);
        assert_eq!(trigger.watch_space, "space");

        let task = |status: &str| {
            let mut t = ObjectSnapshot::new("task1", "space", "task", "Ship it");
            t.properties.insert("status".into(), json!(status));
            t
        };
        let mut watcher = TriggerWatcher::default();
        // App start: a task already Done fires nothing.
        assert!(watcher.poll(&trigger, &[task("Done")]).is_empty());
        let changes = watcher.poll(&trigger, &[task("In progress")]);
        assert!(!changes
            .iter()
            .any(|c| trigger_fires(&trigger, c, "deandra")));
        let changes = watcher.poll(&trigger, &[task("Done")]);
        assert_eq!(
            changes
                .iter()
                .filter(|c| trigger_fires(&trigger, c, "deandra"))
                .count(),
            1
        );
        // No change, no second firing.
        assert!(watcher.poll(&trigger, &[task("Done")]).is_empty());
        // Wrong device never fires.
        assert!(!changes.iter().any(|c| trigger_fires(&trigger, c, "laptop")));
    }

    #[test]
    fn device_presence_reads_online_and_last_seen() {
        let now = at(2026, 12, 11, 12, 0);
        let d = |m: i64| DeviceInfo {
            id: "d".into(),
            name: "d".into(),
            last_seen: Some(now - Duration::minutes(m)),
        };
        assert!(d(2).online(now));
        assert_eq!(d(2).presence(now), "Online");
        assert_eq!(d(30).presence(now), "Last seen 30m ago");
        assert_eq!(d(180).presence(now), "Last seen 3h ago");
        let never = DeviceInfo {
            id: "x".into(),
            name: "x".into(),
            last_seen: None,
        };
        assert_eq!(never.presence(now), "Never seen");
        let devices = known_devices(
            &[
                schedule("every 1h", "laptop", None),
                schedule("every 1h", "deandra", None),
            ],
            "deandra",
            now,
        );
        assert_eq!(devices.len(), 2);
        assert!(devices[0].online(now));
        assert!(!devices[1].online(now));
    }

    /// In-memory host holding Schedule objects.
    #[derive(Default)]
    struct VaultHost {
        objects: Mutex<Vec<ObjectSnapshot>>,
    }

    impl Host for VaultHost {
        fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
            Ok(self
                .objects
                .lock()
                .unwrap()
                .iter()
                .filter(|o| q.type_key.as_deref().is_none_or(|t| t == o.type_key))
                .cloned()
                .collect())
        }
        fn create_object(
            &self,
            _: &str,
            _: &str,
            _: BTreeMap<String, Value>,
        ) -> Result<String, HostError> {
            Err(HostError::Unsupported)
        }
        fn update_properties(
            &self,
            id: &str,
            props: BTreeMap<String, Value>,
        ) -> Result<(), HostError> {
            let mut objects = self.objects.lock().unwrap();
            let obj = objects
                .iter_mut()
                .find(|o| o.id == id)
                .ok_or_else(|| HostError::NotFound(id.into()))?;
            obj.properties.extend(props);
            Ok(())
        }
        fn setting(&self, _: &str) -> Option<central_plugin_sdk::SettingValue> {
            None
        }
        fn secret(&self, _: &str) -> Result<Option<String>, HostError> {
            Ok(None)
        }
        fn set_secret(&self, _: &str, _: &str) -> Result<(), HostError> {
            Ok(())
        }
        fn refresh(&self, _: central_plugin_sdk::Seam) {}
        fn open_panel(&self, _: &str) {}
        fn mcp_catalog(&self) -> Result<Vec<central_plugin_sdk::RegisteredMcpTool>, HostError> {
            Ok(Vec::new())
        }
        fn call_mcp(&self, _: &str, _: Value) -> Result<Value, HostError> {
            Ok(Value::Null)
        }
    }

    struct Recorder(Mutex<Vec<ScheduledRunRequest>>);

    impl ScheduledRunner for Recorder {
        fn run(&self, request: &ScheduledRunRequest) -> Result<Option<String>, String> {
            let mut seen = self.0.lock().unwrap();
            seen.push(request.clone());
            Ok(Some(format!("run-{}", seen.len())))
        }
    }

    fn schedule_object(id: &str, device: &str, next: &str) -> ObjectSnapshot {
        let mut o = ObjectSnapshot::new(id, "space", SCHEDULE_TYPE, id);
        o.properties.insert(PROP_AGENT.into(), json!("agent-inbox"));
        o.properties
            .insert(PROP_PROMPT.into(), json!("Sort my mail"));
        o.properties.insert(PROP_REPEAT.into(), json!("every 1h"));
        o.properties
            .insert(PROP_RUN_ON_DEVICE.into(), json!(device));
        o.properties.insert(PROP_NEXT_RUN.into(), json!(next));
        o
    }

    /// The queued-edit list is process-wide; tests that tick take turns.
    static TICK_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn scheduler_runs_due_work_here_links_the_run_and_moves_next_run() {
        let _turn = TICK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let host = VaultHost::default();
        host.objects.lock().unwrap().extend([
            schedule_object("here", "deandra", "2026-12-11T11:59"),
            schedule_object("there", "laptop", "2026-12-11T11:59"),
            schedule_object("fresh", "deandra", ""),
        ]);
        let now = at(2026, 12, 11, 12, 0);
        let scheduler = Scheduler::new("deandra");

        // Before #143's dispatcher: nothing runs and due work stays due.
        scheduler.tick(&host, None, now).unwrap();
        let next = |id: &str| {
            let objects = host.objects.lock().unwrap();
            let o = objects.iter().find(|o| o.id == id).unwrap();
            (
                text(&o.properties, PROP_NEXT_RUN),
                text(&o.properties, PROP_LAST_RUN),
            )
        };
        assert_eq!(next("here"), ("2026-12-11T11:59".into(), String::new()));
        assert_eq!(next("fresh").0, "2026-12-11T13:00");

        let runner = Recorder(Mutex::new(Vec::new()));
        let reports = scheduler.tick(&host, Some(&runner), now).unwrap();
        let ran = runner.0.lock().unwrap().clone();
        assert_eq!(ran.len(), 1, "only the schedule on this device runs");
        assert_eq!(ran[0].source_id, "here");
        assert!(
            ran[0].unattended,
            "scheduled runs never auto-allow Outside tools"
        );
        assert_eq!(next("here"), ("2026-12-11T13:00".into(), "run-1".into()));
        assert_eq!(next("there"), ("2026-12-11T11:59".into(), String::new()));
        assert!(reports
            .iter()
            .any(|r| r.schedule_id == "there" && r.decision == TickDecision::OtherDevice));

        // A second tick in the same minute runs nothing more.
        scheduler.tick(&host, Some(&runner), now).unwrap();
        assert_eq!(runner.0.lock().unwrap().len(), 1);
    }

    #[test]
    fn pepper_hq_edits_reach_the_vault_on_the_next_tick() {
        let _turn = TICK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let host = VaultHost::default();
        host.objects
            .lock()
            .unwrap()
            .push(schedule_object("s", "laptop", "2026-12-11T11:59"));
        queue_edit(ScheduleEdit::SetDevice {
            schedule_id: "s".into(),
            device_id: "deandra".into(),
        });
        queue_edit(ScheduleEdit::SetEnabled {
            schedule_id: "s".into(),
            enabled: false,
        });
        Scheduler::new("deandra")
            .tick(&host, None, at(2026, 12, 11, 12, 0))
            .unwrap();
        let objects = host.objects.lock().unwrap();
        let p = &objects[0].properties;
        assert_eq!(text(p, PROP_RUN_ON_DEVICE), "deandra");
        assert!(!flag(p, PROP_ENABLED, true));
        assert_eq!(
            text(p, PROP_NEXT_RUN),
            "",
            "a new device recomputes Next run once enabled"
        );
    }
}
