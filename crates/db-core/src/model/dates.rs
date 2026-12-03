//! Addressable date objects (`ENG.VLT.340.103.COR`).

use crate::sprint32::CalendarDay;
use crate::types::{ObjectDoc, PropertyValue};
use automerge::ReadDoc;
use serde::{Deserialize, Serialize};

pub const DATE_OBJECT_PREFIX: &str = "date/";
pub const DATE_KEY_PROP: &str = "date_key";
pub const SYSTEM_DATE_TYPE: &str = "system/date";

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DateObject {
    pub day: String,
    pub object_id: Option<String>,
    pub mentions: Vec<ObjectDoc>,
    pub date_property_hits: Vec<ObjectDoc>,
    pub created_that_day: Vec<ObjectDoc>,
    pub modified_that_day: Vec<ObjectDoc>,
}

impl DateObject {
    pub fn key_for_day(day: &CalendarDay) -> String {
        format!("{DATE_OBJECT_PREFIX}{}", day.as_str())
    }

    pub fn is_date_object(doc: &ObjectDoc) -> bool {
        doc.id.starts_with(DATE_OBJECT_PREFIX)
            || doc
                .public_properties
                .get(DATE_KEY_PROP)
                .and_then(PropertyValue::as_text)
                .is_some_and(|v| v.starts_with(DATE_OBJECT_PREFIX) || looks_like_day(v))
            || matches!(
                &doc.object_type,
                crate::types::ObjectType::Custom(name) if name == SYSTEM_DATE_TYPE
            )
    }
}

fn looks_like_day(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes().get(4) == Some(&b'-')
        && value.as_bytes().get(7) == Some(&b'-')
}

/// Inclusive UTC day window in epoch millis: `[start, end)`.
pub fn day_window_ms(day: &CalendarDay) -> Option<(i64, i64)> {
    let start = chrono::NaiveDate::parse_from_str(day.as_str(), "%Y-%m-%d")
        .ok()?
        .and_hms_opt(0, 0, 0)?
        .and_utc()
        .timestamp_millis();
    let end = start + 86_400_000;
    Some((start, end))
}

pub fn doc_mentions_day(doc: &ObjectDoc, day: &str) -> bool {
    if doc.id.contains(day) {
        return true;
    }
    for value in doc
        .public_properties
        .values()
        .chain(doc.private_properties.values())
    {
        match value {
            PropertyValue::Text(text) | PropertyValue::Select(text) => {
                if text.contains(day) {
                    return true;
                }
            }
            PropertyValue::MultiSelect(items) if items.iter().any(|item| item.contains(day)) => {
                return true;
            }
            _ => {}
        }
    }
    if !doc.automerge_bytes.is_empty() {
        if let Ok(am) = automerge::AutoCommit::load(&doc.automerge_bytes) {
            if let Ok(Some((automerge::Value::Object(automerge::ObjType::List), list_id))) =
                am.get(automerge::ROOT, "blocks")
            {
                let len = am.length(&list_id);
                for i in 0..len {
                    if let Ok(Some((automerge::Value::Scalar(s), _))) = am.get(&list_id, i) {
                        if let automerge::ScalarValue::Str(text) = s.as_ref() {
                            if text.contains(day) {
                                return true;
                            }
                        }
                    }
                }
            }
        }
    }
    false
}

pub fn doc_has_date_property_on_day(
    doc: &ObjectDoc,
    day: &str,
    start_ms: i64,
    end_ms: i64,
) -> bool {
    for (key, value) in doc
        .public_properties
        .iter()
        .chain(doc.private_properties.iter())
    {
        let key_l = key.to_lowercase();
        let date_ish = key_l.contains("date")
            || key_l.contains("due")
            || key_l == "calendar_day"
            || key_l == "journal_day";
        if !date_ish {
            // Still accept explicit DateTime values on any key when they fall on the day.
            if let PropertyValue::DateTime(ts) = value {
                if *ts >= start_ms && *ts < end_ms {
                    return true;
                }
            }
            continue;
        }
        match value {
            PropertyValue::DateTime(ts) => {
                if *ts >= start_ms && *ts < end_ms {
                    return true;
                }
            }
            PropertyValue::Text(text) | PropertyValue::Select(text) => {
                if text.starts_with(day) {
                    return true;
                }
            }
            PropertyValue::Number(n) => {
                let ts = *n as i64;
                if ts >= start_ms && ts < end_ms {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}
