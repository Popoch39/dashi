//! The span of time analytics are asked for.

use jiff::{
    Timestamp, ToSpan as _, ZonedDateTime,
    civil::{DateTime, Time},
    tz::TimeZone,
};

use crate::Unit;

const MINUTE_IN_MILLISECONDS: i64 = 60_000;
/// The time zone to count in when the system does not name its own.
const FALLBACK_TIME_ZONE: &str = "UTC";

/// A span of time that ends now, in the time zone of the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    start: Timestamp,
    end: Timestamp,
    unit: Unit,
    /// One with an IANA name: the Server gives a wrong meaning to an offset.
    time_zone: TimeZone,
}

impl Period {
    /// The 7 calendar days that end with the one of `now`.
    pub fn last_7_days(now: &ZonedDateTime) -> Self {
        Self::last_days(7, now)
    }

    /// The `count` calendar days that end with the one of `now`, from midnight on, whatever
    /// the hours each of them has.
    fn last_days(count: i64, now: &ZonedDateTime) -> Self {
        let time_zone = match now.time_zone() {
            named if named.iana_name().is_some() => named.clone(),
            // Umami could not be told of it.
            _ => TimeZone::UTC,
        };
        let end = start_of_minute(now.timestamp());
        let today = time_zone.to_datetime(end).date();
        let first_day = today.saturating_sub((count - 1).days());
        let start = time_zone
            // Where the clocks change at midnight, the first instant of the day.
            .to_ambiguous_timestamp(first_day.to_datetime(Time::midnight()))
            .compatible()
            // Only fails at the two ends of the years jiff knows.
            .unwrap_or(end);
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

    /// When each of its units starts, in the time zone of the user.
    pub(crate) fn times(&self) -> impl Iterator<Item = DateTime> {
        let day_of = |time| self.time_zone.to_datetime(time).date();
        let last_day = day_of(self.end);
        match self.unit {
            Unit::Day => day_of(self.start)
                .series(1.day())
                .take_while(move |day| *day <= last_day)
                .map(|day| day.to_datetime(Time::midnight())),
        }
    }

    /// What tells a Server the Period, in every request for analytics.
    pub(crate) fn query(&self) -> [(&'static str, String); 3] {
        [
            ("startAt", self.start.as_millisecond().to_string()),
            ("endAt", self.end.as_millisecond().to_string()),
            (
                "timezone",
                self.time_zone
                    .iana_name()
                    .unwrap_or(FALLBACK_TIME_ZONE)
                    .to_owned(),
            ),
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
