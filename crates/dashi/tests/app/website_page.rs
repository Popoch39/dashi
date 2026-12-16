//! The page of a Website: opening it, its Key figures, going back.

use gpui_kit::TestAppContext;

use crate::support::Dashi;

#[gpui_kit::test]
fn a_website_opens_by_click_and_the_button_goes_back(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);

    dashi.click("Shop");

    assert!(dashi.shows("Shop"));
    assert!(dashi.shows("shop.example"));
    assert!(!dashi.shows("Blog"));

    dashi.click("Websites");

    assert!(dashi.shows("Blog"));
    assert!(dashi.shows("Shop"));
}

#[gpui_kit::test]
fn a_website_opens_and_closes_from_the_keyboard(cx: &mut TestAppContext) {
    let mut dashi = home_with_two_websites(cx);
    dashi.press("tab");
    dashi.press("tab");

    for (open, back) in [("enter", "escape"), ("space", "alt-left")] {
        // Back on Home, the focus is where it was: opening again needs no new tab.
        assert_eq!(dashi.find("Shop").focused(), Some(true), "before {open}");

        dashi.press(open);
        assert!(dashi.shows("shop.example"), "{open} opens");
        assert!(!dashi.shows("Blog"), "{open} opens");

        dashi.press(back);
        assert!(dashi.shows("Blog"), "{back} goes back");
    }
}

/// Connected to a Server with the Websites Blog and Shop, on Home.
fn home_with_two_websites(cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.add_website("Shop", "shop.example");
    dashi.connect();
    dashi.wait_for_text("Blog");
    dashi
}
