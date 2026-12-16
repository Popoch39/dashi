//! Pictures of every screen, to look at: `make screenshots`. They need a GPU, so they only run on
//! demand.

use std::time::Duration;

use crate::support::{Role, Studio};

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
