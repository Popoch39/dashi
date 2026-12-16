//! The Visitors of a Website over a Period, and when they came.

use serde::Deserialize;

/// The Visitors of a Website over a Period, and when they came.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct VisitorTrend {
    /// The distinct Visitors of the whole Period. One who comes back counts once here and in
    /// every half day they are seen, so this is less than the sum of `half_days`.
    #[serde(rename = "total")]
    pub visitors: u64,
    /// The Visitors of each local half day, oldest first. The last one is still filling.
    #[serde(rename = "values")]
    pub half_days: Vec<u64>,
}
