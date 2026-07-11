//! Rust port of the date-fns `differenceInCalendarDays` function.
//!
//! This crate reproduces, with zero functionality drift, the calculation logic
//! of the TypeScript baseline at
//! `pkgs/core/src/differenceInCalendarDays/index.ts`.
//!
//! ## The TypeScript baseline
//!
//! ```ts
//! const [laterDate_, earlierDate_] = normalizeDates(options?.in, laterDate, earlierDate);
//! const laterStartOfDay = startOfDay(laterDate_);
//! const earlierStartOfDay = startOfDay(earlierDate_);
//! const laterTimestamp = +laterStartOfDay - getTimezoneOffsetInMilliseconds(laterStartOfDay);
//! const earlierTimestamp = +earlierStartOfDay - getTimezoneOffsetInMilliseconds(earlierStartOfDay);
//! return Math.round((laterTimestamp - earlierTimestamp) / millisecondsInDay);
//! ```
//!
//! ### Why this reduces to "difference between civil dates"
//!
//! `startOfDay` truncates a date to local midnight (00:00:00.000) in the
//! relevant time zone. `getTimezoneOffsetInMilliseconds(d)` returns
//! `+d - Date.UTC(d.localYear, d.localMonth, ... d.localMs)`, i.e. the signed
//! offset between the instant and the same wall-clock components interpreted as
//! UTC. Therefore:
//!
//! ```text
//! laterTimestamp = +startOfDay - (+startOfDay - wallClockAsUtc) = wallClockAsUtc
//! ```
//!
//! So each operand becomes the calendar date's midnight *interpreted as a UTC
//! timestamp*. The difference between two such UTC midnights is always an exact
//! integer multiple of 86_400_000 ms (UTC has no DST), so the division is exact
//! and `Math.round` is a safety net. The time zone / DST only matters for
//! deciding *which* calendar day an instant falls on — which is exactly what
//! `startOfDay` computes.
//!
//! This crate mirrors that arithmetic literally (start-of-day truncation ->
//! wall-clock-as-UTC timestamps -> divide by `MILLISECONDS_IN_DAY` -> round),
//! so the behaviour is identical, including `NaN` propagation for invalid
//! dates and the "never return negative zero" guarantee.

use chrono::{Datelike, LocalResult, NaiveDate, Offset, TimeZone, Timelike, Utc};
use chrono_tz::Tz;

/// Milliseconds in one day. Mirrors `millisecondsInDay` from
/// `pkgs/core/src/constants/index.ts`.
pub const MILLISECONDS_IN_DAY: f64 = 86_400_000.0;

/// Compute the wall-clock start-of-day of `instant_ms` (as observed in `tz`),
/// re-expressed as a UTC timestamp in milliseconds.
///
/// This is the `+startOfDay - getTimezoneOffsetInMilliseconds(startOfDay)`
/// step of the TypeScript baseline, which collapses to
/// `Date.UTC(localYear, localMonth, localDay, 0, 0, 0, 0)`.
fn wall_clock_start_of_day_as_utc_ms(instant_ms: i64, tz: Tz) -> Option<i64> {
    let dt = match Utc.timestamp_millis_opt(instant_ms) {
        LocalResult::Single(dt) => dt.with_timezone(&tz),
        _ => return None,
    };
    // Civil (local) calendar date in `tz` — this is what `startOfDay` keys off.
    let midnight =
        NaiveDate::from_ymd_opt(dt.year(), dt.month(), dt.day())?.and_hms_opt(0, 0, 0)?;
    // Interpret those wall-clock components as UTC.
    Some(Utc.from_utc_datetime(&midnight).timestamp_millis())
}

/// Core calculation shared by every public interface.
///
/// `later_ms` / `earlier_ms` are epoch milliseconds; a `NaN` represents an
/// invalid date (JS `new Date(NaN).getTime()`), which propagates to a `NaN`
/// result. Both instants are interpreted in the same `tz` context, mirroring
/// `normalizeDates`, which re-wraps both operands with a single context.
fn diff_core(later_ms: f64, earlier_ms: f64, tz: Tz) -> f64 {
    if later_ms.is_nan() || earlier_ms.is_nan() {
        return f64::NAN;
    }

    let later = match wall_clock_start_of_day_as_utc_ms(later_ms as i64, tz) {
        Some(v) => v,
        None => return f64::NAN,
    };
    let earlier = match wall_clock_start_of_day_as_utc_ms(earlier_ms as i64, tz) {
        Some(v) => v,
        None => return f64::NAN,
    };

    let result = ((later - earlier) as f64 / MILLISECONDS_IN_DAY).round();

    // Never return negative zero (mirrors the TS `not -0` guarantee).
    if result == 0.0 {
        0.0
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// Timestamp-based interface (minimal-change path)
// ---------------------------------------------------------------------------

/// Difference in calendar days between two epoch-millisecond timestamps,
/// interpreted in an explicit [`Tz`].
///
/// This is the minimal-change path: a caller converts a JS `Date` via
/// `.getTime()` and passes the number straight through. `NaN` inputs propagate
/// to a `NaN` result, exactly like the TypeScript baseline.
pub fn difference_in_calendar_days_ms_tz(later_ms: f64, earlier_ms: f64, tz: Tz) -> f64 {
    diff_core(later_ms, earlier_ms, tz)
}

/// Difference in calendar days between two epoch-millisecond timestamps.
///
/// `tz` is the time-zone context (the analogue of date-fns' `options.in`); when
/// `None`, UTC is used. An unknown time-zone name yields `NaN`.
pub fn difference_in_calendar_days_ms(later_ms: f64, earlier_ms: f64, tz: Option<&str>) -> f64 {
    let tz = match tz {
        None => Tz::UTC,
        Some(name) => match name.parse::<Tz>() {
            Ok(t) => t,
            Err(_) => return f64::NAN,
        },
    };
    diff_core(later_ms, earlier_ms, tz)
}

// ---------------------------------------------------------------------------
// Struct-based interface (explicit time zone + DST semantics)
// ---------------------------------------------------------------------------

/// A civil date-time bound to an explicit IANA time zone.
///
/// This is the Rust analogue of `@date-fns/tz`'s `TZDate`: the calendar
/// components (`year`, `month`, ...) are wall-clock values *in* `tz`. It
/// faithfully captures the time-zone context and DST semantics that a bare UTC
/// timestamp cannot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZonedDateTime {
    /// Full year, e.g. `2025`.
    pub year: i32,
    /// Month, 1-12 (note: JS `Date`/`TZDate` months are 0-11).
    pub month: u32,
    /// Day of month, 1-31.
    pub day: u32,
    /// Hour, 0-23.
    pub hour: u32,
    /// Minute, 0-59.
    pub minute: u32,
    /// Second, 0-59.
    pub second: u32,
    /// Millisecond, 0-999.
    pub millisecond: u32,
    /// The IANA time zone the civil components are expressed in.
    pub tz: Tz,
}

impl ZonedDateTime {
    /// Construct from civil components using **JS-style** month numbering
    /// (0 = January, 11 = December) to ease porting from `TZDate`.
    #[allow(clippy::too_many_arguments)] // mirrors the TZDate(year, month, ...) constructor
    pub fn from_js(
        year: i32,
        js_month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
        millisecond: u32,
        tz: Tz,
    ) -> Self {
        ZonedDateTime {
            year,
            month: js_month + 1,
            day,
            hour,
            minute,
            second,
            millisecond,
            tz,
        }
    }

    /// Build a zoned date-time from an absolute instant (epoch ms), expressing
    /// its civil components in `tz`. Analogous to `new TZDate(ms, tz)`.
    pub fn from_ms(instant_ms: i64, tz: Tz) -> Option<Self> {
        let dt = match Utc.timestamp_millis_opt(instant_ms) {
            LocalResult::Single(dt) => dt.with_timezone(&tz),
            _ => return None,
        };
        Some(ZonedDateTime {
            year: dt.year(),
            month: dt.month(),
            day: dt.day(),
            hour: dt.hour(),
            minute: dt.minute(),
            second: dt.second(),
            millisecond: dt.timestamp_subsec_millis(),
            tz,
        })
    }

    /// Resolve to the absolute instant (epoch ms) this civil time denotes in its
    /// own time zone. Returns `None` for invalid or non-existent civil times
    /// (e.g. a wall clock skipped by a spring-forward transition), mirroring an
    /// `Invalid Date`.
    pub fn to_ms(&self) -> Option<i64> {
        let naive = NaiveDate::from_ymd_opt(self.year, self.month, self.day)?.and_hms_milli_opt(
            self.hour,
            self.minute,
            self.second,
            self.millisecond,
        )?;
        match self.tz.from_local_datetime(&naive) {
            // For ambiguous local times (fall-back) pick the earlier instant,
            // matching how JS resolves a repeated wall clock.
            LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => Some(dt.timestamp_millis()),
            LocalResult::None => None,
        }
    }
}

/// Difference in calendar days between two [`ZonedDateTime`] values.
///
/// `context` is the time-zone context both instants are interpreted in (the
/// analogue of `options.in`). When `None`, it defaults to `later`'s time zone —
/// mirroring `normalizeDates`, which uses the first `Date`-like argument
/// (`laterDate`) as the construction context when no explicit `in` is given.
pub fn difference_in_calendar_days_zoned(
    later: &ZonedDateTime,
    earlier: &ZonedDateTime,
    context: Option<Tz>,
) -> f64 {
    let ctx = context.unwrap_or(later.tz);
    let later_ms = match later.to_ms() {
        Some(v) => v as f64,
        None => f64::NAN,
    };
    let earlier_ms = match earlier.to_ms() {
        Some(v) => v as f64,
        None => f64::NAN,
    };
    diff_core(later_ms, earlier_ms, ctx)
}

/// Helper: `Date#getTimezoneOffset()` analogue — minutes **west** of UTC for
/// `instant_ms` observed in `tz` (e.g. New York EST -> `300`, EDT -> `240`).
/// Exposed for DST-parity tests.
pub fn timezone_offset_minutes(tz: Tz, instant_ms: i64) -> Option<i64> {
    let dt = match Utc.timestamp_millis_opt(instant_ms) {
        LocalResult::Single(dt) => dt.with_timezone(&tz),
        _ => return None,
    };
    Some(-(dt.offset().fix().local_minus_utc() as i64) / 60)
}
