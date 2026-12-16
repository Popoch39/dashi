//! The chart of a Website: its Visitors and Views day by day.

use std::time::Duration;

use gpui_kit::{TestAppContext, point, px};

use crate::support::{Dashi, DayCount, Figures, Version};

const CHART: &str = "Visitors and Views day by day";

/// What a real Umami counted on a Website from December 10 to 16, 2026.
const TRAFFIC: [DayCount; 7] = [
    day("2026-12-10", 1_024, 2_450),
    day("2026-12-11", 718, 1_697),
    day("2026-12-12", 594, 1_381),
    day("2026-12-13", 464, 1_016),
    day("2026-12-14", 967, 2_339),
    day("2026-12-15", 902, 2_210),
    day("2026-12-16", 689, 1_619),
];

const FIGURES: Figures = Figures {
    views: 12_712,
    visitors: 3_985,
    visits: 5_719,
    bounces: 2_142,
    seconds: 317_368,
};

const fn day(day: &'static str, visitors: u64, views: u64) -> DayCount {
    DayCount {
        day,
        visitors,
        views,
    }
}

#[gpui_kit::test]
fn hovering_a_day_shows_its_date_and_both_values(cx: &mut TestAppContext) {
    let mut dashi = website_with_traffic(&TRAFFIC, cx);

    for (number, shown) in [
        "Thursday, December 10: Visitors 1,024, Views 2,450",
        "Friday, December 11: Visitors 718, Views 1,697",
        "Saturday, December 12: Visitors 594, Views 1,381",
        "Sunday, December 13: Visitors 464, Views 1,016",
        "Monday, December 14: Visitors 967, Views 2,339",
        "Tuesday, December 15: Visitors 902, Views 2,210",
        "Wednesday, December 16: Visitors 689, Views 1,619",
    ]
    .into_iter()
    .enumerate()
    {
        hover_day(&mut dashi, number);

        dashi.find(shown);
    }
    for text in ["Wednesday, December 16", "689", "1,619"] {
        assert!(dashi.shows(text), "{text}");
    }
}

#[gpui_kit::test]
fn the_tooltip_leaves_with_the_pointer(cx: &mut TestAppContext) {
    let mut dashi = website_with_traffic(&TRAFFIC, cx);
    hover_day(&mut dashi, 6);
    assert!(dashi.shows("Wednesday, December 16"));

    dashi.hover_at("Websites", 0.5, 0.5);

    assert!(!dashi.shows("Wednesday, December 16"));
}

#[gpui_kit::test]
fn days_the_server_leaves_out_are_at_zero(cx: &mut TestAppContext) {
    for version in [Version::V3_4_0, Version::V3_5_1] {
        let mut dashi = Dashi::open(cx);
        dashi.umami.set_version(version);
        let traffic = [
            day("2026-12-10", 2, 3),
            day("2026-12-11", 1, 4),
            day("2026-12-16", 1, 2),
        ];
        open_website(&traffic, &mut dashi);

        for (number, shown) in [
            "Thursday, December 10: Visitors 2, Views 3",
            "Friday, December 11: Visitors 1, Views 4",
            "Saturday, December 12: Visitors 0, Views 0",
            "Sunday, December 13: Visitors 0, Views 0",
            "Monday, December 14: Visitors 0, Views 0",
            "Tuesday, December 15: Visitors 0, Views 0",
            "Wednesday, December 16: Visitors 1, Views 2",
        ]
        .into_iter()
        .enumerate()
        {
            hover_day(&mut dashi, number);

            dashi.find(shown);
        }
    }
}

#[gpui_kit::test]
fn a_website_without_traffic_has_a_flat_chart(cx: &mut TestAppContext) {
    let mut dashi = website_with_traffic(&[], cx);

    for level in ["0", "1", "2", "3", "4"] {
        assert!(dashi.shows(level), "{level}");
    }
    hover_day(&mut dashi, 3);
    dashi.find("Sunday, December 13: Visitors 0, Views 0");
}

#[gpui_kit::test]
fn the_chart_has_the_7_local_days_of_the_period(cx: &mut TestAppContext) {
    // The bounds in milliseconds, worked out with the `date` command.
    for (now, start, end, time_zone, days, first, last) in [
        (
            "2026-12-16T16:17:42-08:00[America/Los_Angeles]",
            "1796889600000", // 2026-12-10 00:00 -08:00
            "1797466620000", // 2026-12-16 16:17 -08:00
            "America/Los_Angeles",
            [
                "Thu 10", "Fri 11", "Sat 12", "Sun 13", "Mon 14", "Tue 15", "Wed 16",
            ],
            ("2026-12-10", "Thursday, December 10"),
            ("2026-12-16", "Wednesday, December 16"),
        ),
        (
            "2026-12-16T00:05:00+13:00[Pacific/Auckland]",
            "1796814000000", // 2026-12-10 00:00 +13:00
            "1797332700000", // 2026-12-16 00:05 +13:00
            "Pacific/Auckland",
            [
                "Thu 10", "Fri 11", "Sat 12", "Sun 13", "Mon 14", "Tue 15", "Wed 16",
            ],
            ("2026-12-10", "Thursday, December 10"),
            ("2026-12-16", "Wednesday, December 16"),
        ),
        // The clocks went back on October 25: one of the days lasts 25 hours.
        (
            "2026-10-28T09:30:00+01:00[Europe/Paris]",
            "1792620000000", // 2026-10-22 00:00 +02:00
            "1793176200000", // 2026-10-28 09:30 +01:00
            "Europe/Paris",
            [
                "Thu 22", "Fri 23", "Sat 24", "Sun 25", "Mon 26", "Tue 27", "Wed 28",
            ],
            ("2026-10-22", "Thursday, October 22"),
            ("2026-10-28", "Wednesday, October 28"),
        ),
        // They went forward at midnight on September 6: that day starts at 1 o'clock.
        (
            "2026-09-12T10:00:00-03:00[America/Santiago]",
            "1788667200000", // 2026-09-06 01:00 -03:00
            "1789218000000", // 2026-09-12 10:00 -03:00
            "America/Santiago",
            [
                "Sun 6", "Mon 7", "Tue 8", "Wed 9", "Thu 10", "Fri 11", "Sat 12",
            ],
            ("2026-09-06", "Sunday, September 6"),
            ("2026-09-12", "Saturday, September 12"),
        ),
        // A time zone without a name cannot be told to Umami: the days are those of UTC.
        (
            "2026-12-16T00:30:00+01:00[+01:00]",
            "1796774400000", // 2026-12-09 00:00 +00:00
            "1797377400000", // 2026-12-15 23:30 +00:00
            "UTC",
            [
                "Wed 9", "Thu 10", "Fri 11", "Sat 12", "Sun 13", "Mon 14", "Tue 15",
            ],
            ("2026-12-09", "Wednesday, December 9"),
            ("2026-12-15", "Tuesday, December 15"),
        ),
    ] {
        let mut dashi = Dashi::open_at(now, cx);
        dashi.umami.add_website("Shop", "shop.example");
        let traffic = [day(first.0, 12, 34), day(last.0, 56, 78)];
        dashi.umami.set_traffic("Shop", &traffic);
        dashi.connect();
        dashi.wait_for_text("Shop");

        dashi.click("Shop");
        dashi.wait_for_text(days[6]);

        let requests = dashi.umami.parameters_of("/pageviews");
        assert_eq!(requests.len(), 1, "at {now}");
        for (name, value) in [
            ("startAt", start),
            ("endAt", end),
            ("timezone", time_zone),
            ("unit", "day"),
        ] {
            assert_eq!(requests[0][name], value, "{name} at {now}");
        }
        let texts = dashi.texts();
        let shown = texts.iter().filter(|text| days.contains(&text.as_str()));
        assert_eq!(shown.collect::<Vec<_>>(), days, "at {now}");
        hover_day(&mut dashi, 0);
        dashi.find(&format!("{}: Visitors 12, Views 34", first.1));
        hover_day(&mut dashi, 6);
        dashi.find(&format!("{}: Visitors 56, Views 78", last.1));
    }
}

#[gpui_kit::test]
fn the_values_are_short_on_the_axis_and_whole_in_the_tooltip(cx: &mut TestAppContext) {
    for (views, levels, shown) in [
        (7, ["0", "2", "4", "6", "8"], "7"),
        (100, ["0", "25", "50", "75", "100"], "100"),
        (2_450, ["0", "1,000", "2,000", "3,000", "4,000"], "2,450"),
        (47_018, ["0", "20K", "40K", "60K", "80K"], "47,018"),
        (9_876_543, ["0", "2.5M", "5M", "7.5M", "10M"], "9,876,543"),
    ] {
        let mut dashi = website_with_traffic(&[day("2026-12-16", 1, views)], cx);

        for level in levels {
            assert!(dashi.shows(level), "{level} for {views}");
        }
        hover_day(&mut dashi, 6);
        dashi.find(&format!(
            "Wednesday, December 16: Visitors 1, Views {shown}"
        ));
    }
}

#[gpui_kit::test]
fn the_tooltip_stays_in_the_window(cx: &mut TestAppContext) {
    let mut dashi = website_with_traffic(&TRAFFIC, cx);

    // The lowest window cuts the chart.
    for (width, height) in [(1200., 800.), (400., 1000.), (1200., 480.)] {
        dashi.resize(width, height);
        for (across, shown) in [
            (0.01, "Thursday, December 10: Visitors 1,024, Views 2,450"),
            (0.45, "Sunday, December 13: Visitors 464, Views 1,016"),
            (0.55, "Sunday, December 13: Visitors 464, Views 1,016"),
            (0.99, "Wednesday, December 16: Visitors 689, Views 1,619"),
        ] {
            for down in [0.02, 0.45] {
                dashi.hover_at(CHART, across, down);

                let place = format!("at {across}, {down} of the chart, in {width} by {height}");
                let bounds = dashi.find(shown).bounds();
                assert!(bounds.left() >= px(0.), "{place}");
                assert!(bounds.top() >= px(0.), "{place}");
                assert!(bounds.right() <= px(width), "{place}");
                assert!(bounds.bottom() <= px(height), "{place}");
            }
        }
    }
}

#[gpui_kit::test]
fn the_tooltip_leaves_the_points_it_reads_in_sight(cx: &mut TestAppContext) {
    let mut dashi = website_with_traffic(&TRAFFIC, cx);
    let hides_a_point = |dashi: &mut Dashi| {
        let tooltip = dashi.find_tooltip().bounds();
        let marks = dashi.chart_marks();
        marks.iter().any(|mark| mark.intersects(&tooltip))
    };

    dashi.resize(1200., 800.);
    dashi.point_at(point(px(400.), px(450.)));
    assert!(!hides_a_point(&mut dashi), "at 400, 450");

    // The narrowest has room above or below only, the lowest on the sides only.
    for (width, height) in [(1200., 800.), (400., 1000.), (1200., 480.)] {
        dashi.resize(width, height);
        for across in 1..40 {
            for down in [0.02, 0.2, 0.4, 0.5] {
                let across = across as f32 / 40.;
                dashi.hover_at(CHART, across, down);

                // The lowest window can show less than the whole chart.
                if height >= 800. {
                    assert_eq!(dashi.chart_marks().len(), 2, "one for each series");
                }
                let place = format!("at {across}, {down} of the chart, in {width} by {height}");
                assert!(!hides_a_point(&mut dashi), "{place}");
            }
        }
    }
}

#[gpui_kit::test]
fn the_key_figures_are_readable_while_the_chart_loads(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi
        .umami
        .slow_down_route("/pageviews", Duration::from_millis(500));
    dashi.umami.add_website("Shop", "shop.example");
    dashi.umami.set_traffic("Shop", &TRAFFIC);
    dashi.umami.set_figures("Shop", FIGURES, FIGURES);
    dashi.connect();
    dashi.wait_for_text("Shop");

    dashi.click("Shop");

    dashi.wait_for_text("3,985");
    dashi.find("Loading the chart");
    dashi.wait_for_text("Wed 16");
    assert!(dashi.shows("3,985"));
}

#[gpui_kit::test]
fn a_chart_that_fails_leaves_the_key_figures_and_can_be_asked_again(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.break_route("/pageviews", 500);
    dashi.umami.add_website("Shop", "shop.example");
    dashi.umami.set_traffic("Shop", &TRAFFIC);
    dashi.umami.set_figures("Shop", FIGURES, FIGURES);
    dashi.connect();
    dashi.wait_for_text("Shop");

    dashi.click("Shop");

    dashi.wait_for_text("Couldn’t load the chart");
    assert!(dashi.shows("The server answered with an error (500)."));
    dashi.wait_for_text("3,985");

    dashi.umami.recover();
    dashi.click("Try again");
    dashi.wait_for_text("Wed 16");
    assert!(!dashi.shows("Couldn’t load the chart"));
    assert!(dashi.shows("3,985"));
}

#[gpui_kit::test]
fn a_legend_names_both_series_even_without_the_key_figures(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.break_route("/stats", 500);

    open_website(&TRAFFIC, &mut dashi);

    dashi.wait_for_text("Couldn’t load the key figures");
    // The Key figures of the same names are not there.
    assert!(dashi.shows("Visitors"));
    assert!(dashi.shows("Views"));
    hover_day(&mut dashi, 6);
    dashi.find("Wednesday, December 16: Visitors 689, Views 1,619");
}

/// Moves the pointer over the day number `number` of the 7 of the chart.
fn hover_day(dashi: &mut Dashi, number: usize) {
    // Just inside the chart at both ends.
    let share = (number as f32 / 6.).clamp(0.01, 0.99);
    dashi.hover_at(CHART, share, 0.5);
}

/// On the page of a Website with `traffic`, once its chart is there.
fn website_with_traffic(traffic: &[DayCount], cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open(cx);
    open_website(traffic, &mut dashi);
    dashi
}

/// Connects to a Server that has a Website with `traffic`, and opens it until its chart is there.
fn open_website(traffic: &[DayCount], dashi: &mut Dashi) {
    dashi.umami.add_website("Shop", "shop.example");
    dashi.umami.set_traffic("Shop", traffic);
    dashi.connect();
    dashi.wait_for_text("Shop");
    dashi.click("Shop");
    dashi.wait_for_text("Wed 16");
}
