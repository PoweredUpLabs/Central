//! CVS.BLK.140.005 — due dates are real dates, typed or picked, and shown the
//! way Anytype shows them ("Dec 10, 2026"), never as epoch milliseconds.

use db_core::PropertyValue;
use db_core::{format_date_ms, local_today_ymd, parse_date_input, parse_property_value};

const DEC_10_2026_MS: i64 = 1_796_860_800_000;

#[test]
fn picked_and_typed_dates_store_midnight_utc() {
    assert_eq!(parse_date_input("2026-12-10"), Some(DEC_10_2026_MS));
    assert_eq!(parse_date_input("Dec 10, 2026"), Some(DEC_10_2026_MS));
    assert_eq!(parse_date_input("December 10, 2026"), Some(DEC_10_2026_MS));
    assert_eq!(parse_date_input(" 1796860800000 "), Some(DEC_10_2026_MS));
    assert_eq!(parse_date_input(""), None);
    assert_eq!(parse_date_input("next someday"), None);
}

#[test]
fn today_and_tomorrow_follow_the_local_calendar() {
    let (y, m, d) = local_today_ymd();
    let today = format!("{y:04}-{m:02}-{d:02}");
    assert_eq!(parse_date_input("today"), parse_date_input(&today));
    let one_day = 24 * 60 * 60 * 1000;
    assert_eq!(
        parse_date_input("tomorrow"),
        parse_date_input(&today).map(|ms| ms + one_day)
    );
}

#[test]
fn dates_show_as_month_day_year() {
    assert_eq!(format_date_ms(DEC_10_2026_MS), "Dec 10, 2026");
    assert_eq!(
        format_date_ms(parse_date_input("2027-01-03").unwrap()),
        "Jan 3, 2027"
    );
}

#[test]
fn date_property_values_parse_to_date_time() {
    assert_eq!(
        parse_property_value("date", "2026-12-10"),
        PropertyValue::DateTime(DEC_10_2026_MS)
    );
    assert_eq!(
        parse_property_value("date", "not a date"),
        PropertyValue::Text("not a date".into())
    );
}
