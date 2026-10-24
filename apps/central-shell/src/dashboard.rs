//! Command Center and Space Overview bento (`CVS.DSH`).
//!
//! The Slint canvas in `ui/cvs-dsh.slint` renders these strings. Keep the
//! formatters here and the `.slint` bindings on the same rules.

/// Built-in bento widgets, in slot-router order before rotation.
pub const BUILTIN_WIDGETS: [&str; 5] = [
    "quick-capture",
    "today-schedule",
    "pinned-objects",
    "storage-health",
    "file-backup",
];

/// How a file sits in the backup census (`CVS.DSH.310.105.DSK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileBackupState {
    Stored,
    Sending,
    StorageLimited,
}

/// Counts of files in each backup state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileBackupCounts {
    pub stored: u32,
    pub sending: u32,
    pub storage_limited: u32,
}

/// Counts files that are stored, sending, or storage-limited.
pub fn count_file_backups(files: &[FileBackupState]) -> FileBackupCounts {
    let mut counts = FileBackupCounts::default();
    for file in files {
        match file {
            FileBackupState::Stored => counts.stored += 1,
            FileBackupState::Sending => counts.sending += 1,
            FileBackupState::StorageLimited => counts.storage_limited += 1,
        }
    }
    counts
}

/// `stored:N|sending:N|limited:N`
pub fn format_file_backup_counts(counts: &FileBackupCounts) -> String {
    format!(
        "stored:{}|sending:{}|limited:{}",
        counts.stored, counts.sending, counts.storage_limited
    )
}

/// Local vault storage reading used by `StorageHealthCard`.
pub fn format_storage_health(used_mb: i32, budget_mb: i32) -> String {
    let used = used_mb.max(0);
    let budget = budget_mb.max(0);
    let word = if budget == 0 {
        "unknown"
    } else if used >= budget {
        "full"
    } else if used.saturating_mul(100) >= budget.saturating_mul(80) {
        "tight"
    } else {
        "healthy"
    };
    format!("{word}|{used}/{budget}")
}

/// Responsive column count for the bento canvas. Breakpoints are 700px and 1000px.
///
/// The shell's narrow window still lays the canvas out near 580px because the
/// rails collapse but the card row keeps a minimum width, so 1 column starts
/// below 700px rather than a phone-sized 520px.
pub fn column_count(width_px: f32) -> u8 {
    if width_px < 700.0 {
        1
    } else if width_px < 1000.0 {
        2
    } else {
        3
    }
}

/// Columns follow the viewport unless Customize Layout locks 1, 2, or 3.
pub fn active_column_count(width_px: f32, customize: bool, layout_columns: i32) -> u8 {
    if customize && (1..=3).contains(&layout_columns) {
        layout_columns as u8
    } else {
        column_count(width_px)
    }
}

fn clamp_extra_slots(extra_slots: i32) -> i32 {
    extra_slots.clamp(0, 3)
}

/// Slot order after rotation, then any widgets added from the toolbar.
pub fn slot_order(rotation: i32, extra_slots: i32) -> Vec<String> {
    let len = BUILTIN_WIDGETS.len();
    let rot = rotation.rem_euclid(len as i32) as usize;
    let mut order: Vec<String> = (0..len)
        .map(|index| BUILTIN_WIDGETS[(index + rot) % len].to_string())
        .collect();
    for slot in 1..=clamp_extra_slots(extra_slots) {
        order.push(format!("added-slot-{slot}"));
    }
    order
}

/// `cols:N|slots:N|order:kind,kind`
pub fn format_dashboard_route(
    width_px: f32,
    customize: bool,
    layout_columns: i32,
    rotation: i32,
    extra_slots: i32,
) -> String {
    let order = slot_order(rotation, extra_slots);
    let cols = active_column_count(width_px, customize, layout_columns);
    format!(
        "cols:{cols}|slots:{}|order:{}",
        order.len(),
        order.join(",")
    )
}

/// `added:N` for the Add Widget toolbar.
pub fn format_added_widgets(extra_slots: i32) -> String {
    format!("added:{}", clamp_extra_slots(extra_slots))
}

/// `editing|cols:N|rotation:N` for Customize Dashboard Layout.
pub fn format_layout_editor(customize: bool, layout_columns: i32, rotation: i32) -> String {
    format!(
        "{}|cols:{}|rotation:{}",
        if customize { "editing" } else { "viewing" },
        layout_columns.clamp(0, 3),
        rotation.rem_euclid(5)
    )
}

/// Global Master Command Center status line.
pub fn format_command_center(
    active: bool,
    spaces: i32,
    priority: i32,
    collisions: i32,
    ai_status: &str,
    timeline: &str,
) -> String {
    format!(
        "{}|spaces:{spaces}|priority:{priority}|collisions:{collisions}|ai:{ai_status}|timeline:{timeline}",
        if active { "active" } else { "inactive" }
    )
}

/// Space Overview status line.
pub fn format_space_overview(active: bool, space_id: &str, space_name: &str) -> String {
    format!(
        "{}|id:{space_id}|name:{space_name}",
        if active { "active" } else { "inactive" }
    )
}

/// Quick capture card value. Empty draft result is `empty`.
pub fn format_quick_capture(note: &str) -> String {
    if note.is_empty() {
        "empty".to_string()
    } else {
        note.to_string()
    }
}

/// Today schedule card value.
pub fn format_schedule_items(count: i32) -> String {
    format!("items:{count}")
}

/// Pinned objects card value. A hidden id removes one visible pin.
pub fn format_pinned(total: i32, hidden_id: &str) -> String {
    let visible = if hidden_id.is_empty() {
        total
    } else {
        total - 1
    };
    format!("pins:{visible}|hidden:{hidden_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `CVS.DSH.010.001.DSK`
    #[test]
    fn cvs_dsh_010_001_route_packs_slots_across_widths() {
        assert_eq!(column_count(0.0), 1);
        assert_eq!(column_count(699.0), 1);
        assert_eq!(column_count(700.0), 2);
        assert_eq!(column_count(999.0), 2);
        assert_eq!(column_count(1000.0), 3);

        assert_eq!(active_column_count(1400.0, false, 1), 3);
        assert_eq!(active_column_count(1400.0, true, 2), 2);
        assert_eq!(active_column_count(400.0, true, 0), 1);

        assert_eq!(
            slot_order(0, 0),
            vec![
                "quick-capture",
                "today-schedule",
                "pinned-objects",
                "storage-health",
                "file-backup",
            ]
        );
        assert_eq!(
            slot_order(1, 0),
            vec![
                "today-schedule",
                "pinned-objects",
                "storage-health",
                "file-backup",
                "quick-capture",
            ]
        );
        assert_eq!(slot_order(5, 0), slot_order(0, 0));
        let with_extras = slot_order(0, 9);
        assert_eq!(with_extras.len(), 8);
        assert_eq!(with_extras[5], "added-slot-1");
        assert_eq!(with_extras[7], "added-slot-3");

        assert_eq!(
            format_dashboard_route(900.0, true, 2, 1, 1),
            "cols:2|slots:6|order:today-schedule,pinned-objects,storage-health,file-backup,quick-capture,added-slot-1"
        );
    }

    /// Dewey: `CVS.DSH.310.104.DSK`
    #[test]
    fn cvs_dsh_310_104_storage_health_thresholds() {
        assert_eq!(format_storage_health(0, 1024), "healthy|0/1024");
        assert_eq!(format_storage_health(819, 1024), "healthy|819/1024");
        assert_eq!(format_storage_health(820, 1024), "tight|820/1024");
        assert_eq!(format_storage_health(1024, 1024), "full|1024/1024");
        assert_eq!(format_storage_health(1100, 1024), "full|1100/1024");
        assert_eq!(format_storage_health(10, 0), "unknown|10/0");
        assert_eq!(format_storage_health(-4, 1024), "healthy|0/1024");
    }

    /// Dewey: `CVS.DSH.310.105.DSK`
    #[test]
    fn cvs_dsh_310_105_counts_stored_sending_and_storage_limited() {
        assert_eq!(count_file_backups(&[]), FileBackupCounts::default());
        let counts = count_file_backups(&[
            FileBackupState::Stored,
            FileBackupState::Sending,
            FileBackupState::Stored,
            FileBackupState::StorageLimited,
            FileBackupState::Sending,
            FileBackupState::StorageLimited,
            FileBackupState::StorageLimited,
        ]);
        assert_eq!(
            counts,
            FileBackupCounts {
                stored: 2,
                sending: 2,
                storage_limited: 3,
            }
        );
        assert_eq!(
            format_file_backup_counts(&counts),
            "stored:2|sending:2|limited:3"
        );
    }
}
