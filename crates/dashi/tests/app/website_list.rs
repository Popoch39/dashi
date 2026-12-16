//! The Websites listed once connected.

use gpui_kit::TestAppContext;

use crate::support::{Dashi, Role, Version};

#[gpui_kit::test]
fn every_website_is_listed_beyond_the_first_page(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.limit_pages(20);
    let names: Vec<_> = (1..=45).map(|number| format!("Website {number}")).collect();
    for name in &names {
        dashi.umami.add_website(name, "website.example");
    }

    dashi.connect();

    dashi.wait_for_text("Websites");
    dashi.make_room();
    for name in &names {
        assert!(dashi.shows(name), "{name} is missing");
    }
}

#[gpui_kit::test]
fn the_websites_of_every_team_are_listed_once(cx: &mut TestAppContext) {
    for version in [Version::V3_4_0, Version::V3_5_1] {
        let mut dashi = Dashi::open(cx);
        dashi.umami.set_version(version);
        dashi.umami.add_website("Blog", "blog.example");
        let owned = dashi.umami.add_team("Studio", Role::Owner);
        dashi
            .umami
            .add_team_website(&owned, "Portfolio", "studio.example");
        let joined = dashi.umami.add_team("Agency", Role::Member);
        dashi
            .umami
            .add_team_website(&joined, "Client", "client.example");

        dashi.connect();

        dashi.wait_for_text("Websites");
        let texts = dashi.texts();
        for name in ["Blog", "Portfolio", "Client"] {
            let count = texts.iter().filter(|text| *text == name).count();
            assert_eq!(count, 1, "{name} in {texts:#?}");
        }
    }
}

#[gpui_kit::test]
fn teams_that_cannot_be_read_do_not_prevent_connecting(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.break_teams(403);

    dashi.connect();

    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn websites_are_sorted_by_name_then_domain(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Shop", "shop.example");
    dashi.umami.add_website("blog", "z.example");
    dashi.umami.add_website("Atlas", "atlas.example");
    dashi.umami.add_website("Blog", "a.example");

    dashi.connect();

    dashi.wait_for_text("Websites");
    let mut domains = dashi.texts();
    domains.retain(|text| text.ends_with(".example"));
    assert_eq!(
        domains,
        ["atlas.example", "a.example", "z.example", "shop.example"]
    );
}

#[gpui_kit::test]
fn a_website_without_a_domain_shows_its_name_alone(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", None);

    dashi.connect();

    dashi.wait_for_text("0");
    let server = dashi.umami.url().replace("http://", "");
    let header = format!("{server} · last 7 days");
    assert_eq!(
        dashi.texts(),
        [
            header.as_str(),
            "Websites",
            "Updated 16:17",
            "Blog",
            "0",
            "visitors"
        ]
    );
}
