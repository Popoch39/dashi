//! The curves of the cards.

use serde_json::{Map, json};
use wiremock::{Request, ResponseTemplate};

use super::{State, answers};

/// The most Websites one request may ask for.
const MOST_IDS: usize = 20;
/// The half days of the last 7 days, when the time of day is past noon.
const HALF_DAYS: usize = 14;

/// The Visitors of a Website over the last 7 days.
pub struct Visitors {
    total: u64,
    half_days: Vec<u64>,
}

impl Visitors {
    pub fn new(total: u64, half_days: &[u64]) -> Self {
        Self {
            total,
            half_days: half_days.to_owned(),
        }
    }
}

impl Default for Visitors {
    /// No traffic: Umami counts every half day, at zero.
    fn default() -> Self {
        Self::new(0, &[0; HALF_DAYS])
    }
}

/// `GET /api/websites/charts`. A Website the user cannot see is left out without an error.
pub fn list(state: &State, request: &Request) -> ResponseTemplate {
    let ids = answers::query(request, "ids").unwrap_or_default();
    let ids: Vec<_> = ids.split(',').collect();
    if ids == [""] || ids.len() > MOST_IDS {
        return ResponseTemplate::new(400);
    }
    let charts: Map<_, _> = state
        .websites
        .iter()
        .filter(|website| {
            ids.contains(&website.id()) && !state.without_figures.contains(website.name())
        })
        .map(|website| {
            let Visitors { total, half_days } = website.visitors();
            let chart = json!({"values": half_days, "total": total});
            (website.id().to_owned(), chart)
        })
        .collect();
    ResponseTemplate::new(200).set_body_json(json!({"data": charts}))
}
