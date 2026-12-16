//! The figures of several Websites at once.

use std::collections::HashMap;

use jiff::tz::Offset;
use serde::Deserialize;

use crate::{Client, Error, Period, VisitorTrend};

const SECONDS_PER_HOUR: i32 = 3600;

#[derive(Deserialize)]
struct Charts {
    data: HashMap<String, VisitorTrend>,
}

impl Client {
    /// The most Websites one call of [`Client::visitor_trends`] can ask for.
    pub const TRENDS_PER_CALL: usize = 20;

    /// The Visitors over `period` of each of the Websites `ids`, by id. The Server leaves out the
    /// Websites the user can no longer see.
    ///
    /// # Errors
    ///
    /// Any [`Error`] but [`Error::InvalidServerUrl`]. The Server refuses more than
    /// [`Client::TRENDS_PER_CALL`] Websites.
    pub async fn visitor_trends(
        &self,
        ids: &[String],
        period: &Period,
    ) -> Result<HashMap<String, VisitorTrend>, Error> {
        let [start, end, time_zone] = match steady_time_zone(period) {
            Some(time_zone) => period.query_in(&time_zone),
            None => period.query(),
        };
        let query = [("ids", ids.join(",")), start, end, time_zone];
        let charts: Charts = self.get_analytics("/api/websites/charts", &query).await?;
        Ok(charts.data)
    }
}

/// The time zone to cut the half days of `period` in, when its own does not do. v3.4.0 and v3.4.1
/// find no Visitor in those that follow a clock change, so a Period with one inside keeps the
/// offset of its start. The half days after the change are then one hour off, which a small curve
/// does not show.
fn steady_time_zone(period: &Period) -> Option<String> {
    let offset = period.start().offset();
    let changes = offset != period.end().offset();
    fixed_time_zone(offset).filter(|_| changes)
}

/// The name of the time zone that always has `offset`, which exists for whole hours only. Its sign
/// is reversed: UTC+2 is `Etc/GMT-2`.
fn fixed_time_zone(offset: Offset) -> Option<String> {
    let seconds = offset.seconds();
    (seconds % SECONDS_PER_HOUR == 0).then(|| format!("Etc/GMT{:+}", -seconds / SECONDS_PER_HOUR))
}
