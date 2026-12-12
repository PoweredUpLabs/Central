//! Pepper HQ Schedules list and Run on device picker (`AGT.CMD.220.201.DSK`,
//! `AGT.CMD.210.204.DSK`, #145).
//!
//! The plugin window holds no [`Host`], so edits made here are queued with
//! [`schedule::queue_edit`] and written at the next host call (opening Pepper HQ again, or the
//! scheduler's next tick).

use std::collections::BTreeMap;
use std::rc::Rc;

use central_plugin_sdk::{Host, HostError, ObjectQuery};
use chrono::NaiveDateTime;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::agent::schedule::{
    self, format_next_run, DeviceInfo, Repeat, Schedule, ScheduleEdit, Scheduler,
};
use crate::agt_ui::{AgtScheduleBridge, AgtWorkspaceHost, DeviceRow, ScheduleRow};

const AGENT_TYPE: &str = "system/agent";

/// What Pepper HQ shows for scheduled work.
#[derive(Debug, Clone, Default)]
pub struct ScheduleView {
    pub schedules: Vec<Schedule>,
    /// Agent object id → title.
    pub agent_names: BTreeMap<String, String>,
    pub devices: Vec<DeviceInfo>,
    pub now: Option<NaiveDateTime>,
}

impl ScheduleView {
    /// Apply queued edits, then read Schedules, Agents and devices through the plugin's host.
    pub fn load(host: &dyn Host, this_device: &str, now: NaiveDateTime) -> Result<Self, HostError> {
        schedule::apply_edits(host, &schedule::take_pending_edits())?;
        let schedules = Scheduler::new(this_device).schedules(host)?;
        let agent_names = host
            .query(&ObjectQuery::of_type(AGENT_TYPE).limit(500))?
            .into_iter()
            .map(|a| (a.id, a.title))
            .collect();
        let devices = schedule::known_devices(&schedules, this_device, now);
        Ok(Self {
            schedules,
            agent_names,
            devices,
            now: Some(now),
        })
    }

    fn row(&self, s: &Schedule) -> ScheduleRow {
        let agent = self
            .agent_names
            .get(&s.agent_id)
            .cloned()
            .unwrap_or_else(|| {
                if s.agent_id.is_empty() {
                    "No agent".into()
                } else {
                    s.agent_id.clone()
                }
            });
        let next_run = match (&s.next_run, Repeat::parse(&s.repeat)) {
            (_, Err(_)) => "needs a valid Repeat".to_string(),
            (Some(t), _) => format_next_run(*t).replace('T', " "),
            (None, _) => "not set yet".to_string(),
        };
        ScheduleRow {
            id: s.id.as_str().into(),
            name: s.title.as_str().into(),
            agent: agent.into(),
            repeat: s.repeat.as_str().into(),
            next_run: next_run.into(),
            device: s.run_on_device.as_str().into(),
            enabled: s.enabled,
        }
    }
}

/// Fill Pepper HQ's Schedules list and device picker, and queue the owner's edits.
pub fn bind_schedules(window: &AgtWorkspaceHost, view: &ScheduleView) {
    let bridge = window.global::<AgtScheduleBridge>();
    let rows: Rc<VecModel<ScheduleRow>> = Rc::new(VecModel::from(
        view.schedules
            .iter()
            .map(|s| view.row(s))
            .collect::<Vec<_>>(),
    ));
    let now = view
        .now
        .unwrap_or_else(|| chrono::Local::now().naive_local());
    let devices: Vec<DeviceRow> = view
        .devices
        .iter()
        .map(|d| DeviceRow {
            id: d.id.as_str().into(),
            name: d.name.as_str().into(),
            online: d.online(now),
            presence: d.presence(now).into(),
        })
        .collect();
    bridge.set_enabled_total(enabled_total(&rows));
    bridge.set_schedules(ModelRc::from(rows.clone()));
    bridge.set_devices(ModelRc::from(Rc::new(VecModel::from(devices))));
    bridge.set_selected(0);

    let weak = window.as_weak();
    let toggle_rows = rows.clone();
    bridge.on_toggle_schedule(move |index| {
        let Some(mut row) = toggle_rows.row_data(index as usize) else {
            return;
        };
        row.enabled = !row.enabled;
        schedule::queue_edit(ScheduleEdit::SetEnabled {
            schedule_id: row.id.to_string(),
            enabled: row.enabled,
        });
        toggle_rows.set_row_data(index as usize, row);
        if let Some(window) = weak.upgrade() {
            window
                .global::<AgtScheduleBridge>()
                .set_enabled_total(enabled_total(&toggle_rows));
        }
    });

    let pick_rows = rows;
    bridge.on_pick_device(move |index, device_id: SharedString| {
        let Some(mut row) = pick_rows.row_data(index as usize) else {
            return;
        };
        if row.device == device_id {
            return;
        }
        row.device = device_id.clone();
        row.next_run = "set on that device".into();
        schedule::queue_edit(ScheduleEdit::SetDevice {
            schedule_id: row.id.to_string(),
            device_id: device_id.to_string(),
        });
        pick_rows.set_row_data(index as usize, row);
    });
}

fn enabled_total(rows: &VecModel<ScheduleRow>) -> i32 {
    rows.iter().filter(|r| r.enabled).count() as i32
}
