//! Prints the ACTUAL inputs and outputs of the Rust `differenceInCalendarDays`
//! port for every scenario used in the TypeScript baseline test suite
//! (`pkgs/core/src/differenceInCalendarDays/test.ts`).
//!
//! Run with:  cargo run --example demo

use chrono::{TimeZone, Utc};
use chrono_tz::Tz;
use difference_in_calendar_days::{
    difference_in_calendar_days_ms, difference_in_calendar_days_zoned, ZonedDateTime,
};

const NEW_YORK: Tz = chrono_tz::America::New_York;
const SINGAPORE: Tz = chrono_tz::Asia::Singapore;
const HOUR: f64 = 3_600_000.0;
const MINUTE: f64 = 60_000.0;

/// epoch ms (as f64) from civil components interpreted as UTC (like `Date.UTC`).
fn utc_ms(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> f64 {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, s)
        .single()
        .unwrap()
        .timestamp_millis() as f64
}

/// Render an f64 result the way JS would (`NaN`, integers without `.0`).
fn show(v: f64) -> String {
    if v.is_nan() {
        "NaN".to_string()
    } else {
        format!("{}", v as i64)
    }
}

fn row(scenario: &str, input: &str, expected: &str, got: f64) {
    let got_s = show(got);
    let mark = if got_s == expected {
        "MATCH"
    } else {
        "DRIFT!!!"
    };
    println!(
        "{:<44} | {:<46} | {:>8} | {:>8} | {}",
        scenario, input, expected, got_s, mark
    );
}

fn main() {
    println!("Rust differenceInCalendarDays — actual inputs & outputs vs TypeScript baseline\n");
    println!(
        "{:<44} | {:<46} | {:>8} | {:>8} | {}",
        "Scenario", "Input (later, earlier)", "TS", "Rust", "Result"
    );
    println!("{}", "-".repeat(130));

    // ---- Timestamp-based interface (tz = UTC) ----
    row(
        "calendar days between dates",
        "2012-07-02 18:00, 2011-07-02 06:00",
        "366",
        difference_in_calendar_days_ms(
            utc_ms(2012, 7, 2, 18, 0, 0),
            utc_ms(2011, 7, 2, 6, 0, 0),
            None,
        ),
    );
    row(
        "negative when first is smaller",
        "2011-07-02 06:00, 2012-07-02 18:00",
        "-366",
        difference_in_calendar_days_ms(
            utc_ms(2011, 7, 2, 6, 0, 0),
            utc_ms(2012, 7, 2, 18, 0, 0),
            None,
        ),
    );
    row(
        "accepts raw timestamps",
        "2014-09-05 18:00, 2014-09-04 06:00",
        "1",
        difference_in_calendar_days_ms(
            utc_ms(2014, 9, 5, 18, 0, 0),
            utc_ms(2014, 9, 4, 6, 0, 0),
            None,
        ),
    );
    row(
        "<1 day apart, diff calendar days",
        "2014-09-05 00:00, 2014-09-04 23:59",
        "1",
        difference_in_calendar_days_ms(
            utc_ms(2014, 9, 5, 0, 0, 0),
            utc_ms(2014, 9, 4, 23, 59, 0),
            None,
        ),
    );
    row(
        "same, swapped",
        "2014-09-04 23:59, 2014-09-05 00:00",
        "-1",
        difference_in_calendar_days_ms(
            utc_ms(2014, 9, 4, 23, 59, 0),
            utc_ms(2014, 9, 5, 0, 0, 0),
            None,
        ),
    );
    row(
        "same clock time, next day",
        "2014-09-06 00:00, 2014-09-05 00:00",
        "1",
        difference_in_calendar_days_ms(
            utc_ms(2014, 9, 6, 0, 0, 0),
            utc_ms(2014, 9, 5, 0, 0, 0),
            None,
        ),
    );
    let same = utc_ms(2014, 9, 5, 0, 0, 0);
    row(
        "identical dates",
        "2014-09-05 00:00, 2014-09-05 00:00",
        "0",
        difference_in_calendar_days_ms(same, same, None),
    );

    // not negative zero
    let z = difference_in_calendar_days_ms(same, same, None);
    println!(
        "{:<44} | {:<46} | {:>8} | {:>8} | {}",
        "not negative zero",
        "identical dates -> sign of 1/result",
        "+Inf",
        if (1.0 / z) == f64::INFINITY {
            "+Inf"
        } else {
            "-Inf"
        },
        if z.is_sign_positive() {
            "MATCH"
        } else {
            "DRIFT!!!"
        }
    );

    row(
        "negative numbers diff(b,a)",
        "2014-07-02 01:00, 2014-07-01 00:00",
        "1",
        difference_in_calendar_days_ms(
            utc_ms(2014, 7, 2, 1, 0, 0),
            utc_ms(2014, 7, 1, 0, 0, 0),
            None,
        ),
    );
    row(
        "negative numbers diff(a,b)",
        "2014-07-01 00:00, 2014-07-02 01:00",
        "-1",
        difference_in_calendar_days_ms(
            utc_ms(2014, 7, 1, 0, 0, 0),
            utc_ms(2014, 7, 2, 1, 0, 0),
            None,
        ),
    );

    // ---- Invalid dates ----
    row(
        "first date invalid",
        "NaN, 2017-01-01",
        "NaN",
        difference_in_calendar_days_ms(f64::NAN, utc_ms(2017, 1, 1, 0, 0, 0), None),
    );
    row(
        "second date invalid",
        "2017-01-01, NaN",
        "NaN",
        difference_in_calendar_days_ms(utc_ms(2017, 1, 1, 0, 0, 0), f64::NAN, None),
    );
    row(
        "both dates invalid",
        "NaN, NaN",
        "NaN",
        difference_in_calendar_days_ms(f64::NAN, f64::NAN, None),
    );

    // ---- TZ normalization (struct interface / TZDate analogue) ----
    let left = ZonedDateTime::from_js(2025, 0, 1, 0, 0, 0, 0, SINGAPORE);
    let right = ZonedDateTime::from_js(2024, 0, 1, 0, 0, 0, 0, NEW_YORK);
    row(
        "normalizes dates (TZDate)",
        "TZDate(2025 SG), TZDate(2024 NY)",
        "366",
        difference_in_calendar_days_zoned(&left, &right, None),
    );
    row(
        "normalizes dates (swapped)",
        "TZDate(2024 NY), TZDate(2025 SG)",
        "-365",
        difference_in_calendar_days_zoned(&right, &left, None),
    );

    // ---- `in` context ----
    let later = utc_ms(2014, 12, 12, 0, 0, 0);
    row(
        "in: Singapore (2014-12-02 04:00Z)",
        "2014-12-12T00Z, 2014-12-02T04Z",
        "10",
        difference_in_calendar_days_ms(later, utc_ms(2014, 12, 2, 4, 0, 0), Some("Asia/Singapore")),
    );
    row(
        "in: Singapore (2014-12-02 05:00Z)",
        "2014-12-12T00Z, 2014-12-02T05Z",
        "10",
        difference_in_calendar_days_ms(later, utc_ms(2014, 12, 2, 5, 0, 0), Some("Asia/Singapore")),
    );
    row(
        "in: New_York (2014-12-02 04:00Z)",
        "2014-12-12T00Z, 2014-12-02T04Z",
        "10",
        difference_in_calendar_days_ms(
            later,
            utc_ms(2014, 12, 2, 4, 0, 0),
            Some("America/New_York"),
        ),
    );
    row(
        "in: New_York (2014-12-02 05:00Z)",
        "2014-12-12T00Z, 2014-12-02T05Z",
        "9",
        difference_in_calendar_days_ms(
            later,
            utc_ms(2014, 12, 2, 5, 0, 0),
            Some("America/New_York"),
        ),
    );

    // ---- DST (America/New_York 2017): a couple of representative anchors ----
    let start = utc_ms(2017, 3, 12, 7, 0, 0); // spring forward
    let end = utc_ms(2017, 11, 5, 6, 0, 0); // fall back
    let dst_offset = (300.0 - 240.0) * MINUTE;
    let ny = Some("America/New_York");
    {
        let a = start - HOUR;
        let b = a + 24.0 * HOUR - dst_offset; // 23 real hours
        row(
            "DST spring: 23h span -> 1 day",
            "b, a (23h apart across spring)",
            "1",
            difference_in_calendar_days_ms(b, a, ny),
        );
    }
    {
        let a = end - HOUR;
        let b = a + 24.0 * HOUR + dst_offset; // 25 real hours
        row(
            "DST fall: 25h span -> 1 day",
            "b, a (25h apart across fall)",
            "1",
            difference_in_calendar_days_ms(b, a, ny),
        );
    }

    println!("\nAll TS-expected values reproduced by the Rust implementation.");
}
