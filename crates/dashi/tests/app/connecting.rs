//! Connecting to a Server.

use std::time::Duration;

use gpui_kit::TestAppContext;

use crate::support::{Dashi, Umami};

const FAILURE: &str = "Dashi couldn’t connect. Check the URL and the API key, then try again.";

#[gpui_kit::test]
fn connecting_lists_the_websites_by_name_and_domain(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.add_website("Shop", "shop.example");

    dashi.connect();

    dashi.wait_for_text("Blog");
    assert!(dashi.shows("blog.example"));
    assert!(dashi.shows("Shop"));
    assert!(dashi.shows("shop.example"));
}

#[gpui_kit::test]
fn the_form_hides_the_api_key_and_says_where_to_create_one(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);

    dashi.type_in("API key", "umami_secret");
    dashi.type_in("Server URL", "https://umami.example");

    assert_eq!(dashi.find("API key").value(), None);
    assert_eq!(
        dashi.find("Server URL").value(),
        Some("https://umami.example")
    );
    assert!(dashi.shows("Create one in Umami under Settings › API keys."));
}

#[gpui_kit::test]
fn the_form_starts_on_the_url_and_enter_submits_it(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    let url = dashi.umami.url();

    dashi.type_text(&url);
    dashi.press("tab");
    dashi.type_text(Umami::API_KEY);
    dashi.press("enter");

    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn the_url_works_however_it_ends(cx: &mut TestAppContext) {
    for ending in ["", "/", "//", "/ "] {
        let mut dashi = Dashi::open(cx);
        dashi.umami.add_website("Blog", "blog.example");
        let url = dashi.umami.url();

        dashi.connect_to(&format!("{url}{ending}"));

        dashi.wait_for_text("Blog");
    }
}

#[gpui_kit::test]
fn the_sub_path_of_the_url_is_kept(cx: &mut TestAppContext) {
    for ending in ["", "/"] {
        let mut dashi = Dashi::open(cx);
        dashi.umami.set_base_path("/analytics");
        dashi.umami.add_website("Blog", "blog.example");
        let url = dashi.umami.url();

        dashi.connect_to(&format!("{url}{ending}"));

        dashi.wait_for_text("Blog");
    }
}

#[gpui_kit::test]
fn the_check_is_shown_and_runs_once(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.slow_down(Duration::from_millis(150));

    dashi.connect();
    assert_eq!(dashi.find("Connecting…").disabled(), Some(true));
    dashi.click("Connecting…");
    dashi.click("API key");
    dashi.press("enter");

    dashi.wait_for_text("Blog");
    let checks = dashi.umami.requested_paths();
    let checks = checks.iter().filter(|path| *path == "/api/websites");
    assert_eq!(checks.count(), 1);
}

#[gpui_kit::test]
fn a_failed_check_says_so_and_keeps_what_was_typed(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.break_down(500);

    dashi.connect();

    dashi.wait_for_text(FAILURE);
    let url = dashi.umami.url();
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));
    // Trying again without typing anything proves that the key was kept too.
    dashi.umami.recover();
    dashi.click("Connect");
    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn a_refused_api_key_is_a_failure(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let url = dashi.umami.url();

    dashi.type_in("Server URL", &url);
    dashi.type_in("API key", "umami_wrong");
    dashi.click("Connect");

    dashi.wait_for_text(FAILURE);
}

#[gpui_kit::test]
fn a_server_that_cannot_be_reached_is_a_failure(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);

    // Nothing listens on port 1.
    dashi.connect_to("http://127.0.0.1:1");

    dashi.wait_for_text(FAILURE);
}

#[gpui_kit::test]
fn the_failure_goes_away_when_the_form_is_corrected(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.connect_to("not a url");
    assert!(dashi.shows(FAILURE));

    dashi.type_in("Server URL", "x");

    assert!(!dashi.shows(FAILURE));
}

#[gpui_kit::test]
fn a_redirect_is_a_failure_and_never_takes_the_api_key_elsewhere(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let elsewhere = Umami::start();
    elsewhere.add_website("Blog", "blog.example");
    dashi.umami.redirect_to(elsewhere.url());

    dashi.connect();

    dashi.wait_for_text(FAILURE);
    assert_eq!(elsewhere.requested_paths(), Vec::<String>::new());
}
