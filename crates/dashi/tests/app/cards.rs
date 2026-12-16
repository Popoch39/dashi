//! The cards of Home: each Website with its last 7 days.

use std::time::Duration;

use gpui_kit::{TestAppContext, px};

use crate::support::Dashi;

const CHARTS: &str = "/api/websites/charts";

#[gpui_kit::test]
fn a_card_shows_the_visitors_the_server_counts_not_the_sum_of_its_curve(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    // A Visitor who comes back counts once in the total, and in every half day they are seen.
    dashi.umami.set_visitors("Blog", 3983, &[2000, 1500, 1989]);

    dashi.connect();

    dashi.wait_for_text("3,983");
    assert!(dashi.shows("Blog"));
    assert!(dashi.shows("blog.example"));
    assert!(dashi.shows("visitors"));
    assert!(!dashi.shows("5,489"));
}

#[gpui_kit::test]
fn the_cards_ask_for_seven_calendar_days_that_end_now(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.set_visitors("Blog", 12, &[12]);
    dashi.advance(Duration::from_secs(42));

    dashi.connect();

    dashi.wait_for_text("12");
    let requests = dashi.umami.parameters_of(CHARTS);
    assert_eq!(requests.len(), 1);
    // 2026-12-10 at midnight in Paris, then 2026-12-16 at 16:17, the minute that has begun.
    assert_eq!(requests[0]["startAt"], "1796857200000");
    assert_eq!(requests[0]["endAt"], "1797434220000");
    assert_eq!(requests[0]["timezone"], "Europe/Paris");
}

/// Umami v3.4.0 loses the half days after a clock change unless it is asked for a fixed offset.
#[gpui_kit::test]
fn the_curves_survive_a_clock_change(cx: &mut TestAppContext) {
    for (now, start, offset) in [
        (
            "2026-10-28T10:00:00+01:00[Europe/Paris]",
            "1792620000000",
            "Etc/GMT-2",
        ),
        (
            "2026-04-01T10:00:00+02:00[Europe/Paris]",
            "1774479600000",
            "Etc/GMT-1",
        ),
        (
            "2026-11-03T10:00:00-05:00[America/New_York]",
            "1793160000000",
            "Etc/GMT+4",
        ),
    ] {
        let mut dashi = Dashi::open_at(now, cx);
        dashi.umami.add_website("Blog", "blog.example");
        dashi.umami.set_visitors("Blog", 12, &[12]);

        dashi.connect();

        dashi.wait_for_text("12");
        let requests = dashi.umami.parameters_of(CHARTS);
        assert_eq!(requests[0]["startAt"], start, "at {now}");
        assert_eq!(requests[0]["timezone"], offset, "at {now}");
    }
}

#[gpui_kit::test]
fn every_card_gets_its_figures_beyond_twenty_websites(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for number in 1..=145 {
        let name = format!("Website {number}");
        dashi.umami.add_website(&name, "website.example");
        dashi.umami.set_visitors(&name, 1000 + number, &[1]);
    }
    dashi.make_room();

    dashi.connect();

    for number in 1..=145 {
        dashi.wait_for_text(&format!("1,{number:03}"));
    }
}

#[gpui_kit::test]
fn large_numbers_are_shortened(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let numbers = [
        (999, "999"),
        (9999, "9,999"),
        (10_000, "10K"),
        (12_912, "12.9K"),
        (999_949, "999.9K"),
        (999_950, "1M"),
        (1_234_567, "1.2M"),
    ];
    for (visitors, _) in numbers {
        let name = format!("Website {visitors}");
        dashi.umami.add_website(&name, None);
        dashi.umami.set_visitors(&name, visitors, &[1]);
    }

    dashi.connect();

    for (_, shown) in numbers {
        dashi.wait_for_text(shown);
    }
}

#[gpui_kit::test]
fn a_website_without_traffic_shows_zero(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi
        .umami
        .add_website("Quiet Harbor", "quiet-harbor.example");

    dashi.connect();

    dashi.wait_for_text("0");
}

#[gpui_kit::test]
fn the_cards_appear_before_their_figures(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.set_visitors("Blog", 12, &[12]);
    dashi.umami.slow_down_charts(Duration::from_millis(200));

    dashi.connect();

    dashi.wait_for_text("Blog");
    assert!(dashi.shows("blog.example"));
    assert!(!dashi.shows("visitors"));
    assert_eq!(
        dashi.find("Blog").description(),
        Some("Loading the figures")
    );
    dashi.wait_for_text("12");
}

#[gpui_kit::test]
fn figures_that_fail_leave_the_card_in_place(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.break_charts(500);

    dashi.connect();

    dashi.wait_for_text("Figures unavailable");
    assert!(dashi.shows("Blog"));
    assert!(dashi.shows("blog.example"));
}

#[gpui_kit::test]
fn a_website_the_server_leaves_out_takes_nothing_from_the_others(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for name in ["Blog", "Shop"] {
        dashi.umami.add_website(name, None);
        dashi.umami.set_visitors(name, 12, &[12]);
    }
    dashi.umami.leave_out_figures("Shop");

    dashi.connect();

    dashi.wait_for_text("Figures unavailable");
    assert!(dashi.shows("12"));
}

#[gpui_kit::test]
fn without_any_website_home_says_where_they_are_added(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);

    dashi.connect();

    dashi.wait_for_text("No websites yet");
    assert!(dashi.shows("Websites are added in Umami. Once you add one, it shows up here."));
}

#[gpui_kit::test]
fn the_grid_follows_the_width_of_the_window(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let names = ["A", "B", "C", "D", "E"];
    for name in names {
        dashi.umami.add_website(name, None);
    }
    dashi.connect();
    dashi.wait_for_text("A");

    for (width, columns) in [(1200., 4), (900., 3), (600., 2), (400., 1), (1500., 5)] {
        dashi.resize(width, 2000.);
        let first_row = dashi.find("A").bounds().origin.y;
        let in_first_row = names.map(|name| dashi.find(name).bounds().origin.y == first_row);
        let count = in_first_row.iter().filter(|is_in| **is_in).count();
        assert_eq!(count, columns, "{width} px wide");
    }
}

#[gpui_kit::test]
fn the_grid_scrolls(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for number in 10..=99 {
        dashi.umami.add_website(&format!("Website {number}"), None);
    }
    dashi.connect();
    dashi.wait_for_text("Website 10");
    assert!(!dashi.shows("Website 99"));

    dashi.scroll_down(px(20_000.));

    assert!(dashi.shows("Website 99"));
    assert!(!dashi.shows("Website 10"));
}

#[gpui_kit::test]
fn the_keyboard_reaches_every_card_and_brings_it_into_view(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let names: Vec<_> = (10..=60)
        .map(|number| format!("Website {number}"))
        .collect();
    for name in &names {
        dashi.umami.add_website(name, None);
    }
    dashi.connect();
    dashi.wait_for_text("Website 10");

    // The refresh and the menu come before the cards.
    dashi.press("tab");
    dashi.press("tab");
    for name in &names {
        dashi.press("tab");
        assert_eq!(dashi.find(name).focused(), Some(true), "{name}");
        assert!(dashi.shows(name), "{name} is out of view");
    }
    for name in names.iter().rev().skip(1) {
        dashi.press("shift-tab");
        assert_eq!(dashi.find(name).focused(), Some(true), "{name}, going back");
    }
}
