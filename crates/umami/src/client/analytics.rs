//! The analytics of one Website.

use std::time::Duration;

use serde::Deserialize;

use crate::{Client, ComparedKeyFigures, Error, KeyFigures, Period};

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
        let path = format!("/api/websites/{id}/stats");
        let stats: Stats = self.get(&path, &period.query()).await?;
        Ok(ComparedKeyFigures {
            current: stats.current.into(),
            previous: stats.comparison.into(),
        })
    }
}
