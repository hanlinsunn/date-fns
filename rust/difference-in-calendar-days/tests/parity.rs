//! Parity tests ported from
//! `pkgs/core/src/differenceInCalendarDays/test.ts`.
//!
//! Each Rust test corresponds to a `it(...)` case in the TypeScript suite and
//! asserts the exact same expected value, exercised through BOTH the
//! timestamp-based and the struct-based interfaces where applicable.

use chrono::{TimeZone, Utc};
use chrono_tz::Tz;
use difference_in_calendar_days::{
    difference_in_calendar_days_ms, difference_in_calendar_days_ms_tz,
    difference_in_calendar_days_zoned, timezone_offset_minutes, ZonedDateTime,
};

const NEW_YORK: Tz = chrono_tz::America::New_York;
const SINGAPORE: Tz = chrono_tz::Asia::Singapore;

const HOUR: f64 = 3_600_000.0;
const MINUTE: f64 = 60_000.0;

/// Build an epoch-ms value (as `f64`) from civil components interpreted as UTC.
/// `month` is 1-based here. This mirrors `Date.UTC(...)`, giving results that
/// are independent of the machine's local time zone (like running the TS suite
/// with `TZ=UTC`).
fn utc_ms(year: i32, month: u32, day: u32, hour: u32, min: u32, sec: u32) -> f64 {
    Utc.with_ymd_and_hms(year, month, day, hour, min, sec)
        .single()
        .expect("valid utc datetime")
        .timestamp_millis() as f64
}

// ---------------------------------------------------------------------------
// Basic behaviour
// ---------------------------------------------------------------------------

#[test]
fn returns_number_of_calendar_days_between_dates() {
    // TS: new Date(2012, 6, 2, 18, 0), new Date(2011, 6, 2, 6, 0) => 366
    let later = utc_ms(2012, 7, 2, 18, 0, 0);
    let earlier = utc_ms(2011, 7, 2, 6, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(later, earlier, None), 366.0);
    assert_eq!(
        difference_in_calendar_days_ms_tz(later, earlier, Tz::UTC),
        366.0
    );
}

#[test]
fn returns_negative_number_when_first_date_is_smaller() {
    // TS: new Date(2011, 6, 2, 6, 0), new Date(2012, 6, 2, 18, 0) => -366
    let later = utc_ms(2011, 7, 2, 6, 0, 0);
    let earlier = utc_ms(2012, 7, 2, 18, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(later, earlier, None), -366.0);
}

#[test]
fn accepts_timestamps() {
    // TS: new Date(2014, 8, 5, 18, 0).getTime(), new Date(2014, 8, 4, 6, 0).getTime() => 1
    let later = utc_ms(2014, 9, 5, 18, 0, 0);
    let earlier = utc_ms(2014, 9, 4, 6, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(later, earlier, None), 1.0);
}

// ---------------------------------------------------------------------------
// Edge cases
// ---------------------------------------------------------------------------

#[test]
fn less_than_a_day_apart_but_different_calendar_days() {
    // TS: new Date(2014, 8, 5, 0, 0), new Date(2014, 8, 4, 23, 59) => 1
    let later = utc_ms(2014, 9, 5, 0, 0, 0);
    let earlier = utc_ms(2014, 9, 4, 23, 59, 0);
    assert_eq!(difference_in_calendar_days_ms(later, earlier, None), 1.0);
}

#[test]
fn swapped_dates_less_than_a_day_apart() {
    // TS: new Date(2014, 8, 4, 23, 59), new Date(2014, 8, 5, 0, 0) => -1
    let later = utc_ms(2014, 9, 4, 23, 59, 0);
    let earlier = utc_ms(2014, 9, 5, 0, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(later, earlier, None), -1.0);
}

#[test]
fn same_time_values() {
    // TS: new Date(2014, 8, 6, 0, 0), new Date(2014, 8, 5, 0, 0) => 1
    let later = utc_ms(2014, 9, 6, 0, 0, 0);
    let earlier = utc_ms(2014, 9, 5, 0, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(later, earlier, None), 1.0);
}

#[test]
fn same_dates_return_zero() {
    // TS: new Date(2014, 8, 5, 0, 0), new Date(2014, 8, 5, 0, 0) => 0
    let d = utc_ms(2014, 9, 5, 0, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(d, d, None), 0.0);
}

#[test]
fn does_not_return_negative_zero() {
    // TS: `not -0` guarantee for identical dates.
    let d = utc_ms(2014, 9, 5, 0, 0, 0);
    let result = difference_in_calendar_days_ms(d, d, None);
    assert_eq!(result, 0.0);
    // In IEEE-754, +0.0 and -0.0 compare equal; distinguish via signum/recip.
    assert!(result.is_sign_positive(), "result must be +0, not -0");
    assert_eq!(
        1.0f64 / result,
        f64::INFINITY,
        "1/result must be +Inf (not -Inf)"
    );
}

#[test]
fn works_with_negative_numbers() {
    // TS: a = new Date(2014, 6, 1); b = new Date(2014, 6, 2, 1);
    // diff(b, a) => 1 ; diff(a, b) => -1
    let a = utc_ms(2014, 7, 1, 0, 0, 0);
    let b = utc_ms(2014, 7, 2, 1, 0, 0);
    assert_eq!(difference_in_calendar_days_ms(b, a, None), 1.0);
    assert_eq!(difference_in_calendar_days_ms(a, b, None), -1.0);
}

// ---------------------------------------------------------------------------
// Invalid dates -> NaN
// ---------------------------------------------------------------------------

#[test]
fn nan_if_first_date_invalid() {
    let earlier = utc_ms(2017, 1, 1, 0, 0, 0);
    assert!(difference_in_calendar_days_ms(f64::NAN, earlier, None).is_nan());
}

#[test]
fn nan_if_second_date_invalid() {
    let later = utc_ms(2017, 1, 1, 0, 0, 0);
    assert!(difference_in_calendar_days_ms(later, f64::NAN, None).is_nan());
}

#[test]
fn nan_if_both_dates_invalid() {
    assert!(difference_in_calendar_days_ms(f64::NAN, f64::NAN, None).is_nan());
}

#[test]
fn nan_with_context_and_invalid_date() {
    // TS: differenceInCalendarDays(NaN, Date.now(), { in: tz("America/New_York") }) => NaN
    let now = Utc::now().timestamp_millis() as f64;
    assert!(difference_in_calendar_days_ms(f64::NAN, now, Some("America/New_York")).is_nan());
    assert!(difference_in_calendar_days_ms(f64::NAN, now, None).is_nan());
}

// ---------------------------------------------------------------------------
// Time-zone normalization (struct-based interface, TZDate analogue)
// ---------------------------------------------------------------------------

#[test]
fn normalizes_the_dates() {
    // TS:
    //   dateLeft  = new TZDate(2025, 0, 1, "Asia/Singapore")
    //   dateRight = new TZDate(2024, 0, 1, "America/New_York")
    //   diff(dateLeft, dateRight)  => 366
    //   diff(dateRight, dateLeft)  => -365
    let date_left = ZonedDateTime::from_js(2025, 0, 1, 0, 0, 0, 0, SINGAPORE);
    let date_right = ZonedDateTime::from_js(2024, 0, 1, 0, 0, 0, 0, NEW_YORK);

    // context defaults to the `later` argument's tz, mirroring normalizeDates.
    assert_eq!(
        difference_in_calendar_days_zoned(&date_left, &date_right, None),
        366.0
    );
    assert_eq!(
        difference_in_calendar_days_zoned(&date_right, &date_left, None),
        -365.0
    );
}

// ---------------------------------------------------------------------------
// `in` context (struct-based interface + timestamp interface)
// ---------------------------------------------------------------------------

#[test]
fn allows_to_specify_the_context() {
    // TS uses absolute UTC instants + { in: tz(...) }.
    let later = utc_ms(2014, 12, 12, 0, 0, 0); // 2014-12-12T00:00:00Z

    // Asia/Singapore
    assert_eq!(
        difference_in_calendar_days_ms(later, utc_ms(2014, 12, 2, 4, 0, 0), Some("Asia/Singapore")),
        10.0
    );
    assert_eq!(
        difference_in_calendar_days_ms(later, utc_ms(2014, 12, 2, 5, 0, 0), Some("Asia/Singapore")),
        10.0
    );

    // America/New_York
    assert_eq!(
        difference_in_calendar_days_ms(
            later,
            utc_ms(2014, 12, 2, 4, 0, 0),
            Some("America/New_York")
        ),
        10.0
    );
    assert_eq!(
        difference_in_calendar_days_ms(
            later,
            utc_ms(2014, 12, 2, 5, 0, 0),
            Some("America/New_York")
        ),
        9.0
    );

    // Same four cases through the struct-based interface: construct each instant
    // as a UTC civil time, then reinterpret it in the explicit context tz.
    let later_z = ZonedDateTime::from_ms(later as i64, Tz::UTC).unwrap();
    let e_04 = ZonedDateTime::from_ms(utc_ms(2014, 12, 2, 4, 0, 0) as i64, Tz::UTC).unwrap();
    let e_05 = ZonedDateTime::from_ms(utc_ms(2014, 12, 2, 5, 0, 0) as i64, Tz::UTC).unwrap();
    assert_eq!(
        difference_in_calendar_days_zoned(&later_z, &e_04, Some(SINGAPORE)),
        10.0
    );
    assert_eq!(
        difference_in_calendar_days_zoned(&later_z, &e_05, Some(SINGAPORE)),
        10.0
    );
    assert_eq!(
        difference_in_calendar_days_zoned(&later_z, &e_04, Some(NEW_YORK)),
        10.0
    );
    assert_eq!(
        difference_in_calendar_days_zoned(&later_z, &e_05, Some(NEW_YORK)),
        9.0
    );
}

// ---------------------------------------------------------------------------
// DST-transition behaviour (analogous to the TS DST block)
//
// Uses America/New_York and its 2017 transitions:
//   spring forward: 2017-03-12 02:00 EST -> 03:00 EDT  (instant 07:00Z)
//   fall back:      2017-11-05 02:00 EDT -> 01:00 EST  (instant 06:00Z)
// The `start`/`end` and `dstOffset` mirror the TS test's derived values.
// ---------------------------------------------------------------------------

#[test]
fn tz_offsets_are_as_expected() {
    // Sanity: EST is 300 min west, EDT is 240 min west of UTC.
    let start = utc_ms(2017, 3, 12, 7, 0, 0) as i64; // just after spring forward -> EDT
    let end = utc_ms(2017, 11, 5, 6, 0, 0) as i64; // just after fall back -> EST
    assert_eq!(timezone_offset_minutes(NEW_YORK, start).unwrap(), 240);
    assert_eq!(timezone_offset_minutes(NEW_YORK, end).unwrap(), 300);
}

#[test]
fn works_across_dst_start_and_end() {
    let tz = Some("America/New_York");
    let start = utc_ms(2017, 3, 12, 7, 0, 0); // DST starts (spring forward)
    let end = utc_ms(2017, 11, 5, 6, 0, 0); // Standard time starts (fall back)

    // dstOffset = (offset(end) - offset(start)) * MINUTE = (300 - 240) * 60000
    let dst_offset = (300.0 - 240.0) * MINUTE;

    let diff = |later: f64, earlier: f64| difference_in_calendar_days_ms(later, earlier, tz);

    // ---- TEST DST START (SPRING) ----
    // anchor to one hour before the boundary
    {
        let a = start - HOUR;
        let b = a + 24.0 * HOUR - dst_offset;
        let c = a + 48.0 * HOUR - dst_offset;
        assert_eq!(diff(c, b), 1.0); // normal 24-hour day
        assert_eq!(diff(b, a), 1.0); // 23 hours -> 1 day
        assert_eq!(diff(c, a), 2.0); // 47 hours -> 2 days
    }
    // anchor exactly at the boundary
    {
        let a = start;
        let b = a + 24.0 * HOUR;
        let c = a + 48.0 * HOUR;
        assert_eq!(diff(c, b), 1.0);
        assert_eq!(diff(b, a), 1.0);
        assert_eq!(diff(c, a), 2.0);
    }

    // ---- TEST DST END (FALL) ----
    // diffs across a "fall back" boundary won't report a full day until 25h elapse
    {
        let a = end - HOUR / 2.0;
        let b = a + 24.0 * HOUR + dst_offset - 15.0 * MINUTE;
        let c = a + 48.0 * HOUR + dst_offset - 15.0 * MINUTE;
        assert_eq!(diff(c, b), 1.0);
        assert_eq!(diff(b, a), 1.0); // 24.75 hours but 1 calendar day
        assert_eq!(diff(c, a), 2.0); // 49.75 hours but 2 calendar days
    }
    // anchor to one hour before the boundary
    {
        let a = end - HOUR;
        let b = a + 24.0 * HOUR + dst_offset;
        let c = a + 48.0 * HOUR + dst_offset;
        assert_eq!(diff(c, b), 1.0);
        assert_eq!(diff(b, a), 1.0); // 25 hours -> 1 day
        assert_eq!(diff(c, a), 2.0); // 49 hours -> 2 days
    }
    // anchor to one hour after the boundary
    {
        let a = end + HOUR;
        let b = a + 24.0 * HOUR;
        let c = a + 48.0 * HOUR;
        assert_eq!(diff(c, b), 1.0);
        assert_eq!(diff(b, a), 1.0);
        assert_eq!(diff(c, a), 2.0);
    }
    // anchor exactly at the boundary
    {
        let a = end;
        let b = a + 24.0 * HOUR;
        let c = a + 48.0 * HOUR;
        assert_eq!(diff(b, a), 1.0);
        assert_eq!(diff(c, a), 2.0);
    }
}
