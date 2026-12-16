//! The Period of a Website: choosing it, what is asked for it, and what is shown meanwhile.

use std::time::Duration;

use gpui_kit::TestAppContext;

use crate::support::{Dashi, DayCount, Figures, HourCount};

const PERIODS: [&str; 3] = ["24 hours", "7 days", "30 days"];
/// How long an answer that comes late takes, in real time.
const SLOW: Duration = Duration::from_millis(400);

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
fn a_website_opens_on_7_days_whatever_was_chosen_before(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    assert_eq!(chosen(&mut dashi), ["7 days"]);

    dashi.click("30 days");
    assert_eq!(chosen(&mut dashi), ["30 days"]);

    dashi.press("escape");
    dashi.click("Shop");
    assert_eq!(chosen(&mut dashi), ["7 days"]);
}

#[gpui_kit::test]
fn the_period_is_chosen_from_the_keyboard(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.tab_to("7 days");

    for (key, period) in [
        ("right", "30 days"),
        ("left", "7 days"),
        ("left", "24 hours"),
        ("left", "30 days"),
        ("right", "24 hours"),
    ] {
        dashi.press(key);

        assert_eq!(chosen(&mut dashi), [period], "{key}");
        assert_eq!(dashi.find(period).focused(), Some(true), "{key}");
    }

    // One stop of the Tab key: it leaves from there and comes back to the one chosen.
    dashi.press("shift-tab");
    assert_eq!(dashi.find("Refresh").focused(), Some(true));
    dashi.press("tab");
    assert_eq!(dashi.find("24 hours").focused(), Some(true));
}

#[gpui_kit::test]
fn the_key_figures_their_changes_and_the_chart_follow_the_period(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.find("Visitors 3,985, up 8%");
    assert!(dashi.shows("Compared with the previous 7 days"));

    for (period, visitors, previous, shown) in [
        ("24 hours", 412, 400, "Visitors 412, up 3%"),
        ("30 days", 9_870, 19_740, "Visitors 9,870, down 50%"),
        ("7 days", 3_986, 3_986, "Visitors 3,986, no change"),
    ] {
        let figures = |visitors| Figures {
            visitors,
            ..FIGURES
        };
        dashi
            .umami
            .set_figures("Shop", figures(visitors), figures(previous));

        dashi.click(period);

        dashi.wait_for_text(&format!("Compared with the previous {period}"));
        dashi.find(shown);
        dashi.wait_for_text(match period {
            "24 hours" => "16:00",
            "30 days" => "Dec 16",
            _ => "Wed 16",
        });
    }
}

#[gpui_kit::test]
fn each_period_has_its_bounds(cx: &mut TestAppContext) {
    // The bounds in milliseconds, worked out with the `date` command.
    for (now, time_zone, period, unit, start, end) in [
        (
            "2026-12-16T16:17:42+01:00[Europe/Paris]",
            "Europe/Paris",
            "24 hours",
            "hour",
            "1797350400000", // 2026-12-15 17:00 +01:00
            "1797434220000", // 2026-12-16 16:17 +01:00
        ),
        (
            "2026-12-16T16:17:42+01:00[Europe/Paris]",
            "Europe/Paris",
            "30 days",
            "day",
            "1794870000000", // 2026-11-17 00:00 +01:00
            "1797434220000", // 2026-12-16 16:17 +01:00
        ),
        // The hours of India start at the half hours of UTC.
        (
            "2026-12-16T16:17:00+05:30[Asia/Kolkata]",
            "Asia/Kolkata",
            "24 hours",
            "hour",
            "1797334200000", // 2026-12-15 17:00 +05:30
            "1797418020000", // 2026-12-16 16:17 +05:30
        ),
        // The clocks went back on October 25.
        (
            "2026-10-25T09:30:00+01:00[Europe/Paris]",
            "Europe/Paris",
            "24 hours",
            "hour",
            "1792832400000", // 2026-10-24 11:00 +02:00
            "1792917000000", // 2026-10-25 09:30 +01:00
        ),
        (
            "2026-11-10T09:30:00+01:00[Europe/Paris]",
            "Europe/Paris",
            "30 days",
            "day",
            "1791756000000", // 2026-10-12 00:00 +02:00
            "1794299400000", // 2026-11-10 09:30 +01:00
        ),
        // They went forward on March 29.
        (
            "2026-03-29T09:10:00+02:00[Europe/Paris]",
            "Europe/Paris",
            "24 hours",
            "hour",
            "1774684800000", // 2026-03-28 09:00 +01:00
            "1774768200000", // 2026-03-29 09:10 +02:00
        ),
        (
            "2026-04-10T10:00:00+02:00[Europe/Paris]",
            "Europe/Paris",
            "30 days",
            "day",
            "1773270000000", // 2026-03-12 00:00 +01:00
            "1775808000000", // 2026-04-10 10:00 +02:00
        ),
        // A time zone without a name cannot be told to Umami: the hours are those of UTC.
        (
            "2026-12-16T16:17:00+01:00[+01:00]",
            "UTC",
            "24 hours",
            "hour",
            "1797350400000", // 2026-12-15 16:00 +00:00
            "1797434220000", // 2026-12-16 15:17 +00:00
        ),
    ] {
        let mut dashi = website_at(now, cx);

        dashi.click(period);

        dashi.wait_for_text(&format!("Compared with the previous {period}"));
        for route in ["/stats", "/pageviews"] {
            dashi.umami.wait_for_requests(route, 2);
            let request = &dashi.umami.parameters_of(route)[1];
            for (name, value) in [("startAt", start), ("endAt", end), ("timezone", time_zone)] {
                assert_eq!(request[name], value, "{name} of {route}, {period} at {now}");
            }
        }
        let requests = dashi.umami.parameters_of("/pageviews");
        assert_eq!(requests[1]["unit"], unit, "{period} at {now}");
    }
}

#[gpui_kit::test]
fn the_last_24_hours_have_a_point_per_hour(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    let traffic = [
        hour("2026-12-15T17", 12, 34),
        hour("2026-12-15T23", 3, 5),
        hour("2026-12-16T16", 1_024, 2_450),
    ];
    dashi.umami.set_hourly_traffic("Shop", &traffic);

    dashi.click("24 hours");
    dashi.wait_for_text("16:00");

    let points = points(24, "hour by hour", &mut dashi);
    assert_eq!(points.len(), 24);
    for (number, point) in [
        (
            0,
            "Tuesday, December 15, 17:00–18:00: Visitors 12, Views 34",
        ),
        (1, "Tuesday, December 15, 18:00–19:00: Visitors 0, Views 0"),
        (6, "Tuesday, December 15, 23:00–00:00: Visitors 3, Views 5"),
        (
            7,
            "Wednesday, December 16, 00:00–01:00: Visitors 0, Views 0",
        ),
        (
            23,
            "Wednesday, December 16, 16:00–17:00: Visitors 1,024, Views 2,450",
        ),
    ] {
        assert_eq!(points[number], point);
    }
}

#[gpui_kit::test]
fn an_hour_that_the_clocks_repeat_is_one_point(cx: &mut TestAppContext) {
    let mut dashi = website_at("2026-10-25T09:30:00+01:00[Europe/Paris]", cx);
    let traffic = [
        hour("2026-10-25T01", 2, 2),
        hour("2026-10-25T02", 4, 4),
        hour("2026-10-25T03", 2, 2),
    ];
    dashi.umami.set_hourly_traffic("Shop", &traffic);

    dashi.click("24 hours");
    dashi.wait_for_text("09:00");

    let points = points(23, "hour by hour", &mut dashi);
    assert_eq!(points.len(), 23);
    assert_eq!(
        points[0],
        "Saturday, October 24, 11:00–12:00: Visitors 0, Views 0"
    );
    assert_eq!(
        points[14..17],
        [
            "Sunday, October 25, 01:00–02:00: Visitors 2, Views 2",
            "Sunday, October 25, 02:00–03:00: Visitors 4, Views 4",
            "Sunday, October 25, 03:00–04:00: Visitors 2, Views 2",
        ]
    );
    assert_eq!(
        points[22],
        "Sunday, October 25, 09:00–10:00: Visitors 0, Views 0"
    );
}

#[gpui_kit::test]
fn an_hour_that_the_clocks_skip_is_no_point(cx: &mut TestAppContext) {
    let mut dashi = website_at("2026-03-29T09:10:00+02:00[Europe/Paris]", cx);
    let traffic = [hour("2026-03-29T01", 2, 2), hour("2026-03-29T03", 3, 3)];
    dashi.umami.set_hourly_traffic("Shop", &traffic);

    dashi.click("24 hours");
    dashi.wait_for_text("09:00");

    let points = points(24, "hour by hour", &mut dashi);
    assert_eq!(points.len(), 24);
    assert_eq!(
        points[0],
        "Saturday, March 28, 09:00–10:00: Visitors 0, Views 0"
    );
    assert_eq!(
        points[16..18],
        [
            "Sunday, March 29, 01:00–02:00: Visitors 2, Views 2",
            "Sunday, March 29, 03:00–04:00: Visitors 3, Views 3",
        ]
    );
    assert_eq!(
        points[23],
        "Sunday, March 29, 09:00–10:00: Visitors 0, Views 0"
    );
}

#[gpui_kit::test]
fn the_last_30_days_have_a_point_per_day(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    let day = |day, visitors, views| DayCount {
        day,
        visitors,
        views,
    };
    let traffic = [day("2026-11-17", 12, 34), day("2026-12-16", 56, 78)];
    dashi.umami.set_traffic("Shop", &traffic);

    dashi.click("30 days");
    dashi.wait_for_text("Dec 16");

    let points = points(30, "day by day", &mut dashi);
    assert_eq!(points.len(), 30);
    assert_eq!(points[0], "Tuesday, November 17: Visitors 12, Views 34");
    assert_eq!(points[14], "Tuesday, December 1: Visitors 0, Views 0");
    assert_eq!(points[29], "Wednesday, December 16: Visitors 56, Views 78");
}

#[gpui_kit::test]
fn the_dates_under_the_chart_do_not_overlap(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    for (period, dates) in [
        (
            "24 hours",
            ["20:00", "00:00", "04:00", "08:00", "12:00", "16:00"],
        ),
        (
            "30 days",
            ["Nov 21", "Nov 26", "Dec 1", "Dec 6", "Dec 11", "Dec 16"],
        ),
    ] {
        dashi.click(period);
        dashi.wait_for_text(dates[5]);

        // Beside the time of the last update.
        let is_date = |text: &String| {
            !text.starts_with("Updated")
                && (text.contains(':') || text.contains("Nov") || text.contains("Dec"))
        };
        let shown: Vec<_> = dashi.texts().into_iter().filter(is_date).collect();
        assert_eq!(shown, dates);
    }
}

#[gpui_kit::test]
fn a_late_answer_for_an_earlier_period_is_dropped(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.umami.slow_down(SLOW);
    let late = Figures {
        visitors: 9_870,
        ..FIGURES
    };
    dashi.umami.set_figures("Shop", late, PREVIOUS_FIGURES);
    dashi.click("30 days");
    dashi.umami.wait_for_requests("/stats", 2);
    dashi.umami.wait_for_requests("/pageviews", 2);

    dashi.umami.slow_down(Duration::ZERO);
    let last = Figures {
        visitors: 412,
        ..FIGURES
    };
    dashi.umami.set_figures("Shop", last, PREVIOUS_FIGURES);
    dashi.click("24 hours");
    dashi.wait_for_text("412");
    dashi.wait_for_text("16:00");
    dashi.linger(SLOW + SLOW / 2);

    assert!(dashi.shows("412"));
    assert!(dashi.shows("Compared with the previous 24 hours"));
    assert!(dashi.shows("16:00"));
    assert!(!dashi.shows("Dec 16"));
}

#[gpui_kit::test]
fn a_late_answer_for_a_website_left_is_dropped(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.add_website("Shop", "shop.example");
    let other = Figures {
        visitors: 412,
        ..FIGURES
    };
    dashi.umami.set_figures("Blog", other, PREVIOUS_FIGURES);
    dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);
    dashi.connect();
    dashi.wait_for_text("Shop");
    dashi.umami.slow_down(SLOW);
    dashi.click("Shop");
    dashi.umami.wait_for_requests("/stats", 1);
    dashi.umami.wait_for_requests("/pageviews", 1);

    dashi.press("escape");
    dashi.umami.slow_down(Duration::ZERO);
    dashi.click("Blog");
    dashi.wait_for_text("412");
    dashi.linger(SLOW + SLOW / 2);

    assert!(dashi.shows("blog.example"));
    assert!(dashi.shows("412"));
    assert!(!dashi.shows("3,985"));
}

#[gpui_kit::test]
fn what_was_shown_stays_until_the_answer_comes(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.wait_for_text("Wed 16");
    dashi.umami.slow_down(Duration::from_millis(300));
    let next = Figures {
        visitors: 412,
        ..FIGURES
    };
    dashi.umami.set_figures("Shop", next, PREVIOUS_FIGURES);

    dashi.click("24 hours");
    assert_eq!(chosen(&mut dashi), ["24 hours"]);
    dashi.umami.wait_for_requests("/stats", 2);
    dashi.umami.wait_for_requests("/pageviews", 2);

    // Still under the name of the Period they are of.
    for text in ["3,985", "Compared with the previous 7 days", "Wed 16"] {
        assert!(dashi.shows(text), "{text}");
    }
    dashi.wait_for_text("412");
    dashi.wait_for_text("16:00");
    for text in ["3,985", "Compared with the previous 7 days", "Wed 16"] {
        assert!(!dashi.shows(text), "{text}");
    }
}

#[gpui_kit::test]
fn a_period_that_fails_does_not_show_the_figures_of_another(cx: &mut TestAppContext) {
    let mut dashi = website(cx);
    dashi.wait_for_text("Wed 16");
    dashi.umami.break_down(500);

    dashi.click("30 days");

    dashi.wait_for_text("Couldn’t load the key figures");
    dashi.wait_for_text("Couldn’t load the chart");
    assert!(!dashi.shows("3,985"));
    assert!(!dashi.shows("Wed 16"));

    dashi.umami.recover();
    dashi.click("24 hours");
    dashi.wait_for_text("Compared with the previous 24 hours");
    dashi.wait_for_text("16:00");
    assert!(dashi.shows("3,985"));
}

/// What the tooltip says of each of the `count` points of the chart, once each.
fn points(count: usize, unit: &str, dashi: &mut Dashi) -> Vec<String> {
    let chart = format!("Visitors and Views {unit}");
    let mut points = Vec::new();
    for number in 0..count {
        // Just inside the chart at both ends.
        let share = (number as f32 / (count - 1) as f32).clamp(0.01, 0.99);
        dashi.hover_at(&chart, share, 0.5);
        points.push(dashi.tooltip());
    }
    points.dedup();
    points
}

const fn hour(hour: &'static str, visitors: u64, views: u64) -> HourCount {
    HourCount {
        hour,
        visitors,
        views,
    }
}

/// The Periods shown as the current one.
fn chosen(dashi: &mut Dashi) -> Vec<&'static str> {
    let mut chosen = PERIODS.to_vec();
    chosen.retain(|period| dashi.find(period).selected() == Some(true));
    chosen
}

/// On the page of a Website, once its Key figures are there.
fn website(cx: &mut TestAppContext) -> Dashi {
    website_at("2026-12-16T16:17:00+01:00[Europe/Paris]", cx)
}

/// The same at `time`, a date with its time zone.
fn website_at(time: &str, cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open_at(time, cx);
    dashi.umami.add_website("Shop", "shop.example");
    dashi.umami.set_figures("Shop", FIGURES, PREVIOUS_FIGURES);
    dashi.connect();
    dashi.wait_for_text("Shop");
    dashi.click("Shop");
    dashi.wait_for_text("3,985");
    // Or what the test asks for next could reach the Server first.
    dashi.umami.wait_for_requests("/pageviews", 1);
    dashi
}
