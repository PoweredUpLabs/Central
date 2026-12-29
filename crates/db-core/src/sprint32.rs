//! Sprint 32 — dates, files, and backup.
//!
//! Extends the vault with real zero, a portable reading-order document, atomic
//! multi-operation edits, journal mentions, reminders, recurrence, calendar
//! days, local backup, cross-space copy/move, and dependent binning.
//!
//! Object lists stay on [`VaultManager::query_objects`]. Reminder bodies and
//! recurrence rules live on the device; the server never reads them.

use crate::types::{FilterPredicate, ObjectDoc, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};
use chrono::Datelike;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const REMINDER_KEY: &str = "reminder";
const SNOOZE_KEY: &str = "reminder_snooze_until";
const RECURRENCE_KEY: &str = "recurrence_rule";
const CALENDAR_DAY_KEY: &str = "calendar_day";
const WEEK_OF_KEY: &str = "week_of";
const JOURNAL_DAY_KEY: &str = "journal_date";
const LINKS_KEY: &str = "links";
pub const PARENT_KEY: &str = "parent";
const TYPE_KEY_META: &str = "type_key";
const READING_ORDER_FORMAT: &str = "central.reading-order/v1";
const BACKUP_FORMAT: &str = "central.space-backup/v1";
const DAY_MS: i64 = 86_400_000;

/// Dewey: `ENG.VLT.230.209.COR` — number cell display when focused or idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberCellFocus {
    Focused,
    Idle,
}

/// Dewey: `ENG.VLT.260.205.COR` — one unit of a multi-operation edit.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectEditOp {
    SetProperty {
        key: String,
        value: PropertyValue,
        is_public: bool,
    },
    SetBlock {
        index: usize,
        text: String,
    },
    SetOutlineTitle {
        title: String,
    },
}

/// Dewey: `ENG.VLT.260.204.COR` — portable reading-order document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadingOrderDocument {
    pub format: String,
    pub title: String,
    /// Portable reading-order rendering (marks, property names, tables).
    pub markdown: String,
    /// Original body markdown marks, restored on import.
    pub body: String,
    pub property_names: Vec<String>,
    pub tables: Vec<ReadingOrderTable>,
    pub views: Vec<ReadingOrderView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadingOrderTable {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingOrderView {
    pub name: String,
    pub layout: String,
    pub filters: Vec<String>,
}

/// Dewey: `ENG.VLT.270.201.COR` — reminder payload stored on the object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderData {
    pub body: String,
    pub fire_at_ms: i64,
}

/// Dewey: `ENG.VLT.270.202.COR` — recurrence stays on-device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurrenceRule {
    pub every_days: u32,
    pub anchor_ms: i64,
    pub title_template: String,
}

/// Dewey: `ENG.VLT.280.201.COR` — scheduled local backup, apart from sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceBackupSchedule {
    pub space_id: String,
    pub every_hours: u32,
    pub next_due_ms: i64,
    pub last_backup_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SpaceBackupArchive {
    format: String,
    space_id: String,
    space_name: String,
    objects: Vec<ObjectDoc>,
    created_at_ms: i64,
}

/// Dewey: `ENG.VLT.280.202.COR` — copy or move into another space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceTransferMode {
    Copy,
    Move,
}

/// Dewey: `ENG.VLT.290.201.COR` — what to do with dependents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependentDisposition {
    Keep,
    MoveToBin,
}

/// Dewey: `ENG.VLT.270.101.COR` — today / tomorrow mention resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalMention {
    Today,
    Tomorrow,
}

impl JournalMention {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "today" => Some(Self::Today),
            "tomorrow" => Some(Self::Tomorrow),
            _ => None,
        }
    }
}

/// Calendar day the user picked (YYYY-MM-DD), independent of wall-clock TZ.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CalendarDay(pub String);

impl CalendarDay {
    pub fn parse(raw: &str) -> Result<Self, VaultError> {
        let day = raw.trim();
        if day.len() != 10 || day.as_bytes()[4] != b'-' || day.as_bytes()[7] != b'-' {
            return Err(VaultError::InvalidInput(format!(
                "calendar day must be YYYY-MM-DD, got {raw}"
            )));
        }
        let year: i32 = day[0..4]
            .parse()
            .map_err(|_| VaultError::InvalidInput(format!("bad calendar day {raw}")))?;
        let month: u32 = day[5..7]
            .parse()
            .map_err(|_| VaultError::InvalidInput(format!("bad calendar day {raw}")))?;
        let dom: u32 = day[8..10]
            .parse()
            .map_err(|_| VaultError::InvalidInput(format!("bad calendar day {raw}")))?;
        chrono::NaiveDate::from_ymd_opt(year, month, dom).ok_or_else(|| {
            VaultError::InvalidInput(format!("calendar day {raw} is not a real date"))
        })?;
        Ok(Self(day.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn shift_days(&self, delta: i64) -> Result<Self, VaultError> {
        let date = chrono::NaiveDate::parse_from_str(&self.0, "%Y-%m-%d")
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
        let next = date + chrono::Duration::days(delta);
        Ok(Self(next.format("%Y-%m-%d").to_string()))
    }

    pub fn iso_week_id(&self) -> Result<String, VaultError> {
        let date = chrono::NaiveDate::parse_from_str(&self.0, "%Y-%m-%d")
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
        let iso = date.iso_week();
        Ok(format!("{:04}-W{:02}", iso.year(), iso.week()))
    }
}

/// Dewey: `ENG.VLT.230.209.COR`.
pub fn number_cell_display(value: Option<&PropertyValue>, focus: NumberCellFocus) -> String {
    match value {
        Some(PropertyValue::Number(number)) if number.is_finite() => match focus {
            NumberCellFocus::Focused => {
                if number.fract().abs() < f64::EPSILON {
                    format!("{}", *number as i64)
                } else {
                    format!("{number}")
                }
            }
            NumberCellFocus::Idle => {
                // Zero is a real value and must render when the cell is idle.
                if number.fract().abs() < f64::EPSILON {
                    format!("{}", *number as i64)
                } else {
                    format!("{number}")
                }
            }
        },
        Some(PropertyValue::Text(text)) if text.trim().is_empty() => String::new(),
        Some(_) => String::new(),
        None => String::new(),
    }
}

/// True when a stored number is present, including zero.
pub fn number_value_is_set(value: Option<&PropertyValue>) -> bool {
    matches!(value, Some(PropertyValue::Number(n)) if n.is_finite())
}

impl VaultManager {
    /// Dewey: `ENG.VLT.230.209.COR` — store zero and read the idle cell text.
    pub fn set_number_property(
        &self,
        object_id: &str,
        key: &str,
        number: f64,
        is_public: bool,
    ) -> Result<ObjectDoc, VaultError> {
        if !number.is_finite() {
            return Err(VaultError::InvalidPropertyValue {
                format: "number".to_string(),
            });
        }
        self.set_property_value(object_id, key, PropertyValue::Number(number), is_public)
    }

    pub fn number_cell_text(
        &self,
        object_id: &str,
        key: &str,
        focus: NumberCellFocus,
    ) -> Result<String, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let value = doc
            .public_properties
            .get(key)
            .or_else(|| doc.private_properties.get(key));
        Ok(number_cell_display(value, focus))
    }

    /// Dewey: `ENG.VLT.260.204.COR`.
    pub fn build_reading_order_document(
        &self,
        object_id: &str,
    ) -> Result<ReadingOrderDocument, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let mut property_names: Vec<String> = doc
            .public_properties
            .keys()
            .chain(doc.private_properties.keys())
            .filter(|key| *key != "title")
            .cloned()
            .collect();
        property_names.sort();
        property_names.dedup();

        let body = prop_text(&doc, "body_markdown").unwrap_or_default();
        let markdown = build_markdown_body(&doc);
        let tables = extract_tables(&doc);
        let views = self.reading_order_views(&doc.space_id)?;

        Ok(ReadingOrderDocument {
            format: READING_ORDER_FORMAT.to_string(),
            title: doc.title().to_string(),
            markdown,
            body,
            property_names,
            tables,
            views,
        })
    }

    pub fn export_reading_order_document(
        &self,
        object_id: &str,
        dest: &Path,
    ) -> Result<ReadingOrderDocument, VaultError> {
        let document = self.build_reading_order_document(object_id)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, serde_json::to_vec_pretty(&document)?)?;
        Ok(document)
    }

    pub fn import_reading_order_document(
        &self,
        space_id: &str,
        src: &Path,
    ) -> Result<ObjectDoc, VaultError> {
        let raw = fs::read(src)?;
        let document: ReadingOrderDocument = serde_json::from_slice(&raw)?;
        if document.format != READING_ORDER_FORMAT {
            return Err(VaultError::PortableFolder(format!(
                "unsupported reading-order format {}",
                document.format
            )));
        }
        let mut created = self.create_object(space_id, ObjectType::Page, &document.title, None)?;
        created.public_properties.insert(
            "body_markdown".to_string(),
            PropertyValue::Text(document.body.clone()),
        );
        created.public_properties.insert(
            "reading_order_markdown".to_string(),
            PropertyValue::Text(document.markdown.clone()),
        );
        for name in &document.property_names {
            if name == "body_markdown" {
                continue;
            }
            created
                .public_properties
                .insert(name.clone(), PropertyValue::Text(String::new()));
        }
        if !document.tables.is_empty() {
            created.public_properties.insert(
                "tables_json".to_string(),
                PropertyValue::Text(serde_json::to_string(&document.tables)?),
            );
        }
        if !document.views.is_empty() {
            created.public_properties.insert(
                "views_json".to_string(),
                PropertyValue::Text(serde_json::to_string(&document.views)?),
            );
        }
        created.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_and_persist_doc(&mut created)?;
        Ok(created)
    }

    /// Local API surface for the same portable document.
    pub fn reading_order_via_local_api(
        &self,
        object_id: &str,
    ) -> Result<ReadingOrderDocument, VaultError> {
        self.build_reading_order_document(object_id)
    }

    fn reading_order_views(&self, space_id: &str) -> Result<Vec<ReadingOrderView>, VaultError> {
        let views = self.query_objects(
            space_id,
            Some(&ObjectType::View),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        Ok(views
            .into_iter()
            .map(|view| {
                let layout = prop_text(&view, "layout").unwrap_or_else(|| "list".to_string());
                let filters = match view.public_properties.get("filters") {
                    Some(PropertyValue::MultiSelect(items)) => items.clone(),
                    Some(PropertyValue::Text(text)) if !text.is_empty() => vec![text.clone()],
                    _ => Vec::new(),
                };
                ReadingOrderView {
                    name: view.title().to_string(),
                    layout,
                    filters,
                }
            })
            .collect())
    }

    /// Dewey: `ENG.VLT.260.205.COR` — apply many ops; invalid leaves the object unchanged.
    pub fn apply_object_edits(
        &self,
        object_id: &str,
        ops: &[ObjectEditOp],
    ) -> Result<ObjectDoc, VaultError> {
        let original = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let snapshot = original.clone();
        let mut working = original;

        for op in ops {
            match apply_one_edit(&mut working, op) {
                Ok(()) => {}
                Err(err) => {
                    // Roll back to the pre-edit document — sprint gate.
                    let mut restored = snapshot;
                    restored.updated_at = chrono::Utc::now().timestamp_millis();
                    self.sign_and_persist_doc(&mut restored)?;
                    return Err(err);
                }
            }
        }

        working.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_and_persist_doc(&mut working)?;
        Ok(working)
    }

    /// Dewey: `ENG.VLT.270.101.COR`.
    pub fn open_journal_mention(
        &self,
        space_id: &str,
        mention: JournalMention,
        today: &CalendarDay,
    ) -> Result<ObjectDoc, VaultError> {
        let day = match mention {
            JournalMention::Today => today.clone(),
            JournalMention::Tomorrow => today.shift_days(1)?,
        };
        self.open_or_create_journal_day(space_id, &day)
    }

    pub fn open_or_create_journal_day(
        &self,
        space_id: &str,
        day: &CalendarDay,
    ) -> Result<ObjectDoc, VaultError> {
        // Sprint 39: journal days are addressable date objects.
        if let Some(existing) = self.find_journal_by_day(space_id, day.as_str())? {
            return Ok(existing);
        }
        let created = self.ensure_date_object(space_id, day)?;
        self.set_typed_property(
            &created.id,
            JOURNAL_DAY_KEY,
            PropertyValue::Text(day.as_str().to_string()),
            true,
        )?;
        self.set_calendar_day(&created.id, CALENDAR_DAY_KEY, day)?;
        let week = day.iso_week_id()?;
        self.set_typed_property(&created.id, WEEK_OF_KEY, PropertyValue::Text(week), true)?;
        self.get_object(&created.id)?
            .ok_or_else(|| VaultError::ObjectNotFound(created.id))
    }

    pub fn week_page_objects(
        &self,
        space_id: &str,
        week_id: &str,
        capability: &QueryCapability,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let docs =
            self.query_objects(space_id, None, &[] as &[FilterPredicate], Some(capability))?;
        Ok(docs
            .into_iter()
            .filter(|doc| {
                prop_text(doc, WEEK_OF_KEY)
                    .map(|value| value == week_id)
                    .unwrap_or(false)
            })
            .collect())
    }

    fn find_journal_by_day(
        &self,
        space_id: &str,
        day: &str,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        let key = format!("date/{day}");
        if let Some(doc) = self.get_object(&key)? {
            if doc.space_id == space_id {
                return Ok(Some(doc));
            }
        }
        let docs = self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;
        Ok(docs.into_iter().find(|doc| {
            doc.id == key
                || prop_text(doc, JOURNAL_DAY_KEY)
                    .map(|value| value == day)
                    .unwrap_or(false)
                || prop_text(doc, crate::model::dates::DATE_KEY_PROP)
                    .map(|value| value == day || value == key)
                    .unwrap_or(false)
        }))
    }

    /// Dewey: `ENG.VLT.270.201.COR`.
    pub fn set_reminder(
        &self,
        object_id: &str,
        reminder: &ReminderData,
    ) -> Result<ObjectDoc, VaultError> {
        let encoded = serde_json::to_string(reminder)?;
        // Reminder body is device-local ciphertext from the server's point of view:
        // keep it in private properties so relays never see the body.
        self.set_property_value(object_id, REMINDER_KEY, PropertyValue::Text(encoded), false)
    }

    pub fn reminder_data(&self, object_id: &str) -> Result<Option<ReminderData>, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let Some(raw) = prop_text(&doc, REMINDER_KEY) else {
            return Ok(None);
        };
        Ok(Some(serde_json::from_str(&raw)?))
    }

    pub fn snooze_reminder_offline(
        &self,
        object_id: &str,
        snooze_until_ms: i64,
    ) -> Result<ObjectDoc, VaultError> {
        self.set_property_value(
            object_id,
            SNOOZE_KEY,
            PropertyValue::Number(snooze_until_ms as f64),
            false,
        )
    }

    /// When peers meet, the later offline snooze wins.
    pub fn merge_reminder_snooze(
        &self,
        local: &ObjectDoc,
        remote: &ObjectDoc,
    ) -> Result<ObjectDoc, VaultError> {
        if local.id != remote.id {
            return Err(VaultError::InvalidInput(
                "cannot merge snooze across different objects".to_string(),
            ));
        }
        let local_snooze = prop_number(local, SNOOZE_KEY).unwrap_or(0.0) as i64;
        let remote_snooze = prop_number(remote, SNOOZE_KEY).unwrap_or(0.0) as i64;
        let winner = local_snooze.max(remote_snooze);
        if winner == 0 {
            return Ok(local.clone());
        }
        self.snooze_reminder_offline(&local.id, winner)
    }

    pub fn evaluate_reminder_after_decrypt(
        &self,
        object_id: &str,
        now_ms: i64,
    ) -> Result<bool, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let Some(reminder) = self.reminder_data(object_id)? else {
            return Ok(false);
        };
        let snooze = prop_number(&doc, SNOOZE_KEY).unwrap_or(0.0) as i64;
        let due_at = reminder.fire_at_ms.max(snooze);
        Ok(now_ms >= due_at && !reminder.body.is_empty())
    }

    /// Dewey: `ENG.VLT.270.202.COR` — rule stays private; server never reads it.
    pub fn set_recurrence_rule(
        &self,
        object_id: &str,
        rule: &RecurrenceRule,
    ) -> Result<ObjectDoc, VaultError> {
        if rule.every_days == 0 {
            return Err(VaultError::InvalidInput(
                "recurrence every_days must be >= 1".to_string(),
            ));
        }
        let encoded = serde_json::to_string(rule)?;
        self.set_property_value(
            object_id,
            RECURRENCE_KEY,
            PropertyValue::Text(encoded),
            false,
        )
    }

    pub fn recurrence_rule(&self, object_id: &str) -> Result<Option<RecurrenceRule>, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        // Only the local device may read the rule (private properties).
        let Some(PropertyValue::Text(raw)) = doc.private_properties.get(RECURRENCE_KEY) else {
            return Ok(None);
        };
        Ok(Some(serde_json::from_str(raw)?))
    }

    /// Creates the next occurrence on this device when `now_ms` reaches the due time.
    pub fn materialize_next_recurrence(
        &self,
        object_id: &str,
        now_ms: i64,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        let source = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let Some(rule) = self.recurrence_rule(object_id)? else {
            return Ok(None);
        };
        let interval = i64::from(rule.every_days) * DAY_MS;
        let due = rule.anchor_ms + interval;
        if now_ms < due {
            return Ok(None);
        }
        let title = if rule.title_template.contains("{date}") {
            let day = CalendarDay::parse(
                &chrono::DateTime::from_timestamp_millis(due)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "next".to_string()),
            )
            .map(|d| d.0)
            .unwrap_or_else(|_| "next".to_string());
            rule.title_template.replace("{date}", &day)
        } else if rule.title_template.is_empty() {
            format!("{} (next)", source.title())
        } else {
            rule.title_template.clone()
        };
        let mut next =
            self.create_object(&source.space_id, source.object_type.clone(), &title, None)?;
        // Carry non-rule public properties; never put the rule on a shared surface.
        for (key, value) in &source.public_properties {
            if key == "title" {
                continue;
            }
            next.public_properties.insert(key.clone(), value.clone());
        }
        let next_rule = RecurrenceRule {
            every_days: rule.every_days,
            anchor_ms: due,
            title_template: rule.title_template,
        };
        next.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_and_persist_doc(&mut next)?;
        self.set_recurrence_rule(&next.id, &next_rule)?;
        // Advance the source anchor so it does not spawn duplicates.
        self.set_recurrence_rule(object_id, &next_rule)?;
        self.get_object(&next.id)
    }

    /// Projection a sync relay / server would see: no recurrence rule, no reminder body.
    pub fn server_visible_properties(
        &self,
        object_id: &str,
    ) -> Result<BTreeMap<String, PropertyValue>, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        Ok(doc.public_properties.clone())
    }

    /// Dewey: `ENG.VLT.270.203.COR`.
    pub fn set_calendar_day(
        &self,
        object_id: &str,
        key: &str,
        day: &CalendarDay,
    ) -> Result<ObjectDoc, VaultError> {
        // Store the civil day as text so TZ and DST cannot shift it.
        self.set_property_value(
            object_id,
            key,
            PropertyValue::Text(day.as_str().to_string()),
            true,
        )
    }

    pub fn calendar_day_of(
        &self,
        object_id: &str,
        key: &str,
    ) -> Result<Option<CalendarDay>, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        match doc
            .public_properties
            .get(key)
            .or_else(|| doc.private_properties.get(key))
        {
            Some(PropertyValue::Text(text)) => Ok(Some(CalendarDay::parse(text)?)),
            Some(PropertyValue::DateTime(millis)) => {
                // Dates imported without a time floor to the UTC civil day.
                let floored = millis - millis.rem_euclid(DAY_MS);
                let day = chrono::DateTime::from_timestamp_millis(floored)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .ok_or_else(|| VaultError::InvalidInput("invalid datetime".into()))?;
                Ok(Some(CalendarDay::parse(&day)?))
            }
            Some(PropertyValue::Number(number)) => {
                let millis = *number as i64;
                let floored = millis - millis.rem_euclid(DAY_MS);
                let day = chrono::DateTime::from_timestamp_millis(floored)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .ok_or_else(|| VaultError::InvalidInput("invalid datetime".into()))?;
                Ok(Some(CalendarDay::parse(&day)?))
            }
            Some(_) | None => Ok(None),
        }
    }

    /// Import a date string that may omit the time; keep the civil day.
    pub fn import_calendar_day_value(
        &self,
        object_id: &str,
        key: &str,
        raw: &str,
    ) -> Result<CalendarDay, VaultError> {
        let trimmed = raw.trim();
        let day = if trimmed.len() >= 10 && trimmed.as_bytes().get(4) == Some(&b'-') {
            CalendarDay::parse(&trimmed[..10])?
        } else if let Ok(millis) = trimmed.parse::<i64>() {
            let floored = millis - millis.rem_euclid(DAY_MS);
            let text = chrono::DateTime::from_timestamp_millis(floored)
                .map(|dt| dt.format("%Y-%m-%d").to_string())
                .ok_or_else(|| VaultError::InvalidInput("invalid imported date".into()))?;
            CalendarDay::parse(&text)?
        } else {
            return Err(VaultError::InvalidInput(format!(
                "cannot import calendar day from {raw}"
            )));
        };
        self.set_calendar_day(object_id, key, &day)?;
        Ok(day)
    }

    /// Dewey: `ENG.VLT.280.201.COR`.
    pub fn schedule_space_backup(
        &self,
        space_id: &str,
        every_hours: u32,
        now_ms: i64,
    ) -> Result<SpaceBackupSchedule, VaultError> {
        if every_hours == 0 {
            return Err(VaultError::InvalidInput(
                "backup interval must be at least one hour".to_string(),
            ));
        }
        let schedule = SpaceBackupSchedule {
            space_id: space_id.to_string(),
            every_hours,
            next_due_ms: now_ms + i64::from(every_hours) * 3_600_000,
            last_backup_id: None,
        };
        self.write_backup_schedule(&schedule)?;
        Ok(schedule)
    }

    pub fn run_due_space_backup(
        &self,
        space_id: &str,
        now_ms: i64,
        backup_root: &Path,
    ) -> Result<Option<PathBuf>, VaultError> {
        let mut schedule = self
            .read_backup_schedule(space_id)?
            .ok_or_else(|| VaultError::InvalidInput("no backup schedule".into()))?;
        if now_ms < schedule.next_due_ms {
            return Ok(None);
        }
        let path = self.write_space_backup(space_id, backup_root, now_ms)?;
        schedule.last_backup_id = Some(
            path.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("backup")
                .to_string(),
        );
        schedule.next_due_ms = now_ms + i64::from(schedule.every_hours) * 3_600_000;
        self.write_backup_schedule(&schedule)?;
        Ok(Some(path))
    }

    pub fn write_space_backup(
        &self,
        space_id: &str,
        backup_root: &Path,
        now_ms: i64,
    ) -> Result<PathBuf, VaultError> {
        let space = self
            .list_spaces()?
            .into_iter()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        let objects = self.query_objects(
            space_id,
            None,
            &[] as &[FilterPredicate],
            Some(&QueryCapability::owner()),
        )?;
        fs::create_dir_all(backup_root)?;
        // Sprint 53 rebind: also write a consistent whole-vault backup with manifest.
        let _ = crate::store::backup::write_dated_vault_backup(self, backup_root, now_ms)?;
        let file_name = format!("backup-{space_id}-{now_ms}.json");
        let path = backup_root.join(file_name);
        let archive = SpaceBackupArchive {
            format: BACKUP_FORMAT.to_string(),
            space_id: space.space_id.clone(),
            space_name: space.name.clone(),
            objects,
            created_at_ms: now_ms,
        };
        let json = serde_json::to_vec_pretty(&archive)?;
        let disk = match self.crypto.as_ref() {
            Some(crypto) => crypto.side_file_key().seal("space-backup", &json),
            None => json,
        };
        crate::vault_location::write_atomic(&path, &disk)?;
        Ok(path)
    }

    pub fn restore_space_backup(&self, backup_path: &Path) -> Result<String, VaultError> {
        let disk = fs::read(backup_path)?;
        let raw = match self.crypto.as_ref() {
            Some(crypto) => crypto.side_file_key().open("space-backup", &disk)?,
            None => disk,
        };
        let archive: SpaceBackupArchive = serde_json::from_slice(&raw)?;
        if archive.format != BACKUP_FORMAT {
            return Err(VaultError::PortableFolder(format!(
                "unsupported backup format {}",
                archive.format
            )));
        }
        // Restore into a fresh space id so sync history is not rewritten.
        let restored = self.create_space(&format!("{} (restored)", archive.space_name), true)?;
        for doc in archive.objects {
            let mut clone = doc.clone();
            clone.id = format!("obj-{}", uuid::Uuid::new_v4());
            clone.space_id = restored.space_id.clone();
            clone.updated_at = chrono::Utc::now().timestamp_millis();
            self.sign_and_persist_doc(&mut clone)?;
        }
        Ok(restored.space_id)
    }

    fn backup_schedule_path(&self, space_id: &str) -> PathBuf {
        self.data_dir()
            .join("backups")
            .join(format!("{space_id}-schedule.json"))
    }

    fn write_backup_schedule(&self, schedule: &SpaceBackupSchedule) -> Result<(), VaultError> {
        let path = self.backup_schedule_path(&schedule.space_id);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec_pretty(schedule)?)?;
        Ok(())
    }

    pub fn read_backup_schedule(
        &self,
        space_id: &str,
    ) -> Result<Option<SpaceBackupSchedule>, VaultError> {
        let path = self.backup_schedule_path(space_id);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read(path)?;
        Ok(Some(serde_json::from_slice(&raw)?))
    }

    /// Dewey: `ENG.VLT.280.202.COR`.
    pub fn transfer_objects_to_space(
        &self,
        object_ids: &[String],
        target_space_id: &str,
        mode: SpaceTransferMode,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let id_set: BTreeSet<&str> = object_ids.iter().map(String::as_str).collect();
        let mut id_map: BTreeMap<String, String> = BTreeMap::new();
        for object_id in object_ids {
            let new_id = match mode {
                SpaceTransferMode::Copy => format!("obj-{}", uuid::Uuid::new_v4()),
                SpaceTransferMode::Move => object_id.clone(),
            };
            id_map.insert(object_id.clone(), new_id);
        }

        let mut transferred = Vec::new();
        for object_id in object_ids {
            let source = self
                .get_object(object_id)?
                .ok_or_else(|| VaultError::ObjectNotFound(object_id.clone()))?;
            let mut doc = source.clone();
            doc.id = id_map
                .get(object_id)
                .cloned()
                .unwrap_or_else(|| object_id.clone());
            doc.space_id = target_space_id.to_string();
            rewrite_internal_links(&mut doc, &id_set, &id_map);
            doc.updated_at = chrono::Utc::now().timestamp_millis();
            self.sign_and_persist_doc(&mut doc)?;
            if matches!(mode, SpaceTransferMode::Move) && doc.id != *object_id {
                // Move reuses the id; nothing to delete.
            } else if matches!(mode, SpaceTransferMode::Move) {
                // Already rewritten in place for Move with same id.
            }
            transferred.push(doc);
        }

        if matches!(mode, SpaceTransferMode::Move) {
            // Objects kept their ids and space_id was updated above.
        }
        Ok(transferred)
    }

    /// Offer import while a new space is created.
    pub fn create_space_with_import(
        &self,
        name: &str,
        is_private: bool,
        object_ids: &[String],
        mode: SpaceTransferMode,
    ) -> Result<(crate::types::SpaceConfig, Vec<ObjectDoc>), VaultError> {
        let space = self.create_space(name, is_private)?;
        let docs = self.transfer_objects_to_space(object_ids, &space.space_id, mode)?;
        Ok((space, docs))
    }

    /// Dewey: `ENG.VLT.290.201.COR`.
    pub fn delete_type_with_dependents(
        &self,
        space_id: &str,
        type_key: &str,
        disposition: DependentDisposition,
    ) -> Result<Vec<String>, VaultError> {
        if let Some(type_doc) =
            self.type_object_by_key(space_id, resolve_type_key(type_key).canonical_name())?
        {
            self.reject_locked_schema_doc(&type_doc, crate::schema_tier::SchemaChange::Delete)?;
        }
        let object_type = resolve_type_key(type_key);
        let dependents = self.query_objects(
            space_id,
            Some(&object_type),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        let mut moved = Vec::new();
        if matches!(disposition, DependentDisposition::MoveToBin) {
            for doc in &dependents {
                self.move_object_to_bin(&doc.id)?;
                moved.push(doc.id.clone());
            }
        }
        self.uninstall_type(space_id, type_key)?;
        Ok(moved)
    }

    pub fn delete_parent_with_dependents(
        &self,
        parent_id: &str,
        disposition: DependentDisposition,
    ) -> Result<Vec<String>, VaultError> {
        let parent = self
            .get_object(parent_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(parent_id.to_string()))?;
        let children =
            self.query_objects(&parent.space_id, None, &[], Some(&QueryCapability::owner()))?;
        let dependents: Vec<_> = children
            .into_iter()
            .filter(|doc| {
                prop_text(doc, PARENT_KEY)
                    .map(|value| value == parent_id)
                    .unwrap_or(false)
                    || matches!(
                        doc.public_properties.get(PARENT_KEY),
                        Some(PropertyValue::Object(id)) if id == parent_id
                    )
            })
            .collect();
        let mut moved = Vec::new();
        if matches!(disposition, DependentDisposition::MoveToBin) {
            for doc in &dependents {
                self.move_object_to_bin(&doc.id)?;
                moved.push(doc.id.clone());
            }
            self.move_object_to_bin(parent_id)?;
            moved.push(parent_id.to_string());
        } else {
            // Parent goes away; dependents stay where they are.
            self.move_object_to_bin(parent_id)?;
        }
        let _ = TYPE_KEY_META;
        Ok(moved)
    }
}

fn apply_one_edit(doc: &mut ObjectDoc, op: &ObjectEditOp) -> Result<(), VaultError> {
    match op {
        ObjectEditOp::SetProperty {
            key,
            value,
            is_public,
        } => {
            if key.trim().is_empty() {
                return Err(VaultError::InvalidInput(
                    "property key must not be empty".to_string(),
                ));
            }
            if *is_public {
                doc.private_properties.remove(key);
                doc.public_properties.insert(key.clone(), value.clone());
            } else {
                doc.public_properties.remove(key);
                doc.private_properties.insert(key.clone(), value.clone());
            }
            Ok(())
        }
        ObjectEditOp::SetBlock { index, text } => {
            let key = format!("block_{index}");
            if *index > 10_000 {
                return Err(VaultError::InvalidInput(format!(
                    "block index {index} is out of range"
                )));
            }
            doc.public_properties
                .insert(key, PropertyValue::Text(text.clone()));
            Ok(())
        }
        ObjectEditOp::SetOutlineTitle { title } => {
            if title.trim().is_empty() {
                return Err(VaultError::InvalidInput(
                    "outline title must not be empty".to_string(),
                ));
            }
            doc.public_properties
                .insert("title".to_string(), PropertyValue::Text(title.clone()));
            Ok(())
        }
    }
}

fn build_markdown_body(doc: &ObjectDoc) -> String {
    let mut lines = Vec::new();
    lines.push(format!("# {}", doc.title()));
    if let Some(PropertyValue::Text(body)) = doc.public_properties.get("body_markdown") {
        lines.push(body.clone());
    }
    for (key, value) in &doc.public_properties {
        if key == "title" || key == "body_markdown" {
            continue;
        }
        lines.push(format!("**{key}**: {}", display_value(value)));
    }
    lines.join("\n\n")
}

fn extract_tables(doc: &ObjectDoc) -> Vec<ReadingOrderTable> {
    match doc.public_properties.get("tables_json") {
        Some(PropertyValue::Text(raw)) => serde_json::from_str(raw).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn display_value(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => {
            if number.fract().abs() < f64::EPSILON {
                format!("{}", *number as i64)
            } else {
                format!("{number}")
            }
        }
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(millis) => millis.to_string(),
        PropertyValue::MultiSelect(values) => values.join(", "),
        PropertyValue::Object(id) => id.clone(),
        PropertyValue::CidAttachment(hash) => hash.to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(_) => "conflict".to_string(),
    }
}

fn prop_text(doc: &ObjectDoc, key: &str) -> Option<String> {
    match doc
        .public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
    {
        Some(PropertyValue::Text(text)) | Some(PropertyValue::Select(text)) => Some(text.clone()),
        _ => None,
    }
}

fn prop_number(doc: &ObjectDoc, key: &str) -> Option<f64> {
    match doc
        .public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
    {
        Some(PropertyValue::Number(number)) => Some(*number),
        _ => None,
    }
}

fn rewrite_internal_links(
    doc: &mut ObjectDoc,
    selection: &BTreeSet<&str>,
    id_map: &BTreeMap<String, String>,
) {
    for value in doc
        .public_properties
        .values_mut()
        .chain(doc.private_properties.values_mut())
    {
        match value {
            PropertyValue::Object(target) if selection.contains(target.as_str()) => {
                if let Some(mapped) = id_map.get(target) {
                    *target = mapped.clone();
                }
            }
            PropertyValue::MultiSelect(values)
                if values.iter().any(|v| selection.contains(v.as_str())) =>
            {
                for item in values.iter_mut() {
                    if let Some(mapped) = id_map.get(item) {
                        *item = mapped.clone();
                    }
                }
            }
            PropertyValue::Text(text) if text == LINKS_KEY => {}
            _ => {}
        }
    }
    if let Some(PropertyValue::MultiSelect(links)) = doc.public_properties.get_mut(LINKS_KEY) {
        for link in links.iter_mut() {
            if let Some(mapped) = id_map.get(link) {
                *link = mapped.clone();
            }
        }
    }
}

fn resolve_type_key(type_key: &str) -> ObjectType {
    match type_key {
        "note" => ObjectType::Note,
        "task" => ObjectType::Task,
        "page" => ObjectType::Page,
        "project" => ObjectType::Project,
        "profile" | "person" | "human" | "contact" => ObjectType::Profile,
        other => ObjectType::Custom(other.to_string()),
    }
}
