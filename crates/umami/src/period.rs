//! The span of time analytics are asked for.

use jiff::{
    Timestamp, ToSpan as _, ZonedDateTime,
    civil::{DateTime, Time},
    tz::TimeZone,
};

use crate::Unit;

const MINUTE_IN_MILLISECONDS: i64 = 60_000;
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
    /// The 7 calendar days that end with the one of `now`.
    pub fn last_7_days(now: &ZonedDateTime) -> Self {
        Self::last_days(7, now)
    }

    /// The `count` calendar days that end with the one of `now`, from midnight on, whatever
    /// the hours each of them has.
    fn last_days(count: i64, now: &ZonedDateTime) -> Self {
        let time_zone = now.time_zone();
        let (now, name) = match time_zone.iana_name() {
            Some(name) if !time_zone.is_unknown() => (now.clone(), name),
            _ => (now.with_time_zone(TimeZone::UTC), FALLBACK_TIME_ZONE),
        };
        let end = start_of_minute(now.timestamp()).to_zoned_datetime(now.time_zone().clone());
        let first_day = now.date().saturating_sub((count - 1).days());
        let start = now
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
            time_zone: name.to_owned(),
        }
    }

    /// How much time each point of its traffic covers.
    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// When each of its units starts, in the time zone of the user.
    pub(crate) fn times(&self) -> impl Iterator<Item = DateTime> {
        let last_day = self.end.date();
        match self.unit {
            Unit::Day => self
                .start
                .date()
                .series(1.day())
                .take_while(move |day| *day <= last_day)
                .map(|day| day.to_datetime(Time::midnight())),
        }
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

/// The end of a Period is rounded down to the minute: v3.5.1 compares whole hours only when it
/// is later than its own clock, which may be slightly behind.
fn start_of_minute(time: Timestamp) -> Timestamp {
    let milliseconds = time.as_millisecond();
    let minute = milliseconds - milliseconds.rem_euclid(MINUTE_IN_MILLISECONDS);
    Timestamp::from_millisecond(minute).unwrap_or(time)
}
