//! Connecting to a Server.

use std::time::Duration;

use gpui_kit::TestAppContext;

use crate::support::{Dashi, Stranger, Umami, Version};

const KEY_REFUSED: &str = "The server refused this API key. Check the key, and that the server runs \
                           Umami v3.4.0 or later.";
const UNREACHABLE: &str = "Dashi can’t reach this server. Check the URL and your network.";
const NOT_UMAMI: &str = "This address answers, but not as Umami. Check the URL, including any path \
                         after the domain.";
const SERVER_ERROR: &str = "The server answered with an error (500). Try again in a moment.";
const UNENCRYPTED: &str = "Over http, your API key travels unencrypted.";
const NO_URL: &str = "Enter your server’s URL.";
const NO_KEY: &str = "Enter your API key.";
const INVALID_URL: &str = "This isn’t a valid URL. It should start with https:// or http://.";

/// Nothing listens on port 1.
const NOTHING_LISTENS: &str = "http://127.0.0.1:1";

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
fn a_server_in_trouble_gives_its_status(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.break_down(500);

    dashi.connect();

    dashi.wait_for_text(SERVER_ERROR);
}

#[gpui_kit::test]
fn what_was_typed_stays_after_each_failure(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    let url = dashi.umami.url();

    dashi.umami.set_version(Version::V2_19_0);
    dashi.connect();
    dashi.wait_for_text(KEY_REFUSED);
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));

    // The key is never readable: each failure below, then connecting, without typing it again
    // prove that it stayed.
    dashi.umami.set_version(Version::V3_5_1);
    dashi.umami.replace_with(Stranger::Website);
    dashi.click("Connect");
    dashi.wait_for_text(NOT_UMAMI);
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));

    dashi.umami.break_down(500);
    dashi.click("Connect");
    dashi.wait_for_text(SERVER_ERROR);
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));

    for (wrong_url, message) in [
        (NOTHING_LISTENS, UNREACHABLE),
        ("umami.example", INVALID_URL),
    ] {
        dashi.retype_in("Server URL", wrong_url);
        dashi.click("Connect");
        dashi.wait_for_text(message);
        assert_eq!(dashi.find("Server URL").value(), Some(wrong_url));
    }

    dashi.umami.recover();
    dashi.retype_in("Server URL", &url);
    dashi.click("Connect");
    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn connecting_with_empty_fields_asks_for_them(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.type_in("API key", "  ");

    dashi.click("Connect");

    assert!(dashi.shows(NO_URL));
    assert!(dashi.shows(NO_KEY));
    assert_eq!(dashi.find("Server URL").focused(), Some(true));

    // Each message leaves with the field it is about.
    let url = dashi.umami.url();
    dashi.type_text(&url);
    assert!(!dashi.shows(NO_URL));
    assert!(dashi.shows(NO_KEY));

    dashi.press("enter");
    assert!(dashi.shows(NO_KEY));
    assert_eq!(dashi.find("API key").focused(), Some(true));
    assert_eq!(dashi.umami.requested_paths(), Vec::<String>::new());
}

#[gpui_kit::test]
fn a_plain_http_url_warns_that_the_key_travels_unencrypted(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for url in [
        "http://analytics.example.com",
        "HTTP://192.168.1.20:3000/umami",
        "http://localhost.example.com",
        "http://[fd00::1]:3000",
    ] {
        dashi.retype_in("Server URL", url);

        assert!(dashi.shows(UNENCRYPTED), "{url}");
    }

    dashi.retype_in("Server URL", "https://analytics.example.com");

    assert!(!dashi.shows(UNENCRYPTED));
}

#[gpui_kit::test]
fn https_and_loopback_urls_do_not_warn(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for url in [
        "https://analytics.example.com",
        "https://192.168.1.20",
        "http://localhost:3000",
        "http://LOCALHOST",
        "http://umami.localhost",
        "http://127.0.0.1:3000",
        "http://127.1.2.3/umami",
        "http://[::1]:3000",
        "http://",
    ] {
        dashi.retype_in("Server URL", url);

        assert!(!dashi.shows(UNENCRYPTED), "{url}");
    }
}

/// 0.0.0.0 is not a loopback address, and yet leads to this machine. Not on Windows.
#[cfg(unix)]
#[gpui_kit::test]
fn the_warning_does_not_prevent_connecting(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    let url = dashi.umami.url().replace("127.0.0.1", "0.0.0.0");
    dashi.type_in("Server URL", &url);
    assert!(dashi.shows(UNENCRYPTED));

    dashi.type_in("API key", Umami::API_KEY);
    dashi.click("Connect");

    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn a_refused_api_key_names_the_key_and_the_minimum_version(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let url = dashi.umami.url();

    dashi.type_in("Server URL", &url);
    dashi.type_in("API key", "umami_wrong");
    dashi.click("Connect");

    dashi.wait_for_text(KEY_REFUSED);
    assert_eq!(dashi.find("API key").focused(), Some(true));
}

#[gpui_kit::test]
fn a_server_older_than_api_keys_names_the_minimum_version(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.set_version(Version::V2_19_0);

    dashi.connect();

    dashi.wait_for_text(KEY_REFUSED);
}

#[gpui_kit::test]
fn a_server_that_cannot_be_reached_blames_the_url_or_the_network(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);

    dashi.connect_to(NOTHING_LISTENS);

    dashi.wait_for_text(UNREACHABLE);
    assert_eq!(dashi.find("Server URL").focused(), Some(true));
}

#[gpui_kit::test]
fn an_address_that_is_not_umami_says_so(cx: &mut TestAppContext) {
    for stranger in Stranger::ALL {
        let mut dashi = Dashi::open(cx);
        dashi.umami.replace_with(stranger);

        dashi.connect();

        dashi.wait_for_text(NOT_UMAMI);
        assert_eq!(
            dashi.find("Server URL").focused(),
            Some(true),
            "{stranger:?}"
        );
    }
}

#[gpui_kit::test]
fn the_failure_goes_away_when_the_form_is_corrected(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.connect_to("not a url");
    assert!(dashi.shows(INVALID_URL));

    dashi.type_in("Server URL", "x");

    assert!(!dashi.shows(INVALID_URL));
}

#[gpui_kit::test]
fn a_redirect_says_where_to_and_never_takes_the_api_key_elsewhere(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let elsewhere = Umami::start();
    elsewhere.add_website("Blog", "blog.example");
    elsewhere.set_base_path("/analytics");
    let new_url = elsewhere.url();
    dashi.umami.redirect_to(new_url.clone());

    dashi.connect();

    dashi.wait_for_text(&format!(
        "This address redirects to {new_url}. Check the URL."
    ));
    let url = dashi.umami.url();
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));
    assert_eq!(elsewhere.requested_paths(), Vec::<String>::new());
}
