//! The pictures of the README, drawn with the others by `make screenshots`. They show Dashi on a
//! good day; the states to check are in `screenshots`.

use crate::support::{DayCount, Figures, Studio, Umami};

const FEATURED: &str = "Atlas Docs";

#[test]
#[ignore = "draws pictures for people, with a GPU"]
fn readme() {
    let mut studio = Studio::open();
    add_websites(&studio.umami);
    add_analytics(&studio.umami);
    studio.connect();
    studio.wait_for("12.9K");
    studio.resize(1200., 420.);
    studio.shoot("readme-home");

    studio.tab_to(FEATURED);
    studio.press("enter");
    studio.wait_for("48%");
    studio.wait_for("Wed 16");
    studio.resize(1200., 680.);
    studio.shoot("readme-website");
}

fn add_websites(umami: &Umami) {
    for (name, domain, visitors, curve) in [
        (
            FEATURED,
            "docs.atlas.example",
            12_912,
            [
                900, 1800, 950, 2100, 1000, 2300, 1100, 1500, 700, 1400, 1200, 2600, 1300, 2800,
            ],
        ),
        (
            "Café Lumière",
            "cafe-lumiere.example",
            3_983,
            [
                272, 787, 171, 569, 151, 446, 125, 341, 278, 717, 239, 689, 273, 431,
            ],
        ),
        (
            "Field Notes",
            "fieldnotes.example",
            2_140,
            [
                150, 210, 160, 240, 130, 190, 140, 260, 180, 310, 170, 280, 150, 220,
            ],
        ),
        (
            "Harbor Radio",
            "radio.harbor.example",
            48_305,
            [
                3100, 6900, 2800, 6100, 2500, 5400, 2700, 5900, 3000, 6600, 3400, 7200, 3600, 7800,
            ],
        ),
        (
            "Juniper Journal",
            "juniper.example",
            864,
            [38, 52, 41, 60, 47, 66, 52, 71, 58, 80, 63, 92, 70, 104],
        ),
        (
            "Quiet Harbor",
            "quiet-harbor.example",
            27,
            [0, 2, 1, 3, 0, 1, 4, 6, 2, 1, 0, 3, 1, 3],
        ),
        (
            "Studio Shop",
            "shop.studio.example",
            1_234_567,
            [40, 90, 45, 80, 30, 60, 35, 70, 60, 120, 80, 160, 90, 100],
        ),
        (
            "Tiny Tools",
            "tinytools.example",
            612,
            [60, 48, 55, 40, 52, 36, 44, 30, 41, 28, 35, 24, 31, 20],
        ),
    ] {
        umami.add_website(name, domain);
        umami.set_visitors(name, visitors, &curve);
    }
}

fn add_analytics(umami: &Umami) {
    let figures = Figures {
        views: 31_480,
        visitors: 12_912,
        visits: 15_204,
        bounces: 7_298,
        seconds: 1_550_808,
    };
    let previous = Figures {
        views: 28_875,
        visitors: 11_529,
        visits: 14_076,
        bounces: 7_179,
        seconds: 1_379_448,
    };
    umami.set_figures(FEATURED, figures, previous);
    umami.set_traffic(
        FEATURED,
        &[
            ("2026-12-10", 2_010, 4_820),
            ("2026-12-11", 2_240, 5_150),
            ("2026-12-12", 1_480, 3_390),
            ("2026-12-13", 1_390, 3_110),
            ("2026-12-14", 2_380, 5_620),
            ("2026-12-15", 2_610, 6_240),
            ("2026-12-16", 1_290, 3_150),
        ]
        .map(|(day, visitors, views)| DayCount {
            day,
            visitors,
            views,
        }),
    );
}
