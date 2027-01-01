//! Command Center and Space Overview bento (`SHL.BNT`).
//!
//! The Slint canvas in `ui/shl-bnt.slint` renders these strings. Keep the
//! formatters here and the `.slint` bindings on the same rules. The data itself comes
//! from [`ui_bridge::dashboard_data`]; [`wire_dashboard`] feeds it to the canvas.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use db_core::{QueryCapability, VaultManager};
use slint::ComponentHandle;
use ui_bridge::dashboard_data::{
    file_backup, load_layout, save_layout, vault_storage, DashboardLayout, DashboardScope,
    FileBackup, StorageHealth,
};

/// Built-in bentos, in slot-router order before rotation.
pub use ui_bridge::dashboard_data::BUILTIN_BENTOS;

use crate::{CentralShell, CentralUiBridge, ShlBnt};

/// Pin-to is paused until epic #1150 lands; keep `pinned-objects` out of the live grid.
pub const PIN_TO_ENABLED: bool = false;

/// Hooks `ShlBnt.refresh-routes` so slot rotation and added bentos stay in sync.
pub fn wire_dashboard_routing(window: &CentralShell) {
    let dash = window.global::<ShlBnt>();
    refresh_routed_slots(&dash);
    let refresh_window = window.as_weak();
    dash.on_refresh_routes(move || {
        if let Some(window) = refresh_window.upgrade() {
            refresh_routed_slots(&window.global::<ShlBnt>());
        }
    });
}

/// Pushes `dashboard::slot_order` into the `ShlBnt` routed-slot properties.
pub fn refresh_routed_slots(dash: &ShlBnt) {
    let order = slot_order_with_pin(
        dash.get_rotation(),
        dash.get_extra_slots(),
        dash.get_pin_to_enabled(),
    );
    let builtins: Vec<&str> = order
        .iter()
        .map(String::as_str)
        .filter(|id| !id.starts_with("added-slot"))
        .collect();
    let at =
        |index: usize| -> slint::SharedString { builtins.get(index).copied().unwrap_or("").into() };
    dash.set_routed_slot_0(at(0));
    dash.set_routed_slot_1(at(1));
    dash.set_routed_slot_2(at(2));
    dash.set_routed_slot_3(at(3));
    dash.set_routed_slot_4(at(4));
    dash.set_routed_order(order.join(",").into());
    dash.set_bento_default_min_height(BENTO_CARD_MIN_HEIGHT_PX as f32);
    let today_rows = if dash.get_pin_to_enabled() { 5 } else { 10 };
    dash.set_today_min_height(bento_span_px(today_rows) as f32);
}

/// Resting min-height for bentos that are not Today (`SHL.BNT`, Figma 4038:34483).
pub const BENTO_CARD_MIN_HEIGHT_PX: i32 = 168;

/// Figma bento grid row span: `n * 64px - 8px` gap (`SHL.BNT.010.002`, frames 1762:4 / 1762:1431).
pub fn bento_span_px(rows: u32) -> i32 {
    i32::try_from(rows).unwrap_or(i32::MAX) * 64 - 8
}

/// How often the canvas is checked for a layout change or for having been opened.
/// `shl-bnt.slint` has no callback for either.
const WATCH_TICK: Duration = Duration::from_millis(500);
/// How long storage and file counts stay on an open dashboard before a recount.
const COUNTS_MAX_AGE: Duration = Duration::from_secs(30);

/// The layout settings `shl-bnt.slint` has today: a column lock, a rotation of the
/// built-in order, and up to three added slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LayoutControls {
    columns: i32,
    rotation: i32,
    extra_slots: i32,
}

impl LayoutControls {
    fn read(dash: &ShlBnt) -> Self {
        Self {
            columns: dash.get_layout_columns(),
            rotation: dash.get_rotation(),
            extra_slots: dash.get_extra_slots(),
        }
    }

    fn show(self, dash: &ShlBnt) {
        dash.set_layout_columns(self.columns);
        dash.set_rotation(self.rotation);
        dash.set_extra_slots(self.extra_slots);
    }

    fn to_layout(self) -> DashboardLayout {
        DashboardLayout::showing(
            slot_order(self.rotation, self.extra_slots),
            u8::try_from(self.columns).ok(),
        )
    }

    /// The closest this canvas can show; an order that isn't a rotation starts at 0.
    fn from_layout(layout: &DashboardLayout) -> Self {
        let ids: Vec<&str> = layout
            .visible_ids()
            .filter(|id| pin_to_live(id, PIN_TO_ENABLED))
            .collect();
        let (built_in, added): (Vec<&str>, Vec<&str>) =
            ids.into_iter().partition(|id| BUILTIN_BENTOS.contains(id));
        let rotation_span = if PIN_TO_ENABLED {
            BUILTIN_BENTOS.len() as i32
        } else {
            4
        };
        let rotation = (0..rotation_span)
            .find(|rotation| {
                slot_order_with_pin(*rotation, 0, PIN_TO_ENABLED)
                    .iter()
                    .filter(|id| !id.starts_with("added-slot"))
                    .map(|id| id.as_str())
                    .collect::<Vec<_>>()
                    == built_in
            })
            .unwrap_or(0);
        Self {
            columns: layout.columns.map_or(0, i32::from),
            rotation,
            extra_slots: clamp_extra_slots(added.len() as i32),
        }
    }
}

/// What the watcher last saw, so it only acts on a change.
struct Watch {
    layout: LayoutControls,
    counted: Option<(DashboardScope, Instant)>,
}

/// Feeds the dashboard from the open vault: storage, file counts and the saved layout.
///
/// Everything slow runs on its own thread, so a large vault never holds up the window.
pub fn wire_dashboard(window: &CentralShell, vault: Arc<Mutex<VaultManager>>) {
    let data_dir: PathBuf = match vault.lock() {
        Ok(vault) => vault.data_dir().to_path_buf(),
        Err(_) => return,
    };
    let dash = window.global::<ShlBnt>();
    // Unknown until counted, instead of the canvas's built-in 0 of 1024 MB.
    dash.set_storage_budget_mb(0);
    dash.set_pin_to_enabled(PIN_TO_ENABLED);
    wire_dashboard_routing(window);
    match load_layout(&data_dir, &DashboardScope::CommandCenter) {
        Ok(Some(layout)) => LayoutControls::from_layout(&layout).show(&dash),
        Ok(None) => {}
        Err(err) => tracing::warn!("dashboard layout could not be loaded: {err}"),
    }
    refresh_routed_slots(&dash);

    let watch = RefCell::new(Watch {
        layout: LayoutControls::read(&dash),
        counted: None,
    });
    let counting = Arc::new(AtomicBool::new(false));
    let weak = window.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, WATCH_TICK, move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let dash = window.global::<ShlBnt>();
        let mut watch = watch.borrow_mut();

        let layout = LayoutControls::read(&dash);
        if layout != watch.layout {
            watch.layout = layout;
            refresh_routed_slots(&dash);
            // The canvas has one arrangement for both dashboards, so save it as one.
            let scope = DashboardScope::CommandCenter;
            if let Err(err) = save_layout(&data_dir, &scope, &layout.to_layout()) {
                tracing::warn!("dashboard layout could not be saved: {err}");
            }
        }

        if !dash.get_open() {
            watch.counted = None;
            return;
        }
        let scope = shown_scope(&window);
        let fresh = watch
            .counted
            .as_ref()
            .is_some_and(|(counted, at)| *counted == scope && at.elapsed() < COUNTS_MAX_AGE);
        if fresh || counting.swap(true, Ordering::AcqRel) {
            return;
        }
        watch.counted = Some((scope.clone(), Instant::now()));
        count_in_background(&window, &vault, &data_dir, scope, counting.clone());
    });
    // Lives as long as the window; the callback stops at the `weak` check after that.
    std::mem::forget(timer);
}

fn shown_scope(window: &CentralShell) -> DashboardScope {
    if window.global::<ShlBnt>().get_scope() == "space_overview" {
        let space_id = window.global::<CentralUiBridge>().get_active_space_id();
        DashboardScope::Space(space_id.to_string())
    } else {
        DashboardScope::CommandCenter
    }
}

fn count_in_background(
    window: &CentralShell,
    vault: &Arc<Mutex<VaultManager>>,
    data_dir: &Path,
    scope: DashboardScope,
    counting: Arc<AtomicBool>,
) {
    let weak = window.as_weak();
    let vault = vault.clone();
    let data_dir = data_dir.to_path_buf();
    std::thread::spawn(move || {
        // The card is about the vault on this device, whichever dashboard shows it.
        let storage = vault_storage(&data_dir);
        let files = vault
            .lock()
            .map_err(|_| "vault lock is poisoned".to_string())
            .and_then(|vault| {
                file_backup(&vault, &scope, &QueryCapability::owner())
                    .map_err(|err| err.to_string())
            });
        drop(vault);
        counting.store(false, Ordering::Release);
        let _ = weak.upgrade_in_event_loop(move |window| {
            let dash = window.global::<ShlBnt>();
            show_storage(&dash, storage);
            match files {
                Ok(files) => show_files(&dash, files),
                Err(err) => tracing::warn!("dashboard files could not be counted: {err}"),
            }
        });
    });
}

/// Whole megabytes, rounded up so a small vault doesn't read as empty.
fn megabytes(bytes: u64) -> i32 {
    i32::try_from(bytes.div_ceil(1 << 20)).unwrap_or(i32::MAX)
}

fn show_storage(dash: &ShlBnt, storage: StorageHealth) {
    dash.set_storage_used_mb(megabytes(storage.used_bytes));
    // 0 is how the canvas says "unknown".
    dash.set_storage_budget_mb(storage.budget_bytes.map_or(0, megabytes));
}

fn show_files(dash: &ShlBnt, files: FileBackup) {
    let count = |files: u32| i32::try_from(files).unwrap_or(i32::MAX);
    dash.set_files_stored(count(files.stored));
    // The canvas has no "unknown" for these two.
    dash.set_files_sending(count(files.sending.unwrap_or(0)));
    dash.set_files_storage_limited(count(files.storage_limited.unwrap_or(0)));
}

/// How a file sits in the backup census (`SHL.BNT.310.105.DSK`).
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
/// The canvas track follows the window minus the rails, so a 400px window is one
/// column and a 1680px window is three.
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

fn pin_to_live(id: &str, pin_to_enabled: bool) -> bool {
    pin_to_enabled || id != "pinned-objects"
}

/// Slot order after rotation, then any bentos added from the toolbar.
pub fn slot_order(rotation: i32, extra_slots: i32) -> Vec<String> {
    slot_order_with_pin(rotation, extra_slots, PIN_TO_ENABLED)
}

/// Like [`slot_order`], but honors the live `pin-to-enabled` flag from the canvas.
pub fn slot_order_with_pin(rotation: i32, extra_slots: i32, pin_to_enabled: bool) -> Vec<String> {
    let mut order: Vec<String> = if pin_to_enabled {
        let len = BUILTIN_BENTOS.len();
        let rot = rotation.rem_euclid(len as i32) as usize;
        (0..len)
            .map(|index| BUILTIN_BENTOS[(index + rot) % len].to_string())
            .collect()
    } else {
        const PIN_OFF_BENTOS: [&str; 4] = [
            "quick-capture",
            "today-schedule",
            "storage-health",
            "file-backup",
        ];
        let rot = rotation.rem_euclid(4) as usize;
        (0..PIN_OFF_BENTOS.len())
            .map(|index| PIN_OFF_BENTOS[(index + rot) % PIN_OFF_BENTOS.len()].to_string())
            .collect()
    };
    order.retain(|id| pin_to_live(id, pin_to_enabled));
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

/// `added:N` for the Add Bento toolbar.
pub fn format_added_bentos(extra_slots: i32) -> String {
    format!("added:{}", clamp_extra_slots(extra_slots))
}

/// `editing|cols:N|rotation:N` for Customize Dashboard Layout.
pub fn format_layout_editor(customize: bool, layout_columns: i32, rotation: i32) -> String {
    format!(
        "{}|cols:{}|rotation:{}",
        if customize { "editing" } else { "viewing" },
        layout_columns.clamp(0, 3),
        if PIN_TO_ENABLED {
            rotation.rem_euclid(5)
        } else {
            rotation.rem_euclid(4)
        }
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

    /// Dewey: `SHL.BNT.010.002.DSK`
    #[test]
    fn shl_bnt_010_002_route_packs_slots_across_widths() {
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
                "storage-health",
                "file-backup",
            ]
        );
        assert_eq!(
            slot_order(1, 0),
            vec![
                "today-schedule",
                "storage-health",
                "file-backup",
                "quick-capture",
            ]
        );
        assert_eq!(slot_order(4, 0), slot_order(0, 0));
        assert_ne!(slot_order(2, 0), slot_order(3, 0));

        assert_eq!(BENTO_CARD_MIN_HEIGHT_PX, 168);
        let with_extras = slot_order(0, 9);
        assert_eq!(with_extras.len(), 7);
        assert_eq!(with_extras[4], "added-slot-1");
        assert_eq!(with_extras[6], "added-slot-3");

        assert_eq!(
            format_dashboard_route(900.0, true, 2, 1, 1),
            "cols:2|slots:5|order:today-schedule,storage-health,file-backup,quick-capture,added-slot-1"
        );

        assert_eq!(bento_span_px(5), 312);
        assert_eq!(bento_span_px(10), 632);
    }

    /// Dewey: `SHL.BNT.310.103.DSK` — pinned-objects stays gated while pin-to is paused (#1150).
    #[test]
    fn shl_bnt_pin_to_hidden_skips_pinned_in_default_order() {
        let order = slot_order(0, 0);
        assert!(!order.iter().any(|id| id == "pinned-objects"));
        assert_eq!(order.len(), 4);
    }

    /// Dewey: `SHL.BNT.310.104.DSK`
    #[test]
    fn shl_bnt_310_104_storage_health_thresholds() {
        assert_eq!(format_storage_health(0, 1024), "healthy|0/1024");
        assert_eq!(format_storage_health(819, 1024), "healthy|819/1024");
        assert_eq!(format_storage_health(820, 1024), "tight|820/1024");
        assert_eq!(format_storage_health(1024, 1024), "full|1024/1024");
        assert_eq!(format_storage_health(1100, 1024), "full|1100/1024");
        assert_eq!(format_storage_health(10, 0), "unknown|10/0");
        assert_eq!(format_storage_health(-4, 1024), "healthy|0/1024");
    }

    /// Dewey: `SHL.BNT.310.105.DSK`
    #[test]
    fn shl_bnt_310_105_counts_stored_sending_and_storage_limited() {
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
