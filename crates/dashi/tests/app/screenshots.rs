//! Pictures of every screen, to look at: `make screenshots`. They need a GPU, so they only run on
//! demand.

use std::time::Duration;

use crate::support::{Figures, Role, Studio};

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn connection_form() {
    let mut studio = Studio::open();
    studio.shoot("connection-form");

    studio.umami.slow_down(Duration::from_secs(1));
    studio.umami.break_down(500);
    studio.connect();
    studio.wait_for("Connecting…");
    studio.shoot("connection-form-checking");

    studio.wait_for("Connect");
    studio.press("tab");
    studio.shoot("connection-form-failed");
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
    studio.connect();
    studio.wait_for("Atlas Docs");
    studio.press("tab");
    studio.shoot("home-focused");

    studio.press("enter");
    studio.wait_for("3,315");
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
