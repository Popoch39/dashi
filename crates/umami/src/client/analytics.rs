//! The analytics of one Website.

use std::time::Duration;

use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};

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
        let stats: Stats = self.get_of_website(id, "stats", &period.query()).await?;
        Ok(ComparedKeyFigures {
            current: stats.current.into(),
            previous: stats.comparison.into(),
        })
    }

    /// The answer of `route` for the Website `id`, with a refusal told apart from a Website that
    /// is gone.
    async fn get_of_website<T: DeserializeOwned>(
        &self,
        id: &str,
        route: &str,
        query: &[(&str, impl Serialize)],
    ) -> Result<T, Error> {
        match self
            .get(&format!("/api/websites/{id}/{route}"), query)
            .await
        {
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
