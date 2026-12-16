//! The answers every route shares, as Umami v3.4.0 and v3.5.1 send them.

use serde_json::{Value, json};
use wiremock::{Request, ResponseTemplate};

use super::{State, Umami};

const DEFAULT_PAGE_SIZE: usize = 20;

pub fn is_authorized(request: &Request) -> bool {
    let expected = format!("Bearer {}", Umami::API_KEY);
    request
        .headers
        .get("authorization")
        .is_some_and(|sent| sent.as_bytes() == expected.as_bytes())
}

pub fn unauthorized() -> ResponseTemplate {
    ResponseTemplate::new(401).set_body_json(
        json!({"error": {"message": "Unauthorized", "code": "unauthorized", "status": 401}}),
    )
}

/// Umami answers an unknown path with a page for people.
pub fn not_found() -> ResponseTemplate {
    ResponseTemplate::new(404).set_body_raw("<!DOCTYPE html><html></html>", "text/html")
}

/// The page of `rows` that `request` asks for.
pub fn page(state: &State, rows: &[Value], request: &Request) -> ResponseTemplate {
    let number_of = |name| query(request, name).and_then(|value| value.parse().ok());
    let number: usize = number_of("page").unwrap_or(1);
    let size = number_of("pageSize").unwrap_or(DEFAULT_PAGE_SIZE);
    if number == 0 || size == 0 {
        return ResponseTemplate::new(400);
    }
    let size = state.page_limit.map_or(size, |limit| size.min(limit));
    let data: Vec<_> = rows.iter().skip((number - 1) * size).take(size).collect();
    ResponseTemplate::new(200).set_body_json(json!({
        "data": data,
        "count": rows.len(),
        "page": number,
        "pageSize": size,
    }))
}

pub fn query(request: &Request, name: &str) -> Option<String> {
    request
        .url
        .query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}
