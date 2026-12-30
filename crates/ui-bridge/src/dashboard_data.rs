//! Data behind the home page (CNTRL-F-136 Command Center, CNTRL-F-137 Space Overview).
//!
//! Nothing here knows how the page is laid out. Every function reads or writes the
//! open vault, and says "unknown" (`None`) where the vault has no real answer.
//!
//! Reads go through [`VaultManager::query_page`], so a capability that can't read a
//! Space or an object never sees it here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use chrono::{DateTime, Local, NaiveDate, TimeZone, Timelike};
use db_core::model::dates::day_window_ms;
use db_core::model::file_object::{cas_blob_path, FileObjectMeta};
use db_core::model::property_object::property_key_of;
use db_core::{
    doc_property, object_is_done, Blake3Hash, CalendarDay, FilterOperator, FilterPredicate,
    ObjectDoc, ObjectQuery, ObjectType, PropertyValue, QueryCapability, VaultError, VaultManager,
    DUE_DATE_KEY,
};
use editor_block::{BlockKind, BlockNode, BlockTreeStateMachine};
use serde::{Deserialize, Serialize};

/// Bentos a new dashboard starts with, in order.
pub const BUILTIN_BENTOS: [&str; 5] = [
    "quick-capture",
    "today-schedule",
    "pinned-objects",
    "storage-health",
    "file-backup",
];

/// Which dashboard is asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DashboardScope {
    /// Every Space the caller can read.
    CommandCenter,
    /// One Space, by id.
    Space(String),
}

impl DashboardScope {
    fn layout_key(&self) -> String {
        match self {
            Self::CommandCenter => "command_center".to_string(),
            Self::Space(id) => format!("space:{id}"),
        }
    }

    fn space_ids(
        &self,
        vault: &VaultManager,
        capability: &QueryCapability,
    ) -> Result<Vec<String>, VaultError> {
        let mut ids = match self {
            Self::CommandCenter => vault
                .list_spaces()?
                .into_iter()
                .map(|space| space.space_id)
                .collect(),
            Self::Space(id) => vec![id.clone()],
        };
        ids.retain(|id| capability.allows_space(id));
        Ok(ids)
    }
}

/// One object as a dashboard row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardObject {
    pub id: String,
    pub space_id: String,
    pub title: String,
    pub type_key: String,
    pub is_done: bool,
}

impl DashboardObject {
    fn from_doc(doc: &ObjectDoc) -> Self {
        Self {
            id: doc.id.clone(),
            space_id: doc.space_id.clone(),
            title: doc.title().to_string(),
            type_key: doc.object_type.canonical_name().to_string(),
            is_done: object_is_done(doc),
        }
    }
}

// ---------------------------------------------------------------- quick capture

/// Saves `text` as a new note in `space_id`: the first line is the title, each later
/// line a paragraph. Blank text creates nothing.
pub fn quick_capture(
    vault: &VaultManager,
    space_id: &str,
    text: &str,
) -> Result<Option<DashboardObject>, VaultError> {
    let mut lines = text.trim().lines();
    let Some(title) = lines.next() else {
        return Ok(None);
    };
    let doc = vault.create_object(space_id, ObjectType::Note, title, None)?;
    let block_error = |err: String| VaultError::InvalidInput(err);
    let mut body = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
        .map_err(|err| block_error(err.to_string()))?;
    let mut paragraphs: Vec<&str> = lines
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if paragraphs.is_empty() {
        // The editor expects at least one block to type into.
        paragraphs.push("");
    }
    for text in paragraphs {
        body.append_block(BlockNode::new(BlockKind::Paragraph {
            text: text.to_string(),
        }))
        .map_err(|err| block_error(err.to_string()))?;
    }
    let doc = vault.save_object_automerge_bytes(&doc.id, body.to_automerge_bytes())?;
    Ok(Some(DashboardObject::from_doc(&doc)))
}

// ------------------------------------------------------------- today's schedule

/// Dates Central stamps itself; they don't put an object on the schedule.
const STAMPED_DATE_KEYS: &[&str] = &[
    "created_date",
    "creation_date",
    "last_modified_date",
    "last_opened_date",
];
/// `create_object` gives every task this start, so it doesn't mean someone chose 9:00.
const SEEDED_START_MINUTE: u16 = 540;
const DAY_MS: i64 = 86_400_000;

/// An object with a date property that falls on the asked day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleItem {
    pub object: DashboardObject,
    /// The date property that matched, for example `due_date`.
    pub property_key: String,
    /// Minutes after local midnight; `None` when only the day is known.
    pub start_minute: Option<u16>,
}

/// Objects dated today on this device's calendar: all-day first, then by start time.
pub fn today_schedule(
    vault: &VaultManager,
    scope: &DashboardScope,
    capability: &QueryCapability,
    limit: usize,
) -> Result<Vec<ScheduleItem>, VaultError> {
    let today = Local::now().date_naive();
    schedule_on(vault, scope, capability, today, &Local, limit)
}

fn schedule_on<Tz: TimeZone>(
    vault: &VaultManager,
    scope: &DashboardScope,
    capability: &QueryCapability,
    day: NaiveDate,
    tz: &Tz,
    limit: usize,
) -> Result<Vec<ScheduleItem>, VaultError> {
    let day_text = day.to_string();
    let (utc_start, utc_end) = day_window_ms(&CalendarDay::parse(&day_text)?)
        .ok_or_else(|| VaultError::InvalidInput(format!("not a calendar day: {day_text}")))?;
    // A date without a time is stored as midnight UTC of that day; one with a time is
    // an instant, so it belongs to the local day. Fetch both windows (no zone is more
    // than 15 hours from UTC), then `day_hit` decides.
    let zone_slack = 15 * 3_600_000;
    let windows = [
        (
            PropertyValue::DateTime(utc_start - zone_slack),
            PropertyValue::DateTime(utc_end + zone_slack),
        ),
        // Civil days kept as text ("2026-12-25", maybe followed by a time).
        (
            PropertyValue::Text(day_text.clone()),
            PropertyValue::Text(format!("{day_text}~")),
        ),
    ];

    let mut items: BTreeMap<String, ScheduleItem> = BTreeMap::new();
    for space_id in scope.space_ids(vault, capability)? {
        for key in date_property_keys(vault, &space_id)? {
            for (from, until) in &windows {
                let predicate = |operator, value: &PropertyValue| FilterPredicate {
                    property_key: key.clone(),
                    operator,
                    value: value.clone(),
                };
                let query = ObjectQuery::in_space(&space_id).with_filters(vec![
                    predicate(FilterOperator::Gte, from),
                    predicate(FilterOperator::Lt, until),
                ]);
                for doc in vault.query_page(&query, Some(capability))?.rows {
                    let Some(timed) =
                        doc_property(&doc, &key).and_then(|value| day_hit(value, day, tz))
                    else {
                        continue;
                    };
                    let item = ScheduleItem {
                        object: DashboardObject::from_doc(&doc),
                        property_key: key.clone(),
                        start_minute: timed.or_else(|| chosen_start_minute(&doc)),
                    };
                    items.entry(doc.id.clone()).or_insert(item);
                }
            }
        }
    }
    let mut items: Vec<ScheduleItem> = items.into_values().collect();
    items.sort_by_cached_key(|item| {
        (
            item.start_minute,
            item.object.title.to_lowercase(),
            item.object.id.clone(),
        )
    });
    items.truncate(limit);
    Ok(items)
}

/// Date properties a person can fill in on this Space's objects.
fn date_property_keys(
    vault: &VaultManager,
    space_id: &str,
) -> Result<BTreeSet<String>, VaultError> {
    let query = ObjectQuery::in_space(space_id)
        .with_type(ObjectType::PropertyObject)
        .with_filters(vec![FilterPredicate {
            property_key: "format".to_string(),
            operator: FilterOperator::In,
            value: PropertyValue::MultiSelect(vec!["date".into(), "datetime".into()]),
        }]);
    // Reading the Space's own schema, not its objects: rows are still filtered by the
    // caller's capability in `schedule_on`.
    let page = vault.query_page(&query, Some(&QueryCapability::owner()))?;
    let mut keys: BTreeSet<String> = page.rows.iter().filter_map(property_key_of).collect();
    keys.insert(DUE_DATE_KEY.to_string());
    keys.retain(|key| !STAMPED_DATE_KEYS.contains(&key.as_str()));
    Ok(keys)
}

/// `Some(start)` when `value` falls on `day`; `start` is `None` for a day without a time.
fn day_hit<Tz: TimeZone>(value: &PropertyValue, day: NaiveDate, tz: &Tz) -> Option<Option<u16>> {
    let millis = match value {
        PropertyValue::DateTime(millis) => *millis,
        PropertyValue::Number(number) => *number as i64,
        PropertyValue::Text(text) => return text.starts_with(&day.to_string()).then_some(None),
        _ => return None,
    };
    let instant = DateTime::from_timestamp_millis(millis)?;
    if millis.rem_euclid(DAY_MS) == 0 {
        return (instant.date_naive() == day).then_some(None);
    }
    let local = instant.with_timezone(tz).naive_local();
    (local.date() == day).then(|| Some((local.hour() * 60 + local.minute()) as u16))
}

fn chosen_start_minute(doc: &ObjectDoc) -> Option<u16> {
    match doc_property(doc, "start_minute_24h") {
        Some(PropertyValue::Number(minute)) if (0.0..1440.0).contains(minute) => {
            Some(*minute as u16).filter(|minute| *minute != SEEDED_START_MINUTE)
        }
        _ => None,
    }
}

// --------------------------------------------------------------- pinned objects

/// The checkbox property the sidebar's Pin action writes (`SidebarIntent::TogglePin`).
const PINNED_KEY: &str = "pinned";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PinnedObjects {
    /// By title, at most the asked limit.
    pub items: Vec<DashboardObject>,
    pub total: usize,
}

/// Pins are a property on the object, so they are saved in the vault and sync with it.
pub fn pinned_objects(
    vault: &VaultManager,
    scope: &DashboardScope,
    capability: &QueryCapability,
    limit: usize,
) -> Result<PinnedObjects, VaultError> {
    let mut pins = PinnedObjects::default();
    for space_id in scope.space_ids(vault, capability)? {
        let query = ObjectQuery::in_space(space_id)
            .with_filters(vec![FilterPredicate {
                property_key: PINNED_KEY.to_string(),
                operator: FilterOperator::Eq,
                value: PropertyValue::Boolean(true),
            }])
            .with_sort(vec![("name".to_string(), true)])
            .with_page(0, limit);
        let page = vault.query_page(&query, Some(capability))?;
        pins.total += page.total;
        pins.items
            .extend(page.rows.iter().map(DashboardObject::from_doc));
    }
    pins.items
        .sort_by_cached_key(|pin| (pin.title.to_lowercase(), pin.id.clone()));
    pins.items.truncate(limit);
    Ok(pins)
}

/// Pins or unpins an object, the same way the sidebar does.
pub fn set_pinned(vault: &VaultManager, object_id: &str, pinned: bool) -> Result<(), VaultError> {
    let value = if pinned { "true" } else { "false" };
    vault.set_object_property(object_id, PINNED_KEY, "checkbox", value, true)?;
    Ok(())
}

// ------------------------------------------------------------ storage and files

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageHealth {
    pub used_bytes: u64,
    /// `None`: Central has no whole-vault storage limit to measure against.
    pub budget_bytes: Option<u64>,
}

/// Bytes the whole vault folder takes on this device. Needs no vault lock; run it off
/// the UI thread, since it looks at every file.
pub fn vault_storage(data_dir: &Path) -> StorageHealth {
    StorageHealth {
        used_bytes: folder_bytes(data_dir),
        budget_bytes: None,
    }
}

fn folder_bytes(dir: &Path) -> u64 {
    // Files come and go while the app runs; one that vanished counts as nothing.
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(meta) if meta.is_dir() => folder_bytes(&entry.path()),
            Ok(meta) if meta.is_file() => meta.len(),
            _ => 0,
        })
        .sum()
}

/// Bytes one Space's files take on this device.
pub fn space_storage(vault: &VaultManager, space_id: &str) -> Result<StorageHealth, VaultError> {
    let root = vault.data_dir().join("cas");
    let used_bytes = if root.is_dir() {
        storage_cas::Cas::open(root)
            .and_then(|cas| storage_cas::space_storage_usage(vault, &cas, space_id))
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?
            .sealed_bytes
    } else {
        0
    };
    Ok(StorageHealth {
        used_bytes,
        budget_bytes: None,
    })
}

const FILE_TYPES: [ObjectType; 5] = [
    ObjectType::File,
    ObjectType::Image,
    ObjectType::Video,
    ObjectType::Audio,
    ObjectType::MediaFile,
];
const FILE_PAGE: usize = 500;

/// Where the files in a dashboard's Spaces are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileBackup {
    /// The file's bytes are on this device.
    pub stored: u32,
    /// The file object is here but its bytes aren't.
    pub missing: u32,
    /// `None`: the storage layer doesn't report uploads across objects.
    pub sending: Option<u32>,
    /// `None`: the storage layer doesn't report storage-limited files across objects.
    pub storage_limited: Option<u32>,
}

/// Counts file objects. Cost grows with the number of files, not with the vault.
pub fn file_backup(
    vault: &VaultManager,
    scope: &DashboardScope,
    capability: &QueryCapability,
) -> Result<FileBackup, VaultError> {
    let data_dir = vault.data_dir();
    let mut counts = FileBackup::default();
    for space_id in scope.space_ids(vault, capability)? {
        let mut offset = 0;
        loop {
            let query = ObjectQuery::in_space(&space_id)
                .with_types(FILE_TYPES)
                .with_sort(vec![("created_at".to_string(), true)])
                .with_page(offset, FILE_PAGE);
            let page = vault.query_page(&query, Some(capability))?;
            for meta in page.rows.iter().filter_map(FileObjectMeta::from_doc) {
                if file_is_on_device(data_dir, &meta.cid) {
                    counts.stored += 1;
                } else {
                    counts.missing += 1;
                }
            }
            offset += FILE_PAGE;
            if offset >= page.total {
                break;
            }
        }
    }
    Ok(counts)
}

fn file_is_on_device(data_dir: &Path, cid: &str) -> bool {
    if cid.is_empty() {
        return false;
    }
    let cid = Blake3Hash::from_hex(cid);
    let sealed = data_dir.join("cas").join("blobs").join(cid.as_str());
    // Files attached before sealing sit whole at the older path.
    sealed.join("sealed.flag").is_file() || cas_blob_path(data_dir, &cid).is_file()
}

// ----------------------------------------------------------------------- layout

const LAYOUT_FILE: &str = "dashboard_layouts.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardBento {
    pub id: String,
    pub visible: bool,
}

/// Which bentos a dashboard shows, in what order, on how many columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardLayout {
    /// Saved as `widgets` before bentos were renamed.
    #[serde(alias = "widgets")]
    pub bentos: Vec<DashboardBento>,
    /// 1 to 3, or `None` to follow the window width.
    pub columns: Option<u8>,
}

impl Default for DashboardLayout {
    fn default() -> Self {
        Self::showing(BUILTIN_BENTOS, None)
    }
}

impl DashboardLayout {
    /// A layout showing `ids` in order.
    pub fn showing<I>(ids: I, columns: Option<u8>) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        Self {
            bentos: ids
                .into_iter()
                .map(|id| DashboardBento {
                    id: id.into(),
                    visible: true,
                })
                .collect(),
            columns,
        }
        .cleaned()
    }

    pub fn visible_ids(&self) -> impl Iterator<Item = &str> {
        self.bentos
            .iter()
            .filter(|bento| bento.visible)
            .map(|bento| bento.id.as_str())
    }

    /// Shows or hides a bento. One the layout doesn't have yet goes at the end.
    pub fn set_visible(&mut self, id: &str, visible: bool) {
        match self.bentos.iter_mut().find(|bento| bento.id == id) {
            Some(bento) => bento.visible = visible,
            None => self.bentos.push(DashboardBento {
                id: id.to_string(),
                visible,
            }),
        }
    }

    /// Moves a bento to `index`; past the end means last. Unknown ids do nothing.
    pub fn move_to(&mut self, id: &str, index: usize) {
        if let Some(from) = self.bentos.iter().position(|bento| bento.id == id) {
            let bento = self.bentos.remove(from);
            self.bentos.insert(index.min(self.bentos.len()), bento);
        }
    }

    fn cleaned(mut self) -> Self {
        let mut seen = BTreeSet::new();
        self.bentos.retain(|bento| seen.insert(bento.id.clone()));
        self.columns = self.columns.filter(|columns| (1..=3).contains(columns));
        self
    }
}

fn read_layouts(data_dir: &Path) -> Result<BTreeMap<String, DashboardLayout>, VaultError> {
    let raw = match std::fs::read_to_string(data_dir.join(LAYOUT_FILE)) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(err) => return Err(err.into()),
    };
    // A damaged file only costs the saved arrangement, so start again from the default.
    Ok(serde_json::from_str(&raw).unwrap_or_else(|err| {
        tracing::warn!("dashboard layouts could not be read, using the default: {err}");
        BTreeMap::new()
    }))
}

/// The layout saved on this device for `scope`, or `None` if it was never changed.
pub fn load_layout(
    data_dir: &Path,
    scope: &DashboardScope,
) -> Result<Option<DashboardLayout>, VaultError> {
    Ok(read_layouts(data_dir)?
        .remove(&scope.layout_key())
        .map(DashboardLayout::cleaned))
}

/// Saves the layout for `scope` on this device. Other dashboards keep theirs.
pub fn save_layout(
    data_dir: &Path,
    scope: &DashboardScope,
    layout: &DashboardLayout,
) -> Result<(), VaultError> {
    let mut layouts = read_layouts(data_dir)?;
    layouts.insert(scope.layout_key(), layout.clone().cleaned());
    let path = data_dir.join(LAYOUT_FILE);
    let partial = path.with_extension("tmp");
    std::fs::write(&partial, serde_json::to_string_pretty(&layouts)?)?;
    std::fs::rename(partial, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;
    use tempfile::{tempdir, TempDir};

    const HOME: &str = "space-personal-vault";

    fn vault() -> (TempDir, VaultManager) {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        (dir, vault)
    }

    fn note(vault: &VaultManager, space_id: &str, title: &str) -> String {
        vault
            .create_object(space_id, ObjectType::Note, title, None)
            .unwrap()
            .id
    }

    fn titles(items: &[ScheduleItem]) -> Vec<(&str, Option<u16>)> {
        items
            .iter()
            .map(|item| (item.object.title.as_str(), item.start_minute))
            .collect()
    }

    fn only(space_id: &str) -> QueryCapability {
        QueryCapability::Ucan {
            allowed_space_ids: vec![space_id.to_string()],
            allow_private_fields: false,
            allowed_object_ids: None,
        }
    }

    #[test]
    fn cntrl_f_136_quick_capture_saves_a_note_in_the_space() {
        let (_dir, vault) = vault();
        let work = vault.create_space("Work", true).unwrap().space_id;
        assert_eq!(quick_capture(&vault, &work, " \n ").unwrap(), None);

        let saved = quick_capture(&vault, &work, "Ship the brief\n\nask Sam\nby noon")
            .unwrap()
            .unwrap();
        assert_eq!(saved.title, "Ship the brief");
        let doc = vault.get_object(&saved.id).unwrap().unwrap();
        assert_eq!(doc.space_id, work);
        assert_eq!(doc.object_type, ObjectType::Note);
        let body: Vec<String> = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
            .unwrap()
            .blocks()
            .unwrap()
            .into_iter()
            .filter_map(|node| match node.kind {
                BlockKind::Paragraph { text } => Some(text),
                _ => None,
            })
            .collect();
        assert_eq!(body, ["ask Sam", "by noon"]);
    }

    #[test]
    fn cntrl_f_136_schedule_uses_real_dates_in_local_time() {
        let (_dir, vault) = vault();
        let day = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let pacific = FixedOffset::west_opt(8 * 3600).unwrap();
        let utc = |text: &str| {
            PropertyValue::DateTime(
                DateTime::parse_from_rfc3339(text)
                    .unwrap()
                    .timestamp_millis(),
            )
        };
        let dated = |title: &str, key: &str, value: PropertyValue| {
            let id = note(&vault, HOME, title);
            vault.set_property_value(&id, key, value, true).unwrap();
            id
        };
        vault
            .create_property_object(
                HOME,
                "event_date",
                "Event date",
                db_core::PropertyFormat::Date,
            )
            .unwrap();
        dated("All day", DUE_DATE_KEY, utc("2026-12-25T00:00:00Z"));
        dated(
            "Civil text",
            "event_date",
            PropertyValue::Text("2026-12-25".into()),
        );
        // 21:30 on the 25th in UTC-8 is already the 26th in UTC.
        dated("Late call", "event_date", utc("2026-12-26T05:30:00Z"));
        // 19:00 on the 24th in UTC-8, although UTC says the 25th.
        dated("Last night", "event_date", utc("2026-12-25T03:00:00Z"));
        dated("Tomorrow", DUE_DATE_KEY, utc("2026-12-26T00:00:00Z"));
        dated("Yesterday", DUE_DATE_KEY, utc("2026-12-24T00:00:00Z"));
        note(&vault, HOME, "No date");
        // The seeded 9:00 isn't a chosen time; 13:00 is.
        for (title, minute) in [("Seeded task", None), ("Timed task", Some(780.0))] {
            let id = vault
                .create_object(HOME, ObjectType::Task, title, None)
                .unwrap()
                .id;
            vault
                .set_property_value(&id, DUE_DATE_KEY, utc("2026-12-25T00:00:00Z"), true)
                .unwrap();
            if let Some(minute) = minute {
                let value = PropertyValue::Number(minute);
                vault
                    .set_property_value(&id, "start_minute_24h", value, true)
                    .unwrap();
            }
        }

        let items = schedule_on(
            &vault,
            &DashboardScope::CommandCenter,
            &QueryCapability::owner(),
            day,
            &pacific,
            50,
        )
        .unwrap();
        assert_eq!(
            titles(&items),
            [
                ("All day", None),
                ("Civil text", None),
                ("Seeded task", None),
                ("Timed task", Some(780)),
                ("Late call", Some(1290)),
            ]
        );
    }

    #[test]
    fn cntrl_f_136_scopes_and_capabilities_limit_what_is_listed() {
        let (_dir, vault) = vault();
        let work = vault.create_space("Work", true).unwrap().space_id;
        let today = db_core::parse_date_input("today").unwrap();
        for (space, title) in [(HOME, "Home"), (work.as_str(), "Work")] {
            let id = note(&vault, space, title);
            set_pinned(&vault, &id, true).unwrap();
            vault
                .set_property_value(&id, DUE_DATE_KEY, PropertyValue::DateTime(today), true)
                .unwrap();
        }
        let owner = QueryCapability::owner();
        let everywhere = DashboardScope::CommandCenter;
        let in_work = DashboardScope::Space(work.clone());

        let listed = |scope: &DashboardScope, capability: &QueryCapability| {
            let pins = pinned_objects(&vault, scope, capability, 10).unwrap();
            let schedule = today_schedule(&vault, scope, capability, 10).unwrap();
            assert_eq!(pins.total, pins.items.len());
            let pins: Vec<String> = pins.items.into_iter().map(|pin| pin.title).collect();
            let schedule: Vec<String> =
                schedule.into_iter().map(|item| item.object.title).collect();
            assert_eq!(pins, schedule);
            pins
        };
        assert_eq!(listed(&everywhere, &owner), ["Home", "Work"]);
        assert_eq!(listed(&in_work, &owner), ["Work"]);
        assert_eq!(listed(&everywhere, &only(HOME)), ["Home"]);
        assert!(listed(&in_work, &only(HOME)).is_empty());
    }

    #[test]
    fn cntrl_f_136_pins_survive_a_restart_and_unpin() {
        let dir = tempdir().unwrap();
        let everywhere = DashboardScope::CommandCenter;
        let owner = QueryCapability::owner();
        let (first, second);
        {
            let vault = VaultManager::init_or_load(dir.path()).unwrap();
            first = note(&vault, HOME, "Alpha");
            second = note(&vault, HOME, "beta");
            note(&vault, HOME, "Not pinned");
            set_pinned(&vault, &first, true).unwrap();
            set_pinned(&vault, &second, true).unwrap();
        }
        {
            let vault = VaultManager::init_or_load(dir.path()).unwrap();
            let pins = pinned_objects(&vault, &everywhere, &owner, 1).unwrap();
            assert_eq!((pins.total, pins.items.len()), (2, 1));
            assert_eq!(pins.items[0].id, first);
            set_pinned(&vault, &first, false).unwrap();
        }
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let pins = pinned_objects(&vault, &everywhere, &owner, 10).unwrap();
        assert_eq!(
            (pins.total, pins.items[0].id.as_str()),
            (1, second.as_str())
        );
    }

    #[test]
    fn cntrl_f_136_storage_and_file_counts_come_from_real_files() {
        let (dir, vault) = vault();
        let owner = QueryCapability::owner();
        let work = vault.create_space("Work", true).unwrap().space_id;
        let everywhere = DashboardScope::CommandCenter;
        assert_eq!(
            file_backup(&vault, &everywhere, &owner).unwrap(),
            FileBackup::default()
        );
        assert_eq!(space_storage(&vault, &work).unwrap().used_bytes, 0);

        let before = vault_storage(dir.path());
        assert_eq!(before.budget_bytes, None);
        let bytes = vec![7u8; 300_000];
        vault
            .create_file_object_from_bytes(&work, "plan.pdf", "application/pdf", &bytes)
            .unwrap();
        let gone = vault
            .create_file_object_from_bytes(HOME, "gone.png", "image/png", b"short")
            .unwrap();
        let cid = FileObjectMeta::from_doc(&gone).unwrap().cid;
        std::fs::remove_dir_all(dir.path().join("cas").join("blobs").join(cid)).unwrap();

        let grew = vault_storage(dir.path()).used_bytes - before.used_bytes;
        assert!(grew >= 300_000, "vault grew by {grew}");
        assert!(space_storage(&vault, &work).unwrap().used_bytes >= 300_000);
        assert_eq!(space_storage(&vault, HOME).unwrap().used_bytes, 0);

        let counts = file_backup(&vault, &everywhere, &owner).unwrap();
        assert_eq!((counts.stored, counts.missing), (1, 1));
        assert_eq!((counts.sending, counts.storage_limited), (None, None));
        let in_work = file_backup(&vault, &DashboardScope::Space(work), &owner).unwrap();
        assert_eq!((in_work.stored, in_work.missing), (1, 0));
    }

    #[test]
    fn cntrl_f_136_layouts_are_saved_for_each_dashboard() {
        let dir = tempdir().unwrap();
        let everywhere = DashboardScope::CommandCenter;
        let work = DashboardScope::Space("space-work".into());
        assert_eq!(load_layout(dir.path(), &everywhere).unwrap(), None);

        let mut layout = DashboardLayout::default();
        layout.move_to("file-backup", 0);
        layout.set_visible("storage-health", false);
        layout.set_visible("notes", true);
        layout.columns = Some(2);
        save_layout(dir.path(), &everywhere, &layout).unwrap();
        save_layout(dir.path(), &work, &DashboardLayout::default()).unwrap();

        let loaded = load_layout(dir.path(), &everywhere).unwrap().unwrap();
        assert_eq!(loaded, layout);
        assert_eq!(
            loaded.visible_ids().collect::<Vec<_>>(),
            [
                "file-backup",
                "quick-capture",
                "today-schedule",
                "pinned-objects",
                "notes"
            ]
        );
        assert_eq!(
            load_layout(dir.path(), &work).unwrap(),
            Some(DashboardLayout::default())
        );

        std::fs::write(dir.path().join(LAYOUT_FILE), "{broken").unwrap();
        assert_eq!(load_layout(dir.path(), &everywhere).unwrap(), None);
        save_layout(dir.path(), &everywhere, &layout).unwrap();
        assert_eq!(load_layout(dir.path(), &everywhere).unwrap(), Some(layout));
    }

    #[test]
    fn a_layout_saved_before_the_rename_still_loads() {
        let saved = r#"{"widgets":[{"id":"quick-capture","visible":false}],"columns":2}"#;
        let layout: DashboardLayout = serde_json::from_str(saved).unwrap();
        assert_eq!(layout.bentos.len(), 1);
        assert!(!layout.bentos[0].visible);
    }
}
