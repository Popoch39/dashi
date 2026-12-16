//! The Key figures of a Website, for the Period asked for and for the one before.

use serde_json::{Value, json};
use wiremock::{Request, ResponseTemplate};

use super::{State, answers};

/// What Umami counted over a span of time.
#[derive(Default, Clone, Copy)]
pub struct Figures {
    pub views: u64,
    pub visitors: u64,
    pub visits: u64,
    pub bounces: u64,
    /// The time spent by all the Visits together.
    pub seconds: u64,
}

impl Figures {
    fn json(&self) -> Value {
        json!({
            "pageviews": self.views,
            "visitors": self.visitors,
            "visits": self.visits,
            "bounces": self.bounces,
            "totaltime": self.seconds,
        })
    }
}

/// `GET /api/websites/{id}/stats`. A Website that the user cannot see is refused as a wrong API
/// key is.
pub fn of_website(state: &State, website: &str, request: &Request) -> ResponseTemplate {
    let is_complete = ["startAt", "endAt"]
        .iter()
        .all(|name| answers::query(request, name).is_some());
    if !is_complete {
        return ResponseTemplate::new(400);
    }
    let Some(website) = state.websites.iter().find(|known| known.id() == website) else {
        return answers::unauthorized(state.version);
    };
    let mut figures = website.figures.json();
    figures["comparison"] = website.previous_figures.json();
    ResponseTemplate::new(200).set_body_json(figures)
}
