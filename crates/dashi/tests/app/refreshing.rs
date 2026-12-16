//! Keeping the screen fresh: when it asks for its data again, what is shown meanwhile, and what is
//! left when the Server cannot be reached.

use std::time::Duration;

use gpui_kit::{TestAppContext, px};

use crate::support::{Dashi, DayCount, Figures};

const MINUTE: Duration = Duration::from_secs(60);
const SECOND: Duration = Duration::from_secs(1);
/// How long an answer that is awaited takes, in real time.
const SLOW: Duration = Duration::from_millis(300);

#[gpui_kit::test]
fn home_refreshes_every_minute(cx: &mut TestAppContext) {
    let mut dashi = home(cx);

    for visitors in [13, 14, 15] {
        dashi.umami.set_visitors("Shop", visitors, &[1]);
        let before = requests(&mut dashi);
        dashi.advance(MINUTE - SECOND);
        assert_eq!(requests(&mut dashi), before, "a second too early");

        dashi.advance(SECOND);
        dashi.wait_for_text(&visitors.to_string());
    }
}

#[gpui_kit::test]
fn the_page_of_a_website_refreshes_every_minute_and_home_does_not(cx: &mut TestAppContext) {
    let mut dashi = website(cx);

    for (visitors, views) in [(413, 2_601), (414, 5_201)] {
        dashi.umami.set_figures("Shop", visits(visitors), visits(1));
        dashi.umami.set_traffic("Shop", &[today(views)]);
        let before = requests(&mut dashi);
        dashi.advance(MINUTE - SECOND);
        assert_eq!(requests(&mut dashi), before, "a second too early");

        dashi.advance(SECOND);
        dashi.wait_for_text(&visitors.to_string());
        dashi.wait_for_text(axis_top(views));

        let mut asked = dashi.umami.requested_paths().split_off(before);
        asked.iter_mut().for_each(|path| {
            *path = path.rsplit('/').next().unwrap_or_default().to_owned();
        });
        asked.sort();
        assert_eq!(asked, ["pageviews", "stats"]);
    }
}

#[gpui_kit::test]
fn nothing_is_asked_while_the_window_is_inactive(cx: &mut TestAppContext) {
    for open in [home, website] {
        let mut dashi = open(cx);

        dashi.deactivate();
        let before = requests(&mut dashi);
        dashi.advance(10 * MINUTE);
        assert_eq!(requests(&mut dashi), before);

        // The data is 10 minutes old.
        dashi.activate();
        dashi.wait_for_text("Updated 16:27");

        // Now it is 30 seconds old.
        dashi.deactivate();
        dashi.advance(MINUTE / 2);
        let before = requests(&mut dashi);
        dashi.activate();
        assert_eq!(requests(&mut dashi), before);
        dashi.advance(MINUTE / 2);
        dashi.wait_for_text("Updated 16:28");
    }
}

#[gpui_kit::test]
fn home_refreshes_at_once_when_the_user_comes_back_to_it_late(cx: &mut TestAppContext) {
    let mut dashi = home(cx);
    dashi.tab_to("Shop");
    dashi.press("enter");
    dashi.wait_for_text("Updated 16:17");
    dashi.advance(MINUTE);
    dashi.wait_for_text("Updated 16:18");
    dashi.umami.set_visitors("Shop", 13, &[1]);
    dashi.umami.slow_down(SLOW);

    dashi.press("escape");

    assert!(
        dashi.shows("Updated 16:17"),
        "what it showed is still there"
    );
    assert_eq!(dashi.find("Shop").focused(), Some(true));
    dashi.wait_for_text("13");
    assert!(dashi.shows("Updated 16:18"));
    assert_eq!(dashi.find("Shop").focused(), Some(true));
}

#[gpui_kit::test]
fn home_waits_for_its_minute_when_the_user_comes_back_to_it_soon(cx: &mut TestAppContext) {
    let mut dashi = home(cx);
    dashi.click("Shop");
    dashi.wait_for_text("Updated 16:17");
    dashi.advance(40 * SECOND);

    let before = requests(&mut dashi);
    dashi.press("escape");
    dashi.advance(19 * SECOND);
    assert_eq!(requests(&mut dashi), before);

    dashi.advance(SECOND);
    dashi.wait_for_text("Updated 16:18");
}

#[gpui_kit::test]
fn the_user_refreshes_at_any_time(cx: &mut TestAppContext) {
    for (open, has_chart) in [(home as Open, false), (website, true)] {
        let mut dashi = open(cx);
        for (visitors, views, key) in [
            (21, 2_601, None),
            (22, 5_201, Some("f5")),
            (23, 2_601, Some("secondary-r")),
        ] {
            dashi.umami.set_visitors("Shop", visitors, &[1]);
            dashi.umami.set_figures("Shop", visits(visitors), visits(1));
            dashi.umami.set_traffic("Shop", &[today(views)]);

            match key {
                None => dashi.click("Refresh"),
                Some(key) => dashi.press(key),
            }

            dashi.wait_for_text(&visitors.to_string());
            if has_chart {
                // Until it is there too, the next refresh would be one too many.
                dashi.wait_for_text(axis_top(views));
            }
        }
    }
}

#[gpui_kit::test]
fn refreshes_do_not_pile_up(cx: &mut TestAppContext) {
    for (open, awaited) in [(home as Open, 3), (website, 2)] {
        let mut dashi = open(cx);
        let before = requests(&mut dashi);
        dashi.umami.slow_down(SLOW);

        for _ in 0..3 {
            dashi.click("Refresh");
            dashi.press("f5");
        }
        dashi.deactivate();
        dashi.advance(MINUTE);
        dashi.activate();

        dashi.wait_for_text("Updated 16:18");
        assert_eq!(requests(&mut dashi), before + awaited);

        // The next minute starts with the answer.
        dashi.advance(MINUTE - SECOND);
        assert_eq!(requests(&mut dashi), before + awaited);
        dashi.advance(SECOND);
        dashi.wait_for_text("Updated 16:19");
    }
}

#[gpui_kit::test]
fn the_numbers_stay_until_the_new_ones_come(cx: &mut TestAppContext) {
    for (open, former) in [(home as Open, "12"), (website, "412")] {
        let mut dashi = open(cx);
        dashi.umami.slow_down(SLOW);
        dashi.umami.set_visitors("Blog", 999, &[1]);
        dashi.umami.set_figures("Shop", visits(999), visits(1));
        let texts = dashi.texts();

        dashi.press("f5");
        dashi.umami.wait_for_requests(
            if former == "12" {
                "/websites"
            } else {
                "/stats"
            },
            2,
        );

        assert_eq!(dashi.texts(), texts);
        for loading in ["Loading the key figures", "Loading the chart"] {
            assert!(!dashi.has(loading), "{loading}");
        }
        dashi.wait_for_text("999");
    }
}

#[gpui_kit::test]
fn the_time_of_the_last_update_has_its_date_once_the_day_is_over(cx: &mut TestAppContext) {
    let mut dashi = home_at("2026-12-16T23:59:00+01:00[Europe/Paris]", cx);
    assert!(dashi.shows("Updated 23:59"));
    dashi.umami.break_down(500);

    dashi.advance(MINUTE);

    dashi.wait_for_text("Couldn’t refresh · updated Dec 16, 23:59");
    dashi.umami.recover();
    dashi.advance(MINUTE);
    dashi.wait_for_text("Updated 00:01");
}

#[gpui_kit::test]
fn a_failed_refresh_keeps_the_last_numbers_with_a_warning(cx: &mut TestAppContext) {
    const WARNING: &str = "Couldn’t refresh · updated 16:17";
    for (open, former, route) in [
        (home as Open, "12", "/websites"),
        (home, "12", "/charts"),
        (website, "412", "/websites"),
        (website, "412", "/stats"),
        (website, "412", "/pageviews"),
    ] {
        let mut dashi = open(cx);
        let mut texts = dashi.texts();
        dashi.umami.break_route(route, 500);

        dashi.advance(MINUTE);

        dashi.wait_for_text(WARNING);
        let is_status = |text: &String| text.contains("pdated ");
        let mut shown = dashi.texts();
        shown.retain(|text| !is_status(text));
        texts.retain(|text| !is_status(text));
        assert_eq!(shown, texts, "without {route}");

        // Still there while the next refresh runs, and gone with its success.
        dashi.umami.recover();
        dashi.umami.slow_down(SLOW);
        dashi.advance(MINUTE);
        assert!(dashi.shows(WARNING), "without {route}");
        assert!(dashi.shows(former), "without {route}");
        dashi.wait_for_text("Updated 16:19");
        assert!(!dashi.shows(WARNING), "without {route}");
    }
}

#[gpui_kit::test]
fn cards_that_never_had_figures_are_not_taken_for_an_update(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.set_visitors("Blog", 12, &[12]);
    dashi.umami.break_charts(500);
    dashi.connect();

    dashi.wait_for_text("Figures unavailable");
    assert!(!dashi.texts().iter().any(|text| text.contains("pdated ")));

    dashi.umami.recover();
    dashi.advance(MINUTE);
    dashi.wait_for_text("12");
    assert!(dashi.shows("Updated 16:18"));
}

#[gpui_kit::test]
fn a_refresh_the_user_leaves_goes_no_further_and_starts_over_on_return(cx: &mut TestAppContext) {
    let mut dashi = home(cx);
    dashi.umami.slow_down(SLOW);
    dashi.advance(MINUTE / 2);
    dashi.press("f5");
    dashi.umami.wait_for_requests("/api/websites", 2);

    dashi.deactivate();
    dashi.umami.set_visitors("Shop", 21, &[1]);
    dashi.linger(2 * SLOW);

    let figures = |dashi: &Dashi| dashi.umami.parameters_of("/charts").len();
    assert_eq!(figures(&dashi), 1, "the figures wait for the user");
    assert!(dashi.shows("Updated 16:17"), "neither updated nor failed");

    // The data is half a minute old, but the refresh was not done.
    dashi.umami.slow_down(Duration::ZERO);
    dashi.activate();
    dashi.wait_for_text("21");
    assert_eq!(dashi.umami.parameters_of("/api/websites").len(), 3);
    assert_eq!(figures(&dashi), 2);
}

#[gpui_kit::test]
fn the_cards_left_without_figures_get_them_on_return(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for number in 1..=145 {
        let name = format!("Website {number}");
        dashi.umami.add_website(&name, None);
        dashi.umami.set_visitors(&name, 1000 + number, &[1]);
    }
    dashi.make_room();
    dashi.umami.slow_down_charts(SLOW);
    dashi.connect();
    dashi.wait_for_text("Website 1");
    dashi.umami.wait_for_requests("/charts", 4);

    dashi.deactivate();
    dashi.wait_for_text("1,001");
    dashi.linger(2 * SLOW);
    assert_eq!(dashi.umami.parameters_of("/charts").len(), 4);
    assert!(!dashi.texts().iter().any(|text| text.contains("pdated ")));

    dashi.umami.slow_down_charts(Duration::ZERO);
    dashi.activate();
    dashi.wait_for_text("Updated 16:17");
    for number in 1..=145 {
        assert!(dashi.shows(&format!("1,{number:03}")), "{number}");
    }
}

#[gpui_kit::test]
fn a_first_load_that_failed_is_tried_again_after_a_minute(cx: &mut TestAppContext) {
    let mut dashi = home(cx);
    dashi.umami.break_down(500);
    dashi.click("Shop");
    dashi.wait_for_text("Couldn’t load the key figures");
    dashi.wait_for_text("Couldn’t load the chart");
    assert!(!dashi.texts().iter().any(|text| text.contains("pdated ")));

    dashi.umami.slow_down(SLOW);
    dashi.umami.recover();
    dashi.advance(MINUTE);
    dashi.umami.wait_for_requests("/stats", 2);
    assert!(
        dashi.shows("Couldn’t load the key figures"),
        "the failure does not flicker"
    );
    dashi.wait_for_text("412");
    dashi.wait_for_text("Updated 16:18");
}

#[gpui_kit::test]
fn a_panel_that_failed_can_be_asked_again_while_the_other_loads(cx: &mut TestAppContext) {
    let mut dashi = home(cx);
    dashi.umami.slow_down_route("/pageviews", 2 * SLOW);
    dashi.umami.break_route("/stats", 500);
    dashi.click("Shop");
    dashi.wait_for_text("Couldn’t load the key figures");
    dashi.umami.recover();

    dashi.click("Try again");

    dashi.wait_for_text("412");
    assert!(dashi.has("Loading the chart"));
    dashi.wait_for_text("Updated 16:17");
    assert_eq!(dashi.umami.parameters_of("/pageviews").len(), 1);
}

#[gpui_kit::test]
fn a_key_refused_by_a_refresh_leads_to_the_form(cx: &mut TestAppContext) {
    for open in [home, website] {
        let mut dashi = open(cx);
        dashi.umami.revoke_key();

        dashi.advance(MINUTE);

        dashi.wait_for_text(
            "The server no longer accepts your API key. Paste a new one to reconnect.",
        );
        let before = requests(&mut dashi);
        dashi.advance(10 * MINUTE);
        dashi.press("f5");
        assert_eq!(requests(&mut dashi), before);
    }
}

#[gpui_kit::test]
fn the_cards_follow_the_websites(cx: &mut TestAppContext) {
    let mut dashi = home(cx);
    dashi.tab_to("Shop");
    dashi.umami.rename_website("Shop", "A shop");
    dashi.umami.delete_website("Blog");
    dashi.umami.add_website("Guide", "guide.example");
    dashi.umami.set_visitors("Guide", 77, &[1]);

    dashi.advance(MINUTE);

    dashi.wait_for_text("77");
    assert!(dashi.shows("guide.example"));
    assert!(!dashi.shows("Blog"));
    assert!(!dashi.shows("Shop"));
    assert_eq!(dashi.find("A shop").focused(), Some(true));
    let top_left = |name, dashi: &mut Dashi| dashi.find(name).bounds().origin;
    assert!(top_left("A shop", &mut dashi).x < top_left("Guide", &mut dashi).x);
}

#[gpui_kit::test]
fn a_refresh_leaves_the_cards_where_they_are_scrolled(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    for number in 10..=99 {
        dashi.umami.add_website(&format!("Website {number}"), None);
    }
    dashi.connect();
    dashi.wait_for_text("Website 10");
    dashi.wait_for_text("Updated 16:17");
    dashi.scroll_down(px(1_000.));
    let shown = dashi.texts();
    assert!(!dashi.shows("Website 10"));

    dashi.umami.add_website("Website 999", None);
    dashi.advance(MINUTE);
    dashi.wait_for_text("Updated 16:18");

    let names = |texts: Vec<String>| -> Vec<String> {
        let is_name = |text: &String| text.starts_with("Website ");
        texts.into_iter().filter(is_name).collect()
    };
    assert_eq!(names(dashi.texts()), names(shown));
    dashi.scroll_down(px(20_000.));
    assert!(dashi.shows("Website 999"));
}

#[gpui_kit::test]
fn the_first_website_shows_up_and_the_last_one_leaves(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.connect();
    dashi.wait_for_text("No websites yet");
    dashi.umami.add_website("Blog", "blog.example");

    dashi.advance(MINUTE);
    dashi.wait_for_text("blog.example");
    dashi.wait_for_text("Updated 16:18");

    dashi.umami.delete_website("Blog");
    dashi.advance(MINUTE);
    dashi.wait_for_text("No websites yet");
}

#[gpui_kit::test]
fn the_page_of_a_website_deleted_meanwhile_does_not_keep_its_numbers(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.umami.delete_website("Shop");

    dashi.advance(MINUTE);

    dashi.wait_for_text("This website is no longer available");
    dashi.linger(Duration::from_millis(50));
    assert!(!dashi.shows("412"));
}

#[gpui_kit::test]
fn a_change_of_period_starts_a_new_minute(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.advance(40 * SECOND);
    dashi.click("30 days");
    dashi.wait_for_text("Compared with the previous 30 days");
    dashi.wait_for_text("Dec 16");

    let before = requests(&mut dashi);
    dashi.advance(MINUTE - SECOND);
    assert_eq!(requests(&mut dashi), before);
    dashi.advance(SECOND);
    dashi.umami.wait_for_requests("/stats", 3);
    dashi.umami.wait_for_requests("/pageviews", 3);
    assert_eq!(
        dashi.umami.parameters_of("/stats")[2]["startAt"],
        "1794870000000", // 2026-11-17 00:00 +01:00
    );
}

#[gpui_kit::test]
fn a_late_answer_of_a_refresh_does_not_replace_a_newer_one(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.umami.slow_down(SLOW);
    dashi.umami.set_figures("Shop", visits(555), visits(1));
    dashi.press("f5");
    dashi.umami.wait_for_requests("/stats", 2);
    dashi.umami.wait_for_requests("/pageviews", 2);

    dashi.umami.slow_down(Duration::ZERO);
    dashi.umami.set_figures("Shop", visits(666), visits(1));
    dashi.click("30 days");
    dashi.wait_for_text("666");
    dashi.linger(SLOW + SLOW / 2);

    assert!(dashi.shows("666"));
    assert!(dashi.shows("Compared with the previous 30 days"));
}

#[gpui_kit::test]
fn the_periods_move_with_the_clock(cx: &mut TestAppContext) {
    // The bounds in milliseconds, worked out with the `date` command.
    for (now, period, tick, updated, start, end) in [
        (
            "2026-12-16T23:59:00+01:00[Europe/Paris]",
            "7 days",
            "Thu 17",
            "Updated 00:00",
            "1796943600000", // 2026-12-11 00:00 +01:00
            "1797462000000", // 2026-12-17 00:00 +01:00
        ),
        (
            "2026-12-16T16:59:00+01:00[Europe/Paris]",
            "24 hours",
            "17:00",
            "Updated 17:00",
            "1797354000000", // 2026-12-15 18:00 +01:00
            "1797436800000", // 2026-12-16 17:00 +01:00
        ),
    ] {
        let mut dashi = home_at(now, cx);
        dashi.click("Shop");
        dashi.wait_for_text("Wed 16");
        dashi.click(period);
        dashi.wait_for_text(&format!("Compared with the previous {period}"));
        if period == "24 hours" {
            dashi.wait_for_text("16:00");
        }
        assert!(!dashi.shows(tick), "{period}");

        dashi.advance(MINUTE);

        dashi.wait_for_text(tick);
        // The chart can come before the key figures.
        dashi.wait_for_text(updated);
        for route in ["/stats", "/pageviews"] {
            let requests = dashi.umami.parameters_of(route);
            let last = requests.last().expect("a request");
            assert_eq!(last["startAt"], start, "{route}, {period}");
            assert_eq!(last["endAt"], end, "{route}, {period}");
        }
    }
}

#[gpui_kit::test]
fn the_cards_move_with_the_clock(cx: &mut TestAppContext) {
    let mut dashi = home_at("2026-12-16T23:59:00+01:00[Europe/Paris]", cx);

    dashi.advance(MINUTE);

    dashi.wait_for_text("Updated 00:00");
    let requests = dashi.umami.parameters_of("/charts");
    assert_eq!(requests[1]["startAt"], "1796943600000"); // 2026-12-11 00:00 +01:00
    assert_eq!(requests[1]["endAt"], "1797462000000"); // 2026-12-17 00:00 +01:00
}

type Open = fn(&mut TestAppContext) -> Dashi;

/// How many requests the Server received, once any just sent is there.
fn requests(dashi: &mut Dashi) -> usize {
    dashi.linger(Duration::from_millis(50));
    dashi.umami.requested_paths().len()
}

fn visits(visitors: u64) -> Figures {
    Figures {
        visitors,
        visits: 700,
        views: 900,
        bounces: 70,
        seconds: 7_000,
    }
}

/// What came on the day the tests start.
fn today(views: u64) -> DayCount {
    DayCount {
        day: "2026-12-16",
        visitors: 1,
        views,
    }
}

/// The highest value beside the chart of a day with so many Views, which shows that the chart is
/// there.
fn axis_top(views: u64) -> &'static str {
    if views < 4_000 { "4,000" } else { "8,000" }
}

/// On Home at 16:17, with the Websites Blog and Shop.
fn home(cx: &mut TestAppContext) -> Dashi {
    home_at("2026-12-16T16:17:00+01:00[Europe/Paris]", cx)
}

/// The same at `time`, a date with its time zone.
fn home_at(time: &str, cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open_at(time, cx);
    for (name, domain) in [("Blog", "blog.example"), ("Shop", "shop.example")] {
        dashi.umami.add_website(name, domain);
        dashi.umami.set_visitors(name, 12, &[12]);
    }
    dashi.umami.set_figures("Shop", visits(412), visits(400));
    dashi.umami.set_traffic("Shop", &[today(100)]);
    dashi.connect();
    dashi.wait_for_text("12");
    dashi
}

/// On the page of the Website Shop at 16:17.
fn website(cx: &mut TestAppContext) -> Dashi {
    let mut dashi = home(cx);
    dashi.click("Shop");
    // Once everything is there.
    dashi.wait_for_text("Updated 16:17");
    dashi
}
