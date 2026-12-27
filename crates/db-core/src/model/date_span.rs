//! Start-to-end spans of dated rows, worked out in a given time zone (`CNTRL-F-048`).
//!
//! Values are stored as UTC milliseconds. A date with no time is stored as a UTC day, so it names
//! the same calendar day in every zone; only values that carry a time are converted.

use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveTime, TimeDelta, TimeZone};

use crate::model::view::ViewLayout;
use crate::types::PropertyValue;

const DAY_MS: i64 = 86_400_000;
/// Length of a Schedule block with no end.
const SCHEDULE_DEFAULT_MS: i64 = 30 * 60_000;
/// Most days one row may fill in a Calendar, so a mistyped end year stays cheap.
const MAX_CALENDAR_DAYS: usize = 366;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DateMark {
    /// A whole calendar day, the same in every zone.
    Day(NaiveDate),
    /// A moment in time, UTC milliseconds.
    At(i64),
}

/// Half-open `[start_ms, end_ms)`, UTC milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DateSpan {
    pub start_ms: i64,
    pub end_ms: i64,
}

/// Days are saved at exactly midnight or noon UTC.
pub fn is_day_value(ms: i64) -> bool {
    ms.rem_euclid(DAY_MS / 2) == 0
}

/// A moment as it is stored: one that falls exactly on midnight or noon UTC moves a millisecond on,
/// so it is not taken for a whole day.
pub fn timed_value_ms(ms: i64) -> i64 {
    if is_day_value(ms) {
        ms + 1
    } else {
        ms
    }
}

/// Read a stored value as a day or a moment.
///
/// `includes_time` is the property's own setting. Without one, a value at exactly UTC midnight is
/// taken as a day.
pub(crate) fn date_mark(value: &PropertyValue, includes_time: Option<bool>) -> Option<DateMark> {
    let ms = match value {
        PropertyValue::DateTime(ms) => *ms,
        PropertyValue::Number(n) if n.is_finite() => *n as i64,
        PropertyValue::Text(text) | PropertyValue::Select(text) => {
            let day = NaiveDate::parse_from_str(text.trim().get(..10)?, "%Y-%m-%d").ok()?;
            return in_range(day).then_some(DateMark::Day(day));
        }
        _ => return None,
    };
    let utc_day = DateTime::from_timestamp_millis(ms)?.date_naive();
    if !in_range(utc_day) {
        return None;
    }
    let timed = match includes_time {
        // A property can carry times and still hold days saved before it did.
        Some(true) => !is_day_value(ms),
        Some(false) => false,
        None => ms.rem_euclid(DAY_MS) != 0,
    };
    if timed {
        Some(DateMark::At(ms))
    } else {
        Some(DateMark::Day(utc_day))
    }
}

/// Keeps later day and offset arithmetic far from chrono's limits.
fn in_range(day: NaiveDate) -> bool {
    (1..=9999).contains(&day.year())
}

/// The span a row covers.
///
/// A date-only end includes its whole day. A missing end, or one not after the start, falls back to
/// 30 minutes for a timed Schedule row and to the rest of the start day for everything else.
pub(crate) fn date_span<Tz: TimeZone>(
    start: DateMark,
    end: Option<DateMark>,
    layout: ViewLayout,
    tz: &Tz,
) -> Option<DateSpan> {
    let (start_ms, start_day) = match start {
        DateMark::Day(day) => (local_midnight(day, tz)?, day),
        DateMark::At(ms) => (ms, local_day(ms, tz)?),
    };
    let end_ms = match end {
        Some(DateMark::Day(day)) => next_midnight(day, tz),
        Some(DateMark::At(ms)) => Some(ms),
        None => None,
    }
    .filter(|end_ms| *end_ms > start_ms);
    let end_ms = match (end_ms, start, layout) {
        (Some(end_ms), _, _) => end_ms,
        (None, DateMark::At(_), ViewLayout::Schedule) => start_ms + SCHEDULE_DEFAULT_MS,
        (None, _, _) => next_midnight(start_day, tz)?,
    };
    Some(DateSpan { start_ms, end_ms })
}

impl DateSpan {
    pub(crate) fn overlaps(&self, from_ms: i64, to_ms: i64) -> bool {
        self.start_ms < to_ms && self.end_ms > from_ms
    }

    /// Local days the span touches, at most [`MAX_CALENDAR_DAYS`].
    pub(crate) fn days<Tz: TimeZone>(&self, tz: &Tz) -> Vec<NaiveDate> {
        let (Some(first), Some(last)) =
            (local_day(self.start_ms, tz), local_day(self.end_ms - 1, tz))
        else {
            return Vec::new();
        };
        first
            .iter_days()
            .take_while(|day| *day <= last)
            .take(MAX_CALENDAR_DAYS)
            .collect()
    }
}

fn local_day<Tz: TimeZone>(ms: i64, tz: &Tz) -> Option<NaiveDate> {
    let utc = DateTime::from_timestamp_millis(ms)?.naive_utc();
    Some(tz.from_utc_datetime(&utc).naive_local().date())
}

fn next_midnight<Tz: TimeZone>(day: NaiveDate, tz: &Tz) -> Option<i64> {
    local_midnight(day.checked_add_days(Days::new(1))?, tz)
}

/// When `day` begins in `tz`. Where clocks skip midnight, the first moment after the gap.
fn local_midnight<Tz: TimeZone>(day: NaiveDate, tz: &Tz) -> Option<i64> {
    let midnight = day.and_time(NaiveTime::MIN);
    // 25 hours of quarter hours also covers a zone that skipped a whole day.
    (0..=100).find_map(|quarter| {
        tz.from_local_datetime(&(midnight + TimeDelta::minutes(15 * quarter)))
            .earliest()
            .map(|moment| moment.timestamp_millis())
    })
}
