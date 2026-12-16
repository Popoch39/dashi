//! The page of a Website: opening it, its Key figures, going back.

use std::time::Duration;

use gpui_kit::{TestAppContext, px};

use crate::support::{Dashi, Figures, Stranger, Umami};

/// What a real Umami counted on a Website over 7 days, and over the 7 before.
const FIGURES: Figures = Figures {
    views: 12_712,
    visitors: 3_985,
    visits: 5_719,
    bounces: 2_142,
    seconds: 317_368,
};
const PREVIOUS_FIGURES: Figures = Figures {
    views: 11_273,
    visitors: 3_685,
    visits: 5_130,
    bounces: 2_019,
    seconds: 279_072,
};

#[gpui_kit::test]
fn a_website_opens_by_click_and_the_button_goes_back(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);

    dashi.click("Shop");

    assert!(dashi.shows("Shop"));
    assert!(dashi.shows("shop.example"));
    assert!(!dashi.shows("Blog"));

    dashi.click("Websites");

    assert!(dashi.shows("Blog"));
    assert!(dashi.shows("Shop"));
}

#[gpui_kit::test]
fn a_website_opens_and_closes_from_the_keyboard(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.tab_to("Shop");

    for (open, back) in [("enter", "escape"), ("space", "alt-left")] {
        // Back on Home, the focus is where it was: opening again needs no new tab.
        assert_eq!(dashi.find("Shop").focused(), Some(true), "before {open}");

        dashi.press(open);
        assert!(dashi.shows("shop.example"), "{open} opens");
        assert!(!dashi.shows("Blog"), "{open} opens");

        dashi.press(back);
        assert!(dashi.shows("Blog"), "{back} goes back");
    }
}

#[gpui_kit::test]
fn a_card_opens_its_website_whatever_became_of_its_figures(cx: &mut TestAppContext) {
    type Prepare = fn(&Umami);
    let cases: [(&str, &str, Prepare); 3] = [
        ("12", "12 visitors in the last 7 days", |_| {}),
        ("Shop", "Loading the figures", |umami| {
            umami.slow_down_charts(Duration::from_secs(20));
        }),
        ("Figures unavailable", "Figures unavailable", |umami| {
            umami.break_charts(500);
        }),
    ];
    for (awaited, figures, prepare) in cases {
        for open in ["click", "enter", "space"] {
            let mut dashi = Dashi::open(cx);
            dashi.umami.add_website("Shop", "shop.example");
            dashi.umami.set_visitors("Shop", 12, &[12]);
            dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);
            prepare(&dashi.umami);
            dashi.connect();
            dashi.wait_for_text(awaited);
            assert_eq!(dashi.find("Shop").description(), Some(figures));

            if open == "click" {
                dashi.click("Shop");
            } else {
                dashi.tab_to("Shop");
                dashi.press(open);
            }

            dashi.wait_for_text("3,985");
            assert!(dashi.shows("shop.example"), "{open}, {figures}");

            dashi.press("escape");
            let card = dashi.find("Shop");
            assert_eq!(card.focused(), Some(true), "{open}, {figures}");
        }
    }
}

#[gpui_kit::test]
fn figures_that_come_while_a_website_is_open_are_on_its_card_after(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Shop", "shop.example");
    dashi.umami.set_visitors("Shop", 12, &[12]);
    dashi.umami.slow_down_charts(Duration::from_millis(200));
    dashi.connect();
    dashi.wait_for_text("Shop");
    dashi.click("Shop");
    dashi.wait_for_text("Compared with the previous 7 days");

    dashi.press("escape");

    dashi.wait_for_text("12");
}

#[gpui_kit::test]
fn going_back_finds_the_card_again_in_a_window_resized_meanwhile(cx: &mut TestAppContext) {
    for back in ["escape", "button"] {
        let mut dashi = Dashi::open(cx);
        for number in 10..=60 {
            dashi.umami.add_website(&format!("Website {number}"), None);
        }
        dashi.connect();
        dashi.wait_for_text("Website 10");
        // The refresh and the menu come before the cards.
        dashi.press("tab");
        dashi.press("tab");
        for _ in 10..=40 {
            dashi.press("tab");
        }
        dashi.press("enter");
        assert!(!dashi.shows("Website 41"), "the page is open");
        dashi.resize(400., 480.);

        if back == "escape" {
            dashi.press("escape");
        } else {
            dashi.click("Websites");
        }

        assert!(dashi.shows("Website 40"), "{back}");
        let card = dashi.find("Website 40");
        assert_eq!(card.focused(), Some(true), "{back}");
    }
}

#[gpui_kit::test]
fn the_key_figures_are_compared_to_the_previous_period(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);

    dashi.click("Shop");

    dashi.wait_for_text("3,985");
    for figure in [
        "Visitors 3,985, up 8%",
        "Visits 5,719, up 11%",
        "Views 12.7K, up 13%",
        "Bounce rate 37%, down 2 points",
        "Visit duration 55s, up 2%",
    ] {
        dashi.find(figure);
    }
    assert!(dashi.shows("Compared with the previous 7 days"));
}

#[gpui_kit::test]
fn a_key_figure_that_falls_or_stays_says_so(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    let figures = Figures {
        views: 1_002,
        visitors: 60,
        visits: 100,
        bounces: 49,
        seconds: 6_500,
    };
    let previous = Figures {
        views: 1_000,
        visitors: 80,
        visits: 200,
        bounces: 96,
        seconds: 26_000,
    };
    dashi.umami.set_figures("Shop", figures, previous);

    dashi.click("Shop");

    dashi.wait_for_text("60");
    for figure in [
        "Visitors 60, down 25%",
        "Visits 100, down 50%",
        "Views 1,002, no change",
        "Bounce rate 49%, up 1 point",
        "Visit duration 1m 05s, down 50%",
    ] {
        dashi.find(figure);
    }
    for change in ["25%", "50%", "0%", "1 pt"] {
        assert!(dashi.shows(change), "{change} in {:#?}", dashi.texts());
    }
}

#[gpui_kit::test]
fn nothing_is_a_percentage_of_an_empty_previous_period(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.set_figures("Shop", FIGURES, Figures::default());

    dashi.click("Shop");

    dashi.wait_for_text("3,985");
    for figure in [
        "Visitors 3,985, no earlier data",
        "Visits 5,719, no earlier data",
        "Views 12.7K, no earlier data",
        "Bounce rate 37%, no earlier data",
        "Visit duration 55s, no earlier data",
    ] {
        dashi.find(figure);
    }
}

#[gpui_kit::test]
fn a_visit_duration_is_not_a_percentage_of_no_time(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    // Every Visit of the Previous period had a single View.
    let previous = Figures {
        bounces: PREVIOUS_FIGURES.visits,
        seconds: 0,
        ..PREVIOUS_FIGURES
    };
    dashi.umami.set_figures("Shop", FIGURES, previous);

    dashi.click("Shop");

    dashi.wait_for_text("3,985");
    dashi.find("Visit duration 55s, was 0s");
    dashi.find("Bounce rate 37%, down 63 points");
}

#[gpui_kit::test]
fn without_any_visit_bounce_rate_and_visit_duration_have_no_value(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi
        .umami
        .set_figures("Shop", Figures::default(), PREVIOUS_FIGURES);

    dashi.click("Shop");

    dashi.wait_for_text("Compared with the previous 7 days");
    dashi.find("Visitors 0, down 100%");
    dashi.find("Bounce rate, no value");
    dashi.find("Visit duration, no value");
    let dashes = dashi.texts().iter().filter(|text| *text == "–").count();
    assert_eq!(dashes, 2);
}

#[gpui_kit::test]
fn large_numbers_are_shortened(cx: &mut TestAppContext) {
    for (views, shown) in [
        (999, "999"),
        (1_000, "1,000"),
        (9_999, "9,999"),
        (10_000, "10K"),
        (12_940, "12.9K"),
        (345_678, "345.7K"),
        (999_949, "999.9K"),
        (999_950, "1M"),
        (1_234_567, "1.2M"),
        (2_500_000_000, "2.5B"),
    ] {
        let mut dashi = home_with_two_websites(cx);
        let figures = Figures { views, ..FIGURES };
        dashi.umami.set_figures("Shop", figures, Figures::default());

        dashi.click("Shop");

        dashi.wait_for_text("3,985");
        dashi.find(&format!("Views {shown}, no earlier data"));
    }
}

#[gpui_kit::test]
fn visit_durations_are_written_in_the_units_that_suit_them(cx: &mut TestAppContext) {
    for (seconds, shown) in [
        (59, "59s"),
        (60, "1m 00s"),
        (102, "1m 42s"),
        (3_599, "59m 59s"),
        (3_900, "1h 05m"),
    ] {
        let mut dashi = home_with_two_websites(cx);
        let figures = Figures {
            visitors: 1,
            visits: 1,
            seconds,
            ..Figures::default()
        };
        dashi.umami.set_figures("Shop", figures, Figures::default());

        dashi.click("Shop");

        dashi.wait_for_text(shown);
    }
}

#[gpui_kit::test]
fn the_key_figures_fit_in_a_window_of_any_width(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);
    dashi.click("Shop");
    dashi.wait_for_text("3,985");

    for (width, rows) in [(1200., 1), (640., 2), (400., 3)] {
        dashi.resize(width, 800.);

        let bounds: Vec<_> = [
            "Visitors 3,985, up 8%",
            "Visits 5,719, up 11%",
            "Views 12.7K, up 13%",
            "Bounce rate 37%, down 2 points",
            "Visit duration 55s, up 2%",
        ]
        .map(|figure| dashi.find(figure).bounds())
        .into();
        assert!(bounds.iter().all(|bounds| bounds.right() < px(width)));
        let mut tops: Vec<_> = bounds.iter().map(|bounds| bounds.top()).collect();
        tops.dedup();
        assert_eq!(tops.len(), rows, "at {width} px");
    }
}

#[gpui_kit::test]
fn the_key_figures_show_that_they_load(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);
    dashi.umami.slow_down(Duration::from_millis(150));

    dashi.click("Shop");

    dashi.find("Loading the key figures");
    assert!(dashi.shows("shop.example"));
    dashi.wait_for_text("3,985");
}

#[gpui_kit::test]
fn key_figures_that_fail_say_why_and_can_be_asked_again(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);
    dashi.umami.break_route("/stats", 500);

    dashi.click("Shop");

    dashi.wait_for_text("Couldn’t load the key figures");
    assert!(dashi.shows("The server answered with an error (500)."));
    assert!(dashi.shows("shop.example"));

    dashi.umami.recover();
    dashi.tab_to("Try again");
    dashi.press("enter");
    dashi.wait_for_text("3,985");
    assert!(!dashi.shows("Couldn’t load the key figures"));

    // The button that had the focus is gone: the shortcuts still work.
    dashi.press("escape");
    assert!(dashi.shows("Blog"));
}

#[gpui_kit::test]
fn a_website_deleted_meanwhile_is_no_longer_available(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.delete_website("Shop");

    dashi.click("Shop");

    dashi.wait_for_text("This website is no longer available");
}

#[gpui_kit::test]
fn a_revoked_api_key_is_not_taken_for_a_deleted_website(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.umami.revoke_key();

    dashi.click("Shop");

    dashi.wait_for_text("The server no longer accepts your API key. Paste a new one to reconnect.");
    assert!(!dashi.shows("This website is no longer available"));
}

#[gpui_kit::test]
fn an_address_that_is_no_longer_umami_is_told_apart(cx: &mut TestAppContext) {
    for stranger in Stranger::ALL {
        let mut dashi = home_with_two_websites(cx);
        dashi.umami.replace_with(stranger);

        dashi.click("Shop");

        dashi.wait_for_text("The server no longer answers as Umami.");
    }
}

#[gpui_kit::test]
fn a_server_that_moved_says_where_to(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    let target = "https://elsewhere.example/umami";
    dashi.umami.redirect_to(target.to_owned());

    dashi.click("Shop");

    dashi.wait_for_text(&format!("The server’s address redirects to {target}."));
}

#[gpui_kit::test]
fn the_period_is_7_local_days_until_now(cx: &mut TestAppContext) {
    // The bounds in milliseconds, worked out with the `date` command.
    for (now, start, end, time_zone) in [
        (
            "2026-12-16T16:17:42+01:00[Europe/Paris]",
            "1796857200000", // 2026-12-10 00:00 +01:00
            "1797434220000", // 2026-12-16 16:17 +01:00
            "Europe/Paris",
        ),
        // The clocks went back on October 25: one of the days lasts 25 hours.
        (
            "2026-10-28T09:30:00+01:00[Europe/Paris]",
            "1792620000000", // 2026-10-22 00:00 +02:00
            "1793176200000", // 2026-10-28 09:30 +01:00
            "Europe/Paris",
        ),
        // They went forward on March 8: one of the days lasts 23 hours.
        (
            "2026-03-10T00:00:30-04:00[America/New_York]",
            "1772600400000", // 2026-03-04 00:00 -05:00
            "1773115200000", // 2026-03-10 00:00 -04:00
            "America/New_York",
        ),
        // A time zone without a name cannot be told to Umami: everything is in UTC.
        (
            "2026-12-16T16:17:00+01:00[+01:00]",
            "1796860800000", // 2026-12-10 00:00 +00:00
            "1797434220000",
            "UTC",
        ),
    ] {
        let mut dashi = Dashi::open_at(now, cx);
        dashi.umami.add_website("Shop", "shop.example");
        dashi.connect();
        dashi.wait_for_text("Shop");

        dashi.click("Shop");
        dashi.wait_for_text("No earlier data");

        let requests = dashi.umami.parameters_of("/stats");
        assert_eq!(requests.len(), 1, "at {now}");
        assert_eq!(requests[0]["startAt"], start, "at {now}");
        assert_eq!(requests[0]["endAt"], end, "at {now}");
        assert_eq!(requests[0]["timezone"], time_zone, "at {now}");
    }
}

/// Connected to a Server with the Websites Blog and Shop, on Home.
fn home_with_two_websites(cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.add_website("Shop", "shop.example");
    dashi.connect();
    dashi.wait_for_text("Blog");
    dashi
}
