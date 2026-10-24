use crate::error::InstalledSurfaceError;
use crate::space::{
    copy_public_properties, ensure_labeled_object, public_text, set_public_text, PERSONAL_SPACE,
};
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use tool_time_engine::create_radial_time_block;

pub const CALENDAR_STATUS_LABEL: &str = "synced:2";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEvent {
    pub event_id: String,
    pub title: String,
    pub start_minute_24h: u16,
    pub duration_minutes: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarSyncReport {
    pub synced: usize,
    pub status_label: String,
}

pub fn sample_calendar_events() -> Vec<CalendarEvent> {
    vec![
        CalendarEvent {
            event_id: "cal-deep-work".to_string(),
            title: "Deep work".to_string(),
            start_minute_24h: 540,
            duration_minutes: 90,
        },
        CalendarEvent {
            event_id: "cal-review".to_string(),
            title: "Weekly review".to_string(),
            start_minute_24h: 780,
            duration_minutes: 45,
        },
    ]
}

pub fn sync_calendar_sample(
    vault: &VaultManager,
    space_id: &str,
) -> Result<CalendarSyncReport, InstalledSurfaceError> {
    sync_google_calendar(vault, space_id, &sample_calendar_events())
}

pub fn sync_google_calendar(
    vault: &VaultManager,
    space_id: &str,
    events: &[CalendarEvent],
) -> Result<CalendarSyncReport, InstalledSurfaceError> {
    for event in events {
        let draft = create_radial_time_block(
            format!("draft-{}", event.event_id),
            space_id,
            &event.title,
            event.start_minute_24h,
            event.duration_minutes,
            false,
        );
        let object_id = ensure_labeled_object(
            vault,
            space_id,
            ObjectType::TimeBlock,
            &event.title,
            &format!("plg.gcl.evt.{}", event.event_id),
        )?;
        copy_public_properties(vault, &object_id, &draft.public_properties)?;
        set_public_text(
            vault,
            &object_id,
            "surface_key",
            &format!("plg.gcl.evt.{}", event.event_id),
        )?;
        set_public_text(vault, &object_id, "event_id", &event.event_id)?;
    }
    Ok(CalendarSyncReport {
        synced: events.len(),
        status_label: format!("synced:{}", events.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.GCL.610.201.DSK`
    #[test]
    fn plg_gcl_610_201_google_calendar_timeblock_sync() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let first = sync_calendar_sample(&vault, PERSONAL_SPACE).unwrap();
        let second = sync_calendar_sample(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(first.status_label, CALENDAR_STATUS_LABEL);
        assert_eq!(second.synced, 2);

        let blocks = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::TimeBlock),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(blocks.len(), 2);
        let deep_work = blocks
            .iter()
            .find(|block| public_text(block, "event_id") == Some("cal-deep-work"))
            .unwrap();
        assert_eq!(
            deep_work
                .public_properties
                .get("start_minute_24h")
                .and_then(PropertyValue::as_number),
            Some(540.0)
        );
        assert_eq!(
            deep_work
                .public_properties
                .get("duration_minutes")
                .and_then(PropertyValue::as_number),
            Some(90.0)
        );
        assert_eq!(public_text(deep_work, "label"), Some("Deep work"));
    }
}
