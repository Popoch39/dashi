//! The page of a Website: opening it, its Key figures, going back.

use gpui_kit::TestAppContext;

use crate::support::{Dashi, Figures};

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
    dashi.press("tab");
    dashi.press("tab");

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
