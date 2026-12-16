//! Pictures of every screen, to look at: `make screenshots`. They need a GPU, so they only run on
//! demand.

use std::time::Duration;

use crate::support::{DayCount, Figures, HourCount, Machine, Role, Studio, Umami, Version};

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
    let target = "https://a-long-name-for-analytics.internal.example.com/umami";
    studio.umami.redirect_to(target.to_owned());
    studio.connect();
    studio.wait_for(&format!(
        "This address redirects to {target}. Check the URL."
    ));
    studio.shoot("connection-form-redirected");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn home() {
    let mut studio = Studio::open();
    add_websites(&studio.umami);
    studio.connect();
    studio.wait_for("Figures unavailable");
    studio.hover("Café Lumière");
    studio.shoot("home");

    studio.tab_to("Café Lumière");
    studio.shoot("home-focused");

    studio.resize(640., 800.);
    studio.shoot("home-narrow");
}

/// What says how fresh the screen is, once a refresh failed.
#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn refresh_failed() {
    let mut studio = Studio::open();
    add_websites(&studio.umami);
    studio.connect();
    studio.wait_for("Figures unavailable");
    studio.umami.break_down(500);
    studio.press("f5");
    studio.wait_for("Couldn’t refresh · updated 16:17");
    studio.hover("Refresh");
    studio.shoot("home-refresh-failed");
    studio.tab_to("Refresh");
    for (name, width) in [
        ("home-refresh-failed-medium", 640.),
        ("home-refresh-failed-narrow", 400.),
    ] {
        studio.resize(width, 800.);
        studio.shoot(name);
    }
    studio.resize(1200., 800.);

    studio.umami.recover();
    studio.tab_to("Café Lumière");
    studio.press("enter");
    studio.wait_for("Updated 16:17");
    studio.umami.break_down(500);
    studio.press("f5");
    studio.wait_for("Couldn’t refresh · updated 16:17");
    studio.shoot("website-refresh-failed");
    studio.resize(400., 800.);
    studio.shoot("website-refresh-failed-narrow");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn home_loading() {
    let mut studio = Studio::open();
    add_websites(&studio.umami);
    studio.umami.slow_down_charts(Duration::from_secs(2));
    studio.connect();
    studio.wait_for("Atlas Docs");
    studio.shoot("home-loading");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn home_without_website() {
    let mut studio = Studio::open();
    studio.connect();
    studio.wait_for("No websites yet");
    studio.shoot("home-empty");
}

/// Websites of every kind: busy, new, quiet, without a domain, with a long name, in a team, and
/// one whose figures never come.
fn add_websites(umami: &Umami) {
    umami.add_website("Café Lumière", "cafe-lumiere.example");
    umami.set_visitors(
        "Café Lumière",
        3983,
        &[
            272, 787, 171, 569, 151, 446, 125, 341, 278, 717, 239, 689, 273, 431,
        ],
    );
    umami.add_website("Atlas Docs", "docs.atlas.example");
    umami.set_visitors(
        "Atlas Docs",
        12_912,
        &[
            900, 1800, 950, 2100, 1000, 2300, 1100, 1500, 700, 1400, 1200, 2600, 1300, 2800,
        ],
    );
    umami.add_website("Umbra", None);
    umami.set_visitors("Umbra", 1, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    umami.add_website("Quiet Harbor", "quiet-harbor.example");
    umami.add_website("Lost", "lost.example");
    umami.leave_out_figures("Lost");
    umami.add_website(
        "The Long Winding Journal of Small Mountain Railways",
        "small-mountain-railways.journal.example",
    );
    let team = umami.add_team("Studio", Role::Owner);
    umami.add_team_website(&team, "Studio Shop", "shop.studio.example");
    umami.set_visitors(
        "Studio Shop",
        1_234_567,
        &[40, 90, 45, 80, 30, 60, 35, 70, 60, 120, 80, 160, 90, 100],
    );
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
    studio.tab_to("Atlas Docs");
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
    // Both panels have one: the first comes after the way back and the Periods.
    studio.tab_to("7 days");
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
    studio.tab_to("Atlas Docs");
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

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn website_periods() {
    const HOURS: &str = "Visitors and Views hour by hour";
    let figures = Figures {
        views: 1_940,
        visitors: 612,
        visits: 705,
        bounces: 300,
        seconds: 71_000,
    };
    let mut studio = Studio::open();
    studio.umami.add_website(
        "The Long Winding Journal of Small Mountain Railways",
        "small-mountain-railways.journal.example",
    );
    let name = "The Long Winding Journal of Small Mountain Railways";
    studio.umami.set_figures(name, figures, figures);
    studio.umami.set_traffic(name, &traffic());
    studio.umami.set_hourly_traffic(name, &hourly_traffic());
    studio.connect();
    studio.wait_for(name);
    studio.tab_to(name);
    studio.press("enter");
    studio.wait_for("Wed 16");
    studio.tab_to("7 days");
    studio.shoot("website-period-focused");

    studio.umami.slow_down(Duration::from_secs(1));
    studio.press("left");
    studio.shoot("website-period-awaited");
    studio.wait_for("16:00");
    studio.wait_for("Compared with the previous 24 hours");
    studio.hover_at(HOURS, 0.6, 0.3);
    studio.shoot("website-24-hours");
    studio.resize(400., 900.);
    studio.hover_at(HOURS, 0.6, 0.3);
    studio.shoot("website-24-hours-narrow");

    studio.umami.slow_down(Duration::ZERO);
    studio.press("left");
    studio.wait_for("Dec 16");
    studio.shoot("website-30-days-narrow");
    studio.resize(1200., 800.);
    studio.hover("24 hours");
    studio.shoot("website-30-days");
}

/// A day with a quiet night.
fn hourly_traffic() -> [HourCount; 13] {
    [
        ("2026-12-15T17", 41, 120),
        ("2026-12-15T18", 38, 97),
        ("2026-12-15T19", 30, 81),
        ("2026-12-15T20", 22, 60),
        ("2026-12-15T22", 9, 21),
        ("2026-12-16T07", 12, 30),
        ("2026-12-16T08", 35, 88),
        ("2026-12-16T09", 61, 170),
        ("2026-12-16T10", 72, 214),
        ("2026-12-16T11", 66, 190),
        ("2026-12-16T13", 58, 141),
        ("2026-12-16T15", 80, 231),
        ("2026-12-16T16", 19, 44),
    ]
    .map(|(hour, visitors, views)| HourCount {
        hour,
        visitors,
        views,
    })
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

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn opening() {
    let umami = Umami::start();
    add_websites(&umami);
    umami.slow_down(Duration::from_secs(1));
    umami.break_down(503);
    let machine = Machine::remembering(&umami.url(), Umami::API_KEY);
    let mut studio = Studio::open_on(machine, umami);
    studio.wait_for("Loading your websites");
    studio.shoot("opening");

    studio.wait_for("Try again");
    studio.tab_to("Try again");
    studio.shoot("opening-failed");
    studio.resize(400., 480.);
    studio.shoot("opening-failed-smallest");

    studio.umami.revoke_key();
    studio.press("enter");
    studio.wait_for("The server no longer accepts your API key. Paste a new one to reconnect.");
    studio.resize(1200., 800.);
    studio.shoot("connection-form-key-revoked");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn disconnecting() {
    let umami = Umami::start();
    add_websites(&umami);
    let machine = Machine::remembering(&umami.url(), Umami::API_KEY);
    let mut studio = Studio::open_on(machine, umami);
    studio.wait_for("Figures unavailable");
    studio.tab_to("More");
    studio.shoot("home-menu-focused");
    studio.press("enter");
    studio.press("up");
    studio.shoot("home-menu");
    studio.press("enter");
    studio.shoot("disconnecting");
    studio.resize(400., 480.);
    studio.shoot("disconnecting-smallest");
    studio.resize(1200., 800.);

    studio.machine.keyring.protect();
    studio.tab_to("Disconnect");
    studio.shoot("disconnecting-confirm-focused");
    studio.press("enter");
    studio.wait_for("Connect");
    studio.shoot("connection-form-key-not-erased");
}

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn without_keyring() {
    let umami = Umami::start();
    add_websites(&umami);
    let machine = Machine::remembering(&umami.url(), Umami::API_KEY);
    machine.keyring.remove();
    let mut studio = Studio::open_on(machine, umami);
    studio.wait_for("Connect");
    studio.shoot("connection-form-without-keyring");

    studio.type_text(Umami::API_KEY);
    studio.press("enter");
    studio.wait_for("Dismiss");
    studio.wait_for("Figures unavailable");
    studio.hover("Dismiss");
    studio.shoot("home-without-keyring");
    studio.resize(400., 800.);
    studio.shoot("home-without-keyring-narrow");
}

/// Home once the user left a Server whose key stays in the keyring.
#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn key_left() {
    let umami = Umami::start();
    add_websites(&umami);
    // The same Server under another name, which makes it another one for Dashi.
    let former = umami.url().replace("127.0.0.1", "localhost");
    let machine = Machine::remembering(&former, "umami_NoLongerAccepted");
    machine.keyring.refuse_erasing();
    let mut studio = Studio::open_on(machine, umami);
    studio.wait_for("Connect");
    studio.tab_to("Server URL");
    studio.press("secondary-a");
    studio.connect();
    studio.wait_for("Dismiss");
    studio.wait_for("Figures unavailable");
    studio.shoot("home-key-left");
    studio.resize(400., 800.);
    studio.shoot("home-key-left-narrow");
}
