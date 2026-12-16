//! The spans of time analytics are asked for.

use jiff::{RoundMode, Span, Unit, ZonedDateTime, ZonedDateTimeRound, tz::TimeZone};

/// The span of time the analytics of a Website are asked for, ending now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    start: ZonedDateTime,
    end: ZonedDateTime,
}

impl Period {
    /// 7 whole calendar days in the time zone of `now`, today included: from midnight 6 days
    /// before to `now`.
    pub fn last_7_days(now: &ZonedDateTime) -> Self {
        let end = this_minute(&in_named_time_zone(now));
        // Only the first days of the calendar, in the year -9999, have no such start.
        let start = end
            .checked_sub(Span::new().days(6))
            .and_then(|day| day.start_of_day())
            .unwrap_or_else(|_| end.clone());
        Self { start, end }
    }

    pub(crate) fn start(&self) -> &ZonedDateTime {
        &self.start
    }

    pub(crate) fn end(&self) -> &ZonedDateTime {
        &self.end
    }

    /// The IANA name of the time zone its days are counted in.
    pub(crate) fn time_zone(&self) -> &str {
        self.end.time_zone().iana_name().unwrap_or("UTC")
    }
}

/// The same moment in a time zone Umami can be told, which takes names only: UTC when the
/// system does not name its own.
fn in_named_time_zone(now: &ZonedDateTime) -> ZonedDateTime {
    if now.time_zone().iana_name().is_some() {
        now.clone()
    } else {
        now.with_time_zone(TimeZone::UTC)
    }
}

/// The start of the minute `now` is in. Umami v3.5.1 compares with another span when the end is
/// later than its own clock, so this leaves room for a clock a few seconds fast.
fn this_minute(now: &ZonedDateTime) -> ZonedDateTime {
    let minute = ZonedDateTimeRound::new()
        .smallest(Unit::Minute)
        .mode(RoundMode::Trunc);
    now.round(minute).unwrap_or_else(|_| now.clone())
}
