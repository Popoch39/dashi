//! When the traffic of a Website came.

use jiff::civil::DateTime;

/// How much time each point of a Period covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// An hour on the clocks of the user. One that they repeat counts once.
    Hour,
    /// A calendar day in the time zone of the user, whatever the hours it has.
    Day,
}

impl Unit {
    /// What Umami calls it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Day => "day",
        }
    }
}

/// What came to a Website during one [`Unit`] of a Period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TrafficPoint {
    /// When the unit starts, in the time zone of the user.
    pub time: DateTime,
    /// The distinct people seen. One who comes back later counts in several points.
    pub visitors: u64,
    /// The pages shown.
    pub views: u64,
}
