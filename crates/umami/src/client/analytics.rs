//! The analytics of one Website.

use std::{collections::HashMap, time::Duration};

use jiff::civil::DateTime;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{self, DeserializeOwned, IgnoredAny},
};

use crate::{Client, ComparedKeyFigures, Error, KeyFigures, Period, TrafficPoint};

/// The answer of Umami for the Key figures.
#[derive(Deserialize)]
struct Stats {
    #[serde(flatten)]
    current: Figures,
    comparison: Figures,
}

#[derive(Deserialize)]
struct Figures {
    pageviews: u64,
    visitors: u64,
    visits: u64,
    bounces: u64,
    /// In seconds.
    totaltime: u64,
}

impl From<Figures> for KeyFigures {
    fn from(figures: Figures) -> Self {
        Self {
            visitors: figures.visitors,
            visits: figures.visits,
            views: figures.pageviews,
            bounces: figures.bounces,
            time_spent: Duration::from_secs(figures.totaltime),
        }
    }
}

/// The answer of Umami for the traffic. A time when nobody came is in neither list.
#[derive(Deserialize)]
struct Pageviews {
    pageviews: Vec<Count>,
    sessions: Vec<Count>,
}

#[derive(Deserialize)]
struct Count {
    #[serde(rename = "x", deserialize_with = "local_time")]
    time: DateTime,
    #[serde(rename = "y")]
    count: u64,
}

/// Reads a time such as `2026-12-10T00:00:00Z`. In spite of its `Z` it is not in UTC, but in the
/// time zone of the request.
fn local_time<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DateTime, D::Error> {
    let text = String::deserialize(deserializer)?;
    let local = text.strip_suffix('Z').unwrap_or(&text);
    local.parse().map_err(de::Error::custom)
}

fn by_time(counts: Vec<Count>) -> HashMap<DateTime, u64> {
    let counts = counts.into_iter();
    counts.map(|Count { time, count }| (time, count)).collect()
}

impl Client {
    /// The Key figures of the Website `id` over `period` and over its Previous period.
    ///
    /// # Errors
    ///
    /// Any [`Error`] but [`Error::InvalidServerUrl`].
    pub async fn key_figures(
        &self,
        id: &str,
        period: &Period,
    ) -> Result<ComparedKeyFigures, Error> {
        let stats: Stats = self.get_of_website(id, "stats", &period.query()).await?;
        Ok(ComparedKeyFigures {
            current: stats.current.into(),
            previous: stats.comparison.into(),
        })
    }

    /// The traffic of the Website `id` over `period`: a point for each of its units, oldest first,
    /// at zero when nobody came.
    ///
    /// # Errors
    ///
    /// Any [`Error`] but [`Error::InvalidServerUrl`].
    pub async fn traffic(&self, id: &str, period: &Period) -> Result<Vec<TrafficPoint>, Error> {
        let mut query = period.query().to_vec();
        query.push(("unit", period.unit().name().to_owned()));
        let answer: Pageviews = self.get_of_website(id, "pageviews", &query).await?;
        let (visitors, views) = (by_time(answer.sessions), by_time(answer.pageviews));
        let at = |counts: &HashMap<_, _>, time| counts.get(&time).copied().unwrap_or_default();
        let points = period.times().into_iter().map(|time| TrafficPoint {
            time,
            visitors: at(&visitors, time),
            views: at(&views, time),
        });
        Ok(points.collect())
    }

    /// The answer of `route` for the Website `id`, with a refusal told apart from a Website that
    /// is gone.
    async fn get_of_website<T: DeserializeOwned>(
        &self,
        id: &str,
        route: &str,
        query: &[(&str, impl Serialize)],
    ) -> Result<T, Error> {
        self.get_analytics(&format!("/api/websites/{id}/{route}"), query)
            .await
    }

    /// The answer of `path`, a route that gives figures of Websites.
    pub(super) async fn get_analytics<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, impl Serialize)],
    ) -> Result<T, Error> {
        match self.get(path, query).await {
            Err(Error::Unauthorized) => Err(self.reason_of_refusal().await),
            answer => answer,
        }
    }

    /// Umami refuses a Website that the user cannot see exactly as it refuses a wrong API key.
    /// The list of Websites, which every valid key can read, settles which one it was.
    async fn reason_of_refusal(&self) -> Error {
        match self
            .get::<IgnoredAny>("/api/websites", &[("pageSize", 1)])
            .await
        {
            Ok(_) => Error::WebsiteUnavailable,
            Err(error) => error,
        }
    }
}
