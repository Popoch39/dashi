//! The span of time analytics are asked for.

use jiff::{
    Timestamp, ToSpan as _, ZonedDateTime,
    civil::{DateTime, Time},
    tz::TimeZone,
};

use crate::Unit;

const MINUTE_IN_MILLISECONDS: i64 = 60_000;
const HOURS_PER_DAY: i64 = 24;
/// The time zone to count in when the system does not name its own, which Umami could not be
/// told.
const FALLBACK_TIME_ZONE: &str = "UTC";

/// A span of time that ends now, in the time zone of the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    start: ZonedDateTime,
    end: ZonedDateTime,
    unit: Unit,
    /// The IANA name of the time zone: the Server gives a wrong meaning to an offset.
    time_zone: String,
}

impl Period {
    /// The 24 hours that end with the one of `now`, from the beginning of the first.
    pub fn last_24_hours(now: &ZonedDateTime) -> Self {
        let (end, time_zone) = end_at(now);
        // Elapsed hours: the Period is as long as ever when the clocks change inside it.
        let start = end
            .saturating_sub(i64::from(end.minute()).minutes())
            .saturating_sub((HOURS_PER_DAY - 1).hours());
        Self {
            start,
            end,
            unit: Unit::Hour,
            time_zone,
        }
    }

    /// The 7 calendar days that end with the one of `now`.
    pub fn last_7_days(now: &ZonedDateTime) -> Self {
        Self::last_days(7, now)
    }

    /// The 30 calendar days that end with the one of `now`.
    pub fn last_30_days(now: &ZonedDateTime) -> Self {
        Self::last_days(30, now)
    }

    /// The `count` calendar days that end with the one of `now`, from midnight on, whatever
    /// the hours each of them has.
    fn last_days(count: i64, now: &ZonedDateTime) -> Self {
        let (end, time_zone) = end_at(now);
        let first_day = end.date().saturating_sub((count - 1).days());
        let start = end
            .time_zone()
            // Where the clocks change at midnight, the first instant of the day.
            .to_ambiguous_zoned_datetime(first_day.to_datetime(Time::midnight()))
            .compatible()
            // Only fails at the two ends of the years jiff knows.
            .unwrap_or_else(|_| end.clone());
        Self {
            start,
            end,
            unit: Unit::Day,
            time_zone,
        }
    }

    /// How much time each point of its traffic covers.
    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// When each of its units starts, in the time zone of the user, as Umami names it.
    pub(crate) fn times(&self) -> Vec<DateTime> {
        match self.unit {
            Unit::Hour => self.hours(),
            Unit::Day => self.days(),
        }
    }

    fn days(&self) -> Vec<DateTime> {
        let last_day = self.end.date();
        self.start
            .date()
            .series(1.day())
            .take_while(|day| *day <= last_day)
            .map(|day| day.to_datetime(Time::midnight()))
            .collect()
    }

    /// Counted in elapsed time, so that an hour the clocks skip is not there. One they repeat is
    /// there once, as Umami counts both together: 24 hours then have 23 different names.
    fn hours(&self) -> Vec<DateTime> {
        let last = self.end.timestamp();
        let mut hours: Vec<_> = self
            .start
            .timestamp()
            .series(1.hour())
            .take_while(|time| *time <= last)
            .map(|time| {
                let local = time.to_zoned_datetime(self.start.time_zone().clone());
                local.date().at(local.hour(), 0, 0, 0)
            })
            .collect();
        hours.dedup();
        hours
    }

    pub(crate) fn start(&self) -> &ZonedDateTime {
        &self.start
    }

    pub(crate) fn end(&self) -> &ZonedDateTime {
        &self.end
    }

    /// What tells a Server the Period, in every request for analytics.
    pub(crate) fn query(&self) -> [(&'static str, String); 3] {
        self.query_in(&self.time_zone)
    }

    /// The same, for a Server that has to cut the Period in another time zone.
    pub(crate) fn query_in(&self, time_zone: &str) -> [(&'static str, String); 3] {
        let milliseconds = |time: &ZonedDateTime| time.timestamp().as_millisecond().to_string();
        [
            ("startAt", milliseconds(&self.start)),
            ("endAt", milliseconds(&self.end)),
            ("timezone", time_zone.to_owned()),
        ]
    }
}

/// When a Period that ends `now` does, and the name of the time zone it is counted in.
fn end_at(now: &ZonedDateTime) -> (ZonedDateTime, String) {
    let time_zone = now.time_zone();
    let (time_zone, name) = match time_zone.iana_name() {
        Some(name) if !time_zone.is_unknown() => (time_zone.clone(), name),
        _ => (TimeZone::UTC, FALLBACK_TIME_ZONE),
    };
    let end = start_of_minute(now.timestamp()).to_zoned_datetime(time_zone);
    (end, name.to_owned())
}

/// The end of a Period is rounded down to the minute: v3.5.1 compares whole hours only when it
/// is later than its own clock, which may be slightly behind.
fn start_of_minute(time: Timestamp) -> Timestamp {
    let milliseconds = time.as_millisecond();
    let minute = milliseconds - milliseconds.rem_euclid(MINUTE_IN_MILLISECONDS);
    Timestamp::from_millisecond(minute).unwrap_or(time)
}
