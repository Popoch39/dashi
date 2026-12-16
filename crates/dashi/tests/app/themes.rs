//! The light and dark themes: following the system, choosing one, remembering it.

use std::fs;

use gpui_kit::TestAppContext;

use crate::support::{Dashi, Machine};

const CHOICES: [&str; 3] = ["System", "Light", "Dark"];

/// The app on `machine`, connected to an Umami that holds the Website "Blog".
fn connected_on(machine: Machine, cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open_on(machine, cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.set_visitors("Blog", 12, &[3, 9]);
    dashi.connect();
    dashi.wait_for_text("12");
    dashi
}

fn connected(cx: &mut TestAppContext) -> Dashi {
    connected_on(Machine::new(), cx)
}

/// Opens the menu of Home and takes `choice`.
#[track_caller]
fn choose(dashi: &mut Dashi, choice: &str) {
    dashi.click("More");
    dashi.click(choice);
}

/// The choices the menu of Home shows as made.
#[track_caller]
fn checked_choices(dashi: &mut Dashi) -> Vec<&'static str> {
    dashi.click("More");
    let is_checked = |choice: &&str| dashi.find(choice).checked() == Some(true);
    let checked = CHOICES.into_iter().filter(is_checked).collect();
    dashi.press("escape");
    checked
}

fn dark_machine() -> Machine {
    let machine = Machine::new();
    machine.turn_dark(true);
    machine
}

#[gpui_kit::test]
fn the_app_opens_in_the_theme_of_the_system(cx: &mut TestAppContext) {
    assert!(!Dashi::open(cx).is_dark());
    assert!(Dashi::open_on(dark_machine(), cx).is_dark());
}

#[gpui_kit::test]
fn the_app_follows_the_system_while_it_runs(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);

    dashi.turn_system_dark(true);
    assert!(dashi.is_dark());

    dashi.turn_system_dark(false);
    assert!(!dashi.is_dark());
}

/// A view drawn in advance keeps its colours until it is drawn again: none may be left out.
#[gpui_kit::test]
fn a_change_of_theme_reaches_every_part_of_every_screen(cx: &mut TestAppContext) {
    let mut opened_dark = connected_on(dark_machine(), cx);
    let mut turned_dark = connected(cx);
    let home_in_light = turned_dark.surfaces();

    turned_dark.turn_system_dark(true);

    assert_eq!(turned_dark.surfaces(), opened_dark.surfaces());
    turned_dark.turn_system_dark(false);
    assert_eq!(turned_dark.surfaces(), home_in_light);

    for dashi in [&mut opened_dark, &mut turned_dark] {
        dashi.click("Blog");
        dashi.wait_for_text("Wed 16");
        dashi.wait_for_text("No earlier data");
    }
    turned_dark.turn_system_dark(true);
    assert_eq!(turned_dark.surfaces(), opened_dark.surfaces());
}

#[gpui_kit::test]
fn a_theme_chosen_holds_whatever_the_system_does(cx: &mut TestAppContext) {
    for (choice, is_dark) in [("Light", false), ("Dark", true)] {
        let mut dashi = connected(cx);

        choose(&mut dashi, choice);

        assert_eq!(dashi.is_dark(), is_dark, "{choice}");
        for is_system_dark in [true, false] {
            dashi.turn_system_dark(is_system_dark);
            assert_eq!(dashi.is_dark(), is_dark, "{choice}");
        }
    }
}

#[gpui_kit::test]
fn choosing_the_system_follows_it_again(cx: &mut TestAppContext) {
    let mut dashi = connected_on(dark_machine(), cx);
    choose(&mut dashi, "Light");
    assert!(!dashi.is_dark());

    choose(&mut dashi, "System");

    assert!(dashi.is_dark());
    dashi.turn_system_dark(false);
    assert!(!dashi.is_dark());
}

#[gpui_kit::test]
fn the_menu_tells_the_theme_chosen(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    assert_eq!(checked_choices(&mut dashi), ["System"]);

    for choice in ["Dark", "Light", "System"] {
        choose(&mut dashi, choice);

        assert_eq!(checked_choices(&mut dashi), [choice]);
    }
}

#[gpui_kit::test]
fn a_theme_can_be_chosen_from_the_keyboard(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    dashi.tab_to("More");

    dashi.press("enter");
    for _ in CHOICES {
        dashi.press("down");
    }
    dashi.press("enter");

    assert!(dashi.is_dark());
}

#[gpui_kit::test]
fn the_theme_chosen_is_remembered_with_the_connection(cx: &mut TestAppContext) {
    let mut dashi = connected_on(dark_machine(), cx);
    choose(&mut dashi, "Light");

    let mut dashi = dashi.relaunch();

    assert!(!dashi.is_dark());
    dashi.wait_for_text("Blog");
    assert_eq!(checked_choices(&mut dashi), ["Light"]);
}

#[gpui_kit::test]
fn the_theme_chosen_outlives_the_connection(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    choose(&mut dashi, "Dark");
    dashi.click("More");
    dashi.click("Disconnect");
    dashi.click("Disconnect");
    assert!(dashi.is_dark());

    let mut dashi = dashi.relaunch();
    assert!(dashi.is_dark());
    dashi.connect();
    dashi.wait_for_text("Blog");

    assert!(dashi.relaunch().is_dark());
}

#[gpui_kit::test]
fn preferences_that_cannot_be_read_follow_the_system_and_keep_the_next_choice(
    cx: &mut TestAppContext,
) {
    for content in [
        "",
        "{\"theme\": \"dark\"",
        "{\"theme\": \"purple\"}",
        "{\"theme\": 3}",
    ] {
        let machine = dark_machine();
        fs::write(machine.preferences_file(), content).expect("the folder is writable");

        let mut dashi = connected_on(machine, cx);
        assert!(dashi.is_dark(), "with {content:?}");
        choose(&mut dashi, "Light");

        assert!(!dashi.relaunch().is_dark(), "with {content:?}");
    }
}

#[gpui_kit::test]
fn a_theme_that_cannot_be_read_does_not_lose_the_connection(cx: &mut TestAppContext) {
    let dashi = connected(cx);
    let connection = format!(r#"[{{"server_url": "{}"}}]"#, dashi.umami.url());
    let preferences = format!(r#"{{"connections": {connection}, "theme": "purple"}}"#);
    fs::write(dashi.machine.preferences_file(), preferences).expect("the folder is writable");

    let mut dashi = dashi.relaunch();

    dashi.wait_for_text("Blog");
    choose(&mut dashi, "Dark");
    let mut dashi = dashi.relaunch();
    assert!(dashi.is_dark());
    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn a_connection_that_cannot_be_read_does_not_lose_the_theme(cx: &mut TestAppContext) {
    for connections in ["3", "[{}]", r#"[{"server_url": 3}]"#] {
        let machine = Machine::new();
        let preferences = format!(r#"{{"connections": {connections}, "theme": "dark"}}"#);
        fs::write(machine.preferences_file(), preferences).expect("the folder is writable");

        let mut dashi = connected_on(machine, cx);

        assert!(dashi.is_dark(), "with {connections}");
        let mut dashi = dashi.relaunch();
        assert!(dashi.is_dark(), "with {connections}");
        dashi.wait_for_text("Blog");
    }
}
