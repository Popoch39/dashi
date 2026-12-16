//! The Websites the user can consult.

use std::collections::HashSet;

use futures::{StreamExt as _, TryStreamExt as _, future, stream};
use serde::{Deserialize, de::DeserializeOwned};

use crate::{Client, Error, Website};

/// Far above the usual number of rows, to get them in one page: the order of Umami is by name
/// alone, so a row can slip between two pages when several have the same name.
const PAGE_SIZE: &str = "1000";
/// How many teams are asked for their Websites at the same time.
const TEAMS_AT_ONCE: usize = 6;

#[derive(Deserialize)]
struct Page<T> {
    data: Vec<T>,
    /// The number of rows of all the pages.
    count: usize,
}

#[derive(Deserialize)]
struct Team {
    id: String,
}

impl Client {
    /// Every Website the user can consult, those of their teams included, sorted by name, then
    /// domain.
    ///
    /// The teams are asked one by one as well: v3.4.0 leaves out of the list the Websites of the
    /// teams where the user is a plain member. A team that cannot be read takes nothing from the
    /// rest of the list, unless the Server cannot be reached any more.
    ///
    /// # Errors
    ///
    /// Any [`Error`] but [`Error::InvalidServerUrl`].
    pub async fn websites(&self) -> Result<Vec<Website>, Error> {
        let listed = self.rows("/api/websites", &[("includeTeams", "true")]);
        let (listed, of_teams) = future::join(listed, self.team_websites()).await;
        let mut websites = listed?;
        websites.extend(of_teams?);
        Ok(sorted_without_duplicates(websites))
    }

    async fn team_websites(&self) -> Result<Vec<Website>, Error> {
        let teams: Vec<Team> = unless_unreachable(self.rows("/api/me/teams", &[]).await)?;
        stream::iter(teams)
            .map(async |Team { id }| {
                let path = format!("/api/teams/{id}/websites");
                unless_unreachable(self.rows(&path, &[]).await)
            })
            .buffer_unordered(TEAMS_AT_ONCE)
            .try_concat()
            .await
    }

    /// The rows of every page of `path`.
    async fn rows<T: DeserializeOwned>(
        &self,
        path: &str,
        filters: &[(&str, &str)],
    ) -> Result<Vec<T>, Error> {
        let mut rows = Vec::new();
        let mut number = 1;
        loop {
            let position = number.to_string();
            let paging = [("page", position.as_str()), ("pageSize", PAGE_SIZE)];
            let page: Page<T> = self.get(path, &[filters, &paging].concat()).await?;
            let is_past_the_end = page.data.is_empty();
            rows.extend(page.data);
            if is_past_the_end || rows.len() >= page.count {
                return Ok(rows);
            }
            number += 1;
        }
    }
}

/// No rows when the Server refused to give them, the error when it could not be reached.
fn unless_unreachable<T>(rows: Result<Vec<T>, Error>) -> Result<Vec<T>, Error> {
    match rows {
        Err(error @ Error::Transport(_)) => Err(error),
        rows => Ok(rows.unwrap_or_default()),
    }
}

fn sorted_without_duplicates(mut websites: Vec<Website>) -> Vec<Website> {
    let mut seen = HashSet::new();
    websites.retain(|website| seen.insert(website.id.clone()));
    websites.sort_by_cached_key(|website| {
        (
            website.name.to_lowercase(),
            website.domain.clone(),
            website.id.clone(),
        )
    });
    websites
}
