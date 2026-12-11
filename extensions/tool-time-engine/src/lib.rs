use db_core::schema::pkm::time_block_schema;
use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId,
    Visibility,
};
use db_core::SchemaRegistry;

pub fn create_radial_time_block(
    block_id: impl Into<ObjectId>,
    space_id: impl Into<SpaceId>,
    label: &str,
    start_minute_24h: u16,
    duration_minutes: u16,
    billable: bool,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(
        block_id,
        space_id,
        ObjectType::TimeBlock,
        Visibility::Private,
    );
    doc.public_properties
        .insert("label".to_string(), PropertyValue::Text(label.to_string()));
    doc.public_properties.insert(
        "start_minute_24h".to_string(),
        PropertyValue::Number(f64::from(start_minute_24h % 1440)),
    );
    doc.public_properties.insert(
        "duration_minutes".to_string(),
        PropertyValue::Number(f64::from(duration_minutes)),
    );
    doc.public_properties
        .insert("billable".to_string(), PropertyValue::Boolean(billable));
    doc
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "tool-time-engine".to_string(),
        name: "24h Radial Time-Blocking Engine".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::Task, ObjectType::TimeBlock],
        allowed_emit_types: vec![ObjectType::TimeBlock],
        allowed_domains: vec![],
        required_packs: vec!["pack-freelance-ops".to_string()],
        required_ucan_capabilities: vec!["object/read".to_string(), "object/write".to_string()],
    }
}

/// Registers the built-in TimeBlock type on a space schema registry.
pub fn inject_time_block_schema(registry: &mut SchemaRegistry) -> db_core::TypeSchema {
    let schema = time_block_schema();
    registry.register(schema.clone());
    schema
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineBlock {
    pub id: String,
    pub label: String,
    pub start_minute_24h: u16,
    pub duration_minutes: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnscheduledTask {
    pub id: String,
    pub label: String,
    pub duration_minutes: u16,
    pub billable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledPlacement {
    pub task_id: String,
    pub label: String,
    pub start_minute_24h: u16,
    pub duration_minutes: u16,
    pub billable: bool,
}

/// Sample day for the TimelineView auto-scheduler.
/// Sleep fills 00:00–09:00 and Deep work fills 09:00–10:00, so the first free gap is 10:00.
pub fn sample_timeline_blocks() -> Vec<TimelineBlock> {
    vec![
        TimelineBlock {
            id: "sleep".to_string(),
            label: "Sleep".to_string(),
            start_minute_24h: 0,
            duration_minutes: 540,
        },
        TimelineBlock {
            id: "deep-work".to_string(),
            label: "Deep work".to_string(),
            start_minute_24h: 540,
            duration_minutes: 60,
        },
    ]
}

/// Billable task the scheduler should drop into the first open gap after Deep work.
pub fn sample_unscheduled_tasks() -> Vec<UnscheduledTask> {
    vec![UnscheduledTask {
        id: "client-call".to_string(),
        label: "Client call".to_string(),
        duration_minutes: 45,
        billable: true,
    }]
}

/// Packs each task into the earliest free gap on a 24-hour timeline. Tasks that do not fit are skipped.
pub fn auto_schedule(
    existing: &[TimelineBlock],
    tasks: &[UnscheduledTask],
) -> Vec<ScheduledPlacement> {
    let mut occupied = normalize_intervals(existing);
    let mut placed = Vec::new();
    for task in tasks {
        if task.duration_minutes == 0 || task.duration_minutes > 1440 {
            continue;
        }
        let Some(start) = first_gap(&occupied, task.duration_minutes) else {
            continue;
        };
        placed.push(ScheduledPlacement {
            task_id: task.id.clone(),
            label: task.label.clone(),
            start_minute_24h: start,
            duration_minutes: task.duration_minutes,
            billable: task.billable,
        });
        insert_interval(&mut occupied, start, task.duration_minutes);
    }
    placed
}

fn normalize_intervals(existing: &[TimelineBlock]) -> Vec<(u16, u16)> {
    let raw: Vec<(u16, u16)> = existing
        .iter()
        .filter(|block| block.duration_minutes > 0)
        .map(|block| {
            let start = block.start_minute_24h.min(1439);
            let end = start.saturating_add(block.duration_minutes).min(1440);
            (start, end)
        })
        .filter(|(start, end)| end > start)
        .collect();
    merge_intervals(raw)
}

fn merge_intervals(mut raw: Vec<(u16, u16)>) -> Vec<(u16, u16)> {
    raw.sort_by_key(|interval| interval.0);
    let mut merged: Vec<(u16, u16)> = Vec::new();
    for (start, end) in raw {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged
}

fn insert_interval(occupied: &mut Vec<(u16, u16)>, start: u16, duration: u16) {
    let end = start.saturating_add(duration).min(1440);
    occupied.push((start, end));
    let raw = std::mem::take(occupied);
    *occupied = merge_intervals(raw);
}

fn first_gap(occupied: &[(u16, u16)], duration: u16) -> Option<u16> {
    let mut cursor: u16 = 0;
    for &(start, end) in occupied {
        if start > cursor && start - cursor >= duration {
            return Some(cursor);
        }
        if end > cursor {
            cursor = end;
        }
    }
    if 1440u16.saturating_sub(cursor) >= duration {
        Some(cursor)
    } else {
        None
    }
}

/// Wall-clock billable timer. Elapsed time accumulates across pause/resume.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillableTimer {
    running: bool,
    accumulated_ms: i64,
    started_at_ms: Option<i64>,
}

impl Default for BillableTimer {
    fn default() -> Self {
        Self::new()
    }
}

impl BillableTimer {
    pub fn new() -> Self {
        Self {
            running: false,
            accumulated_ms: 0,
            started_at_ms: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn start(&mut self, now_ms: i64) {
        if self.running {
            return;
        }
        self.running = true;
        self.started_at_ms = Some(now_ms);
    }

    pub fn stop(&mut self, now_ms: i64) {
        if !self.running {
            return;
        }
        self.accumulated_ms = self.elapsed_ms(now_ms);
        self.started_at_ms = None;
        self.running = false;
    }

    pub fn elapsed_ms(&self, now_ms: i64) -> i64 {
        let mut total = self.accumulated_ms;
        if let Some(started) = self.started_at_ms {
            total += now_ms.saturating_sub(started);
        }
        total.max(0)
    }

    pub fn elapsed_seconds(&self, now_ms: i64) -> i64 {
        self.elapsed_ms(now_ms) / 1000
    }

    pub fn billable_minutes(&self, now_ms: i64) -> i64 {
        self.elapsed_seconds(now_ms) / 60
    }

    /// Compact topbar readout `m:ss`.
    pub fn pill_label(&self, now_ms: i64) -> String {
        let total = self.elapsed_seconds(now_ms).max(0);
        let minutes = total / 60;
        let seconds = total % 60;
        format!("{minutes}:{seconds:02}")
    }
}
