//! Pictures of every screen, to look at: `make screenshots`. They need a GPU, so they only run on
//! demand.

use std::time::Duration;

use crate::support::{DayCount, Figures, Role, Studio, Version};

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn connection_form() {
    let mut studio = Studio::open();
    studio.shoot("connection-form");

    studio.press("enter");
    studio.shoot("connection-form-empty");

    studio.umami.slow_down(Duration::from_secs(1));
    studio.umami.set_version(Version::V2_19_0);
    studio.connect();
    studio.wait_for("Connecting…");
    studio.shoot("connection-form-checking");

    studio.wait_for("Connect");
    studio.shoot("connection-form-key-refused");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn connection_form_over_http() {
    let mut studio = Studio::open();
    studio.type_text("http://analytics.example.com");
    studio.shoot("connection-form-http");

    studio.resize(400., 480.);
    studio.shoot("connection-form-http-smallest");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn connection_form_redirected() {
    let mut studio = Studio::open();
    studio
        .umami
        .redirect_to("https://a-long-name-for-analytics.internal.example.com/umami".to_owned());
    studio.connect();
    studio.wait_for("Connecting…");
    studio.wait_for("Connect");
    studio.shoot("connection-form-redirected");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn home() {
    let mut studio = Studio::open();
    studio
        .umami
        .add_website("Café Lumière", "cafe-lumiere.example");
    studio.umami.add_website("Atlas Docs", "docs.atlas.example");
    studio.umami.add_website("No domain", None);
    studio.umami.add_website(
        "The Long Winding Journal of Small Mountain Railways",
        "small-mountain-railways.journal.example",
    );
    let team = studio.umami.add_team("Studio", Role::Owner);
    studio
        .umami
        .add_team_website(&team, "Studio Shop", "shop.studio.example");

    studio.connect();

    studio.wait_for("Atlas Docs");
    studio.shoot("home");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn website() {
    let figures = Figures {
        views: 12_940,
        visitors: 3_315,
        visits: 4_102,
        bounces: 1_969,
        seconds: 418_404,
    };
    let previous = Figures {
        views: 12_951,
        visitors: 2_960,
        visits: 4_273,
        bounces: 1_923,
        seconds: 440_119,
    };
    let mut studio = Studio::open();
    studio.umami.add_website("Atlas Docs", "docs.atlas.example");
    studio.umami.add_website("Quiet Harbor", "quiet.example");
    studio.umami.set_figures("Atlas Docs", figures, previous);
    studio.umami.set_traffic("Atlas Docs", &traffic());
    studio.connect();
    studio.wait_for("Atlas Docs");
    studio.press("tab");
    studio.shoot("home-focused");

    studio.press("enter");
    studio.wait_for("3,315");
    studio.wait_for("Wed 16");
    studio.shoot("website");
    studio.press("tab");
    studio.shoot("website-back-focused");
    for (name, width) in [("website-medium", 640.), ("website-narrow", 400.)] {
        studio.resize(width, 800.);
        studio.shoot(name);
    }
    studio.resize(1200., 800.);

    studio.press("escape");
    studio.press("tab");
    studio.press("enter");
    studio.wait_for("No earlier data");
    studio.shoot("website-without-traffic");

    studio.press("escape");
    studio.umami.slow_down(Duration::from_secs(1));
    studio.umami.break_down(500);
    studio.press("enter");
    studio.shoot("website-loading");
    studio.wait_for("Try again");
    studio.press("tab");
    studio.press("tab");
    studio.shoot("website-failed");
    studio.resize(400., 800.);
    studio.shoot("website-failed-narrow");
}
#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn website_chart() {
    const CHART: &str = "Visitors and Views day by day";
    let mut studio = Studio::open();
    studio.umami.add_website("Atlas Docs", "docs.atlas.example");
    studio.umami.set_traffic("Atlas Docs", &traffic());
    studio.connect();
    studio.wait_for("Atlas Docs");
    studio.press("tab");
    studio.press("enter");
    studio.wait_for("Wed 16");
    for (name, width, across) in [
        ("website-chart-hovered", 1200., 0.5),
        ("website-chart-first-day", 1200., 0.01),
        ("website-chart-last-day", 1200., 0.99),
        ("website-chart-narrow-hovered", 400., 0.55),
    ] {
        studio.resize(width, 900.);
        studio.hover_at(CHART, across, 0.3);
        studio.shoot(name);
    }

    studio.press("escape");
    studio.resize(1200., 800.);
    studio
        .umami
        .slow_down_route("/pageviews", Duration::from_secs(1));
    studio.umami.break_route("/pageviews", 500);
    studio.press("enter");
    studio.wait_for("No earlier data");
    studio.shoot("website-chart-loading");
    studio.wait_for("Try again");
    studio.shoot("website-chart-failed");
}

/// A week with a day without traffic.
fn traffic() -> [DayCount; 6] {
    [
        ("2026-12-10", 610, 2_450),
        ("2026-12-11", 718, 1_697),
        ("2026-12-12", 594, 1_381),
        ("2026-12-14", 967, 2_339),
        ("2026-12-15", 902, 2_210),
        ("2026-12-16", 389, 819),
    ]
    .map(|(day, visitors, views)| DayCount {
        day,
        visitors,
        views,
    })
}
