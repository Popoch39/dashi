//! The menu of Home.

use std::time::Duration;

use gpui_kit::TestAppContext;

use crate::support::Dashi;

/// Longer than any tooltip takes to show up.
const A_WHILE: Duration = Duration::from_secs(2);

/// A way to open the menu.
type Opening = fn(&mut Dashi);

#[gpui_kit::test]
fn the_name_of_the_menu_leaves_while_it_is_open(cx: &mut TestAppContext) {
    let openings: [(&str, Opening); 2] = [
        ("with a click", |dashi| dashi.click("More")),
        ("from the keyboard", |dashi| {
            dashi.tab_to("More");
            dashi.press("enter");
        }),
    ];
    for (name, open) in openings {
        let mut dashi = Dashi::open(cx);
        dashi.umami.add_website("Blog", "blog.example");
        dashi.connect();
        dashi.wait_for_text("Blog");
        dashi.hover_at("More", 0.4, 0.4);
        dashi.advance(A_WHILE);
        assert!(dashi.shows("More"), "the tooltip, {name}");

        open(&mut dashi);
        dashi.hover_at("More", 0.6, 0.6);
        dashi.advance(A_WHILE);
        assert!(dashi.has("Disconnect"), "the menu, {name}");
        assert!(!dashi.shows("More"), "no tooltip over the menu, {name}");

        dashi.press("escape");
        dashi.hover_at("Blog", 0.5, 0.5);
        dashi.hover_at("More", 0.5, 0.5);
        dashi.advance(A_WHILE);
        assert!(dashi.shows("More"), "the tooltip again, {name}");
    }
}
