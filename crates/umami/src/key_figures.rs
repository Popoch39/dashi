//! The numbers that sum up a Website.

use std::time::Duration;

/// The numbers that sum up a Website over a span of time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct KeyFigures {
    /// The distinct people seen.
    pub visitors: u64,
    /// The continuous stretches of activity.
    pub visits: u64,
    /// The pages shown.
    pub views: u64,
    /// The Visits with a single View and no custom event.
    pub(crate) bounces: u64,
    /// The time all the Visits lasted together.
    pub(crate) time_spent: Duration,
}

impl KeyFigures {
    /// The share of Visits with a single View and no custom event, from 0 to 1. None without any
    /// Visit.
    pub fn bounce_rate(&self) -> Option<f64> {
        let bounces = self.bounces.min(self.visits);
        (self.visits > 0).then(|| bounces as f64 / self.visits as f64)
    }

    /// The average time between the first and the last activity of a Visit. None without any
    /// Visit.
    pub fn visit_duration(&self) -> Option<Duration> {
        (self.visits > 0).then(|| self.time_spent.div_f64(self.visits as f64))
    }
}

/// The Key figures of a Period, with those they are compared to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ComparedKeyFigures {
    /// Over the Period.
    pub current: KeyFigures,
    /// Over the Previous period: the same length of time, just before.
    pub previous: KeyFigures,
}
