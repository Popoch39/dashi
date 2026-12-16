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

/// What Umami counted over one hour. It counts an hour that the clocks repeat as one.
#[derive(Clone, Copy)]
pub struct HourCount {
    /// In the time zone asked for, such as `2026-12-16T14`.
    pub hour: &'static str,
    pub visitors: u64,
    pub views: u64,
}

/// `GET /api/websites/{id}/pageviews`. A day or an hour without any View is left out, and the time
/// of each point is local although it ends as one in UTC.
pub fn of_website(state: &State, website: &str, request: &Request) -> ResponseTemplate {
    let is_complete = ["startAt", "endAt", "timezone"]
        .iter()
        .all(|name| answers::query(request, name).is_some());
    if !is_complete {
        return ResponseTemplate::new(400);
    }
    let Some(website) = state.websites.iter().find(|known| known.id() == website) else {
        return answers::unauthorized(state.version);
    };
    // The time of each point, its Visitors and its Views.
    let points: Vec<(String, u64, u64)> = match answers::query(request, "unit").as_deref() {
        Some("day") => {
            let days = website.traffic.iter();
            days.map(|count| (format!("{}T00", count.day), count.visitors, count.views))
                .collect()
        }
        Some("hour") => {
            let hours = website.hourly_traffic.iter();
            hours
                .map(|count| (count.hour.to_owned(), count.visitors, count.views))
                .collect()
        }
        _ => return ResponseTemplate::new(400),
    };
    let point = |time: &str, count: u64| json!({"x": format!("{time}:00:00Z"), "y": count});
    let visitors = points
        .iter()
        .map(|(time, visitors, _)| point(time, *visitors));
    let views = points.iter().map(|(time, _, views)| point(time, *views));
    ResponseTemplate::new(200).set_body_json(json!({
        "pageviews": views.collect::<Vec<Value>>(),
        "sessions": visitors.collect::<Vec<Value>>(),
    }))
}
