//! When the Views and the Visitors of a Website came, for its chart.

use serde_json::{Value, json};
use wiremock::{Request, ResponseTemplate};

use super::{State, answers};

/// What Umami counted over one day.
#[derive(Clone, Copy)]
pub struct DayCount {
    /// In the time zone asked for, such as `2026-12-10`.
    pub day: &'static str,
    pub visitors: u64,
    pub views: u64,
}

/// `GET /api/websites/{id}/pageviews`. A day without any View is left out, and the time of each
/// point is local although it ends as one in UTC.
pub fn of_website(state: &State, website: &str, request: &Request) -> ResponseTemplate {
    let is_complete = ["startAt", "endAt", "timezone"]
        .iter()
        .all(|name| answers::query(request, name).is_some());
    if !is_complete || answers::query(request, "unit").as_deref() != Some("day") {
        return ResponseTemplate::new(400);
    }
    let Some(website) = state.websites.iter().find(|known| known.id() == website) else {
        return answers::unauthorized(state.version);
    };
    let series = |count: fn(&DayCount) -> u64| -> Vec<Value> {
        let points = website.traffic.iter();
        points
            .map(|point| json!({"x": format!("{}T00:00:00Z", point.day), "y": count(point)}))
            .collect()
    };
    ResponseTemplate::new(200).set_body_json(json!({
        "pageviews": series(|point| point.views),
        "sessions": series(|point| point.visitors),
    }))
}
