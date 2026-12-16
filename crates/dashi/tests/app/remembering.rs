//! The Connection kept from one launch to the next.

use std::{env, fs, process::Command, time::Duration};

use gpui_kit::TestAppContext;

use crate::support::{Dashi, Machine, Umami};

const FORM: &str = "Connect to Umami";
const KEY_NOT_KEPT: &str = "Your system keyring isn’t available, so Dashi will ask for your API key \
                            again the next time it opens.";
const KEY_KEPT_UNTIL_CLOSED: &str =
    "Your system keyring isn’t available, so Dashi keeps the key only until you close it.";
const KEY_NO_LONGER_ACCEPTED: &str =
    "The server no longer accepts your API key. Paste a new one to reconnect.";
const NOT_LOADED: &str = "Couldn’t load your websites";
const KEY_NOT_ERASED: &str = "You are disconnected, but Dashi couldn’t erase your API key from the \
                              system keyring. If it is still there, you can remove it yourself.";
const WHERE_TO_CREATE_A_KEY: &str = "Create one in Umami under Settings › API keys.";
const MINUTE: Duration = Duration::from_secs(60);

/// What makes the app ask the Server again.
type Trigger = fn(&mut Dashi);

/// The app on `machine`, connected to an Umami that holds the Website "Blog".
fn connected_on(machine: Machine, cx: &mut TestAppContext) -> Dashi {
    let mut dashi = Dashi::open_on(machine, cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.connect();
    dashi.wait_for_text("Blog");
    dashi
}

fn connected(cx: &mut TestAppContext) -> Dashi {
    connected_on(Machine::new(), cx)
}

/// The same, launched again while that Umami is down.
fn relaunched_while_down(cx: &mut TestAppContext) -> Dashi {
    let dashi = connected(cx);
    dashi.umami.break_down(503);
    // The failure comes once the window is active, as it opens inactive in the tests: before, the
    // app would ask again as soon as it is.
    dashi.umami.slow_down(Duration::from_millis(100));
    let mut dashi = dashi.relaunch();
    dashi.wait_for_text(NOT_LOADED);
    dashi.umami.slow_down(Duration::ZERO);
    dashi
}

/// The Server without its protocol.
fn host(umami: &Umami) -> String {
    let url = umami.url();
    url.strip_prefix("http://").expect("an http URL").to_owned()
}

/// The title of the dialog that asks to confirm.
fn confirmation(dashi: &Dashi) -> String {
    format!("Disconnect from {}?", host(&dashi.umami))
}

/// Another Umami, that holds the Website "Other".
fn other_server() -> Umami {
    let other = Umami::start();
    other.add_website("Other", "other.example");
    other
}

/// Connects to `other` once the Server of `dashi` no longer accepts its key.
#[track_caller]
fn change_server(dashi: &mut Dashi, other: &Umami) {
    dashi.umami.revoke_key();
    dashi.click("Blog");
    dashi.wait_for_text(KEY_NO_LONGER_ACCEPTED);
    dashi.retype_in("Server URL", &other.url());
    dashi.type_in("API key", Umami::API_KEY);
    dashi.click("Connect");
    dashi.wait_for_text("Other");
}

/// What tells that the key for `umami` may still be in the keyring.
fn key_left(umami: &Umami) -> String {
    let former = host(umami);
    format!(
        "Dashi couldn’t erase your API key for {former} from the system keyring. If it is still \
         there, you can remove it yourself."
    )
}

/// Asks to disconnect, up to the confirmation.
fn ask_to_disconnect(dashi: &mut Dashi) {
    dashi.click("More");
    dashi.click("Disconnect");
}

/// Checks that the form shows, with the URL filled in and waiting for the API key.
#[track_caller]
fn assert_asks_for_the_key_only(dashi: &mut Dashi) {
    let url = dashi.umami.url();
    assert!(dashi.shows(FORM));
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));
    // The keyboard is on the API key already.
    dashi.umami.recover();
    dashi.type_text(Umami::API_KEY);
    dashi.press("enter");
    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn the_next_launch_opens_on_the_websites(cx: &mut TestAppContext) {
    let dashi = connected(cx);
    dashi.umami.add_website("Shop", "shop.example");

    let mut dashi = dashi.relaunch();

    assert!(!dashi.shows(FORM));
    dashi.wait_for_text("Shop");
    assert!(!dashi.shows(KEY_NOT_KEPT));
}

#[gpui_kit::test]
fn the_url_is_in_the_preferences_and_the_key_in_the_keyring_only(cx: &mut TestAppContext) {
    let dashi = connected(cx).relaunch();

    let url = dashi.umami.url();
    let preferences: serde_json::Value =
        serde_json::from_str(&dashi.machine.written_files().concat()).expect("one file, in JSON");
    assert_eq!(
        preferences,
        serde_json::json!({"connections": [{"server_url": url}]})
    );
    assert_eq!(
        dashi.machine.keyring.entries(),
        [(url, Umami::API_KEY.to_owned())]
    );
}

#[gpui_kit::test]
fn closing_right_after_connecting_still_saves_the_key(cx: &mut TestAppContext) {
    let machine = Machine::new();
    machine.keyring.slow_down(Duration::from_millis(100));

    let mut dashi = connected_on(machine, cx).relaunch();

    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn a_connection_that_fails_is_not_remembered(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.break_down(500);
    dashi.connect();
    dashi.wait_for_text("The server answered with an error (500). Try again in a moment.");

    let mut dashi = dashi.relaunch();

    assert!(dashi.shows(FORM));
    assert_eq!(dashi.find("Server URL").value(), Some(""));
    assert_eq!(dashi.machine.keyring.entries(), []);
}

#[gpui_kit::test]
fn without_a_keyring_the_app_works_and_says_the_key_will_not_be_remembered(
    cx: &mut TestAppContext,
) {
    let mut dashi = connected_on(Machine::without_keyring(), cx);

    dashi.wait_for_text(KEY_NOT_KEPT);

    dashi.click("Dismiss");
    assert!(!dashi.shows(KEY_NOT_KEPT));
    assert!(dashi.shows("Blog"));
}

#[gpui_kit::test]
fn without_a_keyring_the_next_launch_asks_for_the_key_only(cx: &mut TestAppContext) {
    let mut dashi = connected_on(Machine::without_keyring(), cx).relaunch();

    dashi.wait_for_text(KEY_KEPT_UNTIL_CLOSED);

    assert_asks_for_the_key_only(&mut dashi);
    dashi.wait_for_text(KEY_NOT_KEPT);
}

#[gpui_kit::test]
fn without_a_keyring_the_form_still_says_where_to_create_a_key(cx: &mut TestAppContext) {
    let mut dashi = connected_on(Machine::without_keyring(), cx).relaunch();

    dashi.wait_for_text(KEY_KEPT_UNTIL_CLOSED);

    assert!(dashi.shows(WHERE_TO_CREATE_A_KEY));
}

#[gpui_kit::test]
fn a_key_gone_from_the_keyring_is_asked_for_again(cx: &mut TestAppContext) {
    let mut dashi = connected(cx).relaunch();
    dashi.wait_for_text("Blog");
    dashi.machine.keyring.clear();

    let mut dashi = dashi.relaunch();

    dashi.wait_for_text(FORM);
    assert_asks_for_the_key_only(&mut dashi);
}

#[gpui_kit::test]
fn disconnecting_erases_the_key_and_the_connection(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    let title = confirmation(&dashi);

    ask_to_disconnect(&mut dashi);
    assert!(dashi.has(&title));
    dashi.click("Disconnect");

    assert!(dashi.shows(FORM));
    assert!(!dashi.has(&title));
    assert_eq!(dashi.find("Server URL").value(), Some(""));
    let mut dashi = dashi.relaunch();
    assert!(dashi.shows(FORM));
    assert_eq!(dashi.machine.keyring.entries(), []);
    assert!(
        !dashi
            .machine
            .written_files()
            .concat()
            .contains("server_url")
    );
}

#[gpui_kit::test]
fn disconnecting_can_be_cancelled(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    let title = confirmation(&dashi);

    ask_to_disconnect(&mut dashi);
    dashi.click("Cancel");

    assert!(dashi.shows("Blog"));
    assert!(!dashi.has(&title));
    dashi.relaunch().wait_for_text("Blog");
}

#[gpui_kit::test]
fn the_confirmation_starts_on_cancel_and_enter_takes_it(cx: &mut TestAppContext) {
    for key in ["enter", "space", "escape"] {
        let mut dashi = connected(cx);
        let title = confirmation(&dashi);
        ask_to_disconnect(&mut dashi);
        assert_eq!(dashi.find("Cancel").focused(), Some(true));

        dashi.press(key);

        assert!(!dashi.has(&title), "{key}");
        assert!(dashi.shows("Blog"), "{key}");
    }
}

#[gpui_kit::test]
fn disconnecting_works_from_the_keyboard_and_leaves_it_on_the_form(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    let url = dashi.umami.url();
    let title = confirmation(&dashi);

    dashi.tab_to("More");
    dashi.press("enter");
    // The last of the menu.
    dashi.press("up");
    dashi.press("enter");
    assert!(dashi.has(&title));
    dashi.tab_to("Disconnect");
    dashi.press("enter");

    assert!(dashi.shows(FORM));
    dashi.type_text(&url);
    assert_eq!(dashi.find("Server URL").value(), Some(url.as_str()));
}

#[gpui_kit::test]
fn disconnecting_works_without_a_keyring(cx: &mut TestAppContext) {
    let mut dashi = connected_on(Machine::without_keyring(), cx);
    dashi.wait_for_text(KEY_NOT_KEPT);

    ask_to_disconnect(&mut dashi);
    dashi.click("Disconnect");

    assert!(dashi.shows(FORM));
    let mut dashi = dashi.relaunch();
    assert!(dashi.shows(FORM));
    assert_eq!(dashi.find("Server URL").value(), Some(""));
    assert!(!dashi.shows(KEY_NOT_ERASED));
}

#[gpui_kit::test]
fn a_key_that_cannot_be_erased_is_told(cx: &mut TestAppContext) {
    let mut dashi = connected(cx).relaunch();
    dashi.wait_for_text("Blog");
    dashi.machine.keyring.protect();

    ask_to_disconnect(&mut dashi);
    dashi.click("Disconnect");

    dashi.wait_for_text(KEY_NOT_ERASED);
}

/// The keyring may hold the key of an earlier launch.
#[gpui_kit::test]
fn a_key_that_a_missing_keyring_may_hold_is_told(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    dashi.machine.keyring.remove();

    ask_to_disconnect(&mut dashi);
    dashi.click("Disconnect");
    dashi.wait_for_text(KEY_NOT_ERASED);

    // The same when the app already knew that the keyring was missing.
    let mut dashi = connected_on(Machine::without_keyring(), cx);
    dashi.wait_for_text(KEY_NOT_KEPT);
    ask_to_disconnect(&mut dashi);
    dashi.click("Disconnect");
    dashi.wait_for_text(KEY_NOT_ERASED);
}

#[gpui_kit::test]
fn changing_servers_tells_a_key_that_cannot_be_erased(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    let notice = key_left(&dashi.umami);
    dashi.machine.keyring.refuse_erasing();
    let other = other_server();

    change_server(&mut dashi, &other);

    dashi.wait_for_text(&notice);
    assert!(!dashi.shows(KEY_NOT_KEPT));
    dashi.click("Dismiss");
    assert!(!dashi.shows(&notice));
    assert!(dashi.shows("Other"));
}

#[gpui_kit::test]
fn a_key_left_is_no_trouble_once_back_to_its_server(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    dashi.machine.keyring.refuse_erasing();
    let other = other_server();
    change_server(&mut dashi, &other);
    dashi.wait_for_text(&key_left(&dashi.umami));
    dashi.machine.keyring.accept_erasing();

    other.revoke_key();
    dashi.umami.recover();
    dashi.click("Other");
    dashi.wait_for_text(KEY_NO_LONGER_ACCEPTED);
    let url = dashi.umami.url();
    dashi.retype_in("Server URL", &url);
    dashi.type_in("API key", Umami::API_KEY);
    dashi.click("Connect");

    dashi.wait_for_text("Blog");
    let notice = key_left(&dashi.umami);
    assert!(!dashi.shows(&notice));
}

#[gpui_kit::test]
fn a_key_refused_at_launch_leads_to_the_form(cx: &mut TestAppContext) {
    let dashi = connected(cx);
    dashi.umami.revoke_key();

    let mut dashi = dashi.relaunch();

    dashi.wait_for_text(KEY_NO_LONGER_ACCEPTED);
    assert_asks_for_the_key_only(&mut dashi);
}

#[gpui_kit::test]
fn a_key_refused_during_use_leads_to_the_form(cx: &mut TestAppContext) {
    for machine in [Machine::new(), Machine::without_keyring()] {
        let mut dashi = connected_on(machine, cx);
        dashi.umami.revoke_key();

        dashi.click("Blog");

        dashi.wait_for_text(KEY_NO_LONGER_ACCEPTED);
        assert_asks_for_the_key_only(&mut dashi);
    }
}

#[gpui_kit::test]
fn a_key_the_cards_are_refused_leads_to_the_form_whatever_is_open(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    let title = confirmation(&dashi);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.slow_down(Duration::from_millis(500));
    dashi.connect();
    // Asked for together, in any order. Their answers are then settled, and the figures come after.
    dashi.umami.wait_for_request("/api/websites");
    dashi.umami.wait_for_request("/api/me/teams");
    dashi.umami.revoke_key();
    dashi.wait_for_text("Blog");
    ask_to_disconnect(&mut dashi);
    assert!(dashi.has(&title));

    dashi.wait_for_text(KEY_NO_LONGER_ACCEPTED);

    assert!(!dashi.has(&title));
    dashi.umami.slow_down(Duration::ZERO);
    assert_asks_for_the_key_only(&mut dashi);
}

#[gpui_kit::test]
fn figures_refused_to_a_key_that_still_works_leave_home_in_place(cx: &mut TestAppContext) {
    let mut dashi = Dashi::open(cx);
    dashi.umami.add_website("Blog", "blog.example");
    dashi.umami.refuse_charts();

    dashi.connect();

    dashi.wait_for_text("Figures unavailable");
    assert!(dashi.shows("Blog"));
}

#[gpui_kit::test]
fn connecting_to_another_server_replaces_the_connection(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    let other = other_server();

    change_server(&mut dashi, &other);

    let mut dashi = dashi.relaunch();
    dashi.wait_for_text("Other");
    assert_eq!(
        dashi.machine.keyring.entries(),
        [(other.url(), Umami::API_KEY.to_owned())]
    );
}

#[gpui_kit::test]
fn a_server_down_at_launch_keeps_the_connection(cx: &mut TestAppContext) {
    let mut dashi = relaunched_while_down(cx);
    assert!(dashi.shows("The server answered with an error (503)."));

    dashi.umami.recover();
    dashi.click("Try again");
    dashi.wait_for_text("Blog");
}

#[gpui_kit::test]
fn a_server_down_at_launch_is_asked_again_without_the_user(cx: &mut TestAppContext) {
    let triggers: [(&str, Trigger); 4] = [
        ("after a minute", |dashi| dashi.advance(MINUTE)),
        ("on return", |dashi| {
            dashi.deactivate();
            dashi.activate();
        }),
        ("with F5", |dashi| dashi.press("f5")),
        ("with Ctrl+R", |dashi| dashi.press("secondary-r")),
    ];
    for (name, trigger) in triggers {
        let mut dashi = relaunched_while_down(cx);
        let before = dashi.umami.requested_paths().len();
        dashi.umami.slow_down(Duration::from_millis(200));
        dashi.umami.recover();

        trigger(&mut dashi);

        dashi.umami.wait_for_request_after(before);
        assert!(dashi.shows(NOT_LOADED), "it does not flicker {name}");
        dashi.wait_for_text("Blog");
    }
}

#[gpui_kit::test]
fn a_server_down_at_launch_is_left_alone_while_the_window_is_inactive(cx: &mut TestAppContext) {
    let mut dashi = relaunched_while_down(cx);
    let before = dashi.umami.requested_paths().len();

    dashi.deactivate();
    dashi.advance(10 * MINUTE);
    dashi.linger(Duration::from_millis(50));

    assert_eq!(dashi.umami.requested_paths().len(), before);
}

#[gpui_kit::test]
fn a_server_that_moved_before_the_launch_says_where_to(cx: &mut TestAppContext) {
    let dashi = connected(cx);
    let elsewhere = other_server();
    dashi.umami.redirect_to(elsewhere.url());

    let mut dashi = dashi.relaunch();

    dashi.wait_for_text(NOT_LOADED);
    let reason = format!("The server’s address redirects to {}.", elsewhere.url());
    assert!(dashi.shows(&reason));
    assert_eq!(elsewhere.requested_paths(), Vec::<String>::new());
}

#[gpui_kit::test]
fn the_connection_can_be_changed_when_its_server_is_down(cx: &mut TestAppContext) {
    let mut dashi = relaunched_while_down(cx);

    dashi.click("Change the connection");

    assert!(!dashi.shows(KEY_NO_LONGER_ACCEPTED));
    assert_asks_for_the_key_only(&mut dashi);
}

/// Another Dashi that runs at the same time writes the same file.
#[gpui_kit::test]
fn a_change_keeps_what_another_dashi_changed_meanwhile(cx: &mut TestAppContext) {
    let mut dashi = connected(cx);
    let url = dashi.umami.url();
    dashi.machine.replace_preferences(
        &url,
        &format!(r#"{{"connections": [{{"server_url": "{url}"}}], "theme": "dark"}}"#),
    );

    ask_to_disconnect(&mut dashi);
    dashi.click("Disconnect");

    let mut dashi = dashi.relaunch();
    assert!(dashi.shows(FORM));
    assert!(dashi.is_dark(), "the theme the other one saved");

    dashi.connect();
    dashi.wait_for_text("Blog");
    dashi
        .machine
        .replace_preferences(&url, r#"{"connections": [], "theme": "dark"}"#);
    dashi.click("More");
    dashi.click("Light");

    let mut dashi = dashi.relaunch();
    assert!(!dashi.is_dark());
    assert!(dashi.shows(FORM), "the other one disconnected");
}

#[gpui_kit::test]
fn preferences_that_cannot_be_read_do_not_prevent_launching(cx: &mut TestAppContext) {
    for content in [
        "",
        "{\"connections\": [",
        "[]",
        "{\"connections\": [{\"server_url\": \"no\"}]}",
    ] {
        let machine = Machine::new();
        fs::write(machine.preferences_file(), content).expect("the folder is writable");

        let mut dashi = Dashi::open_on(machine, cx);

        assert!(dashi.shows(FORM), "with {content:?}");
        dashi.umami.add_website("Blog", "blog.example");
        dashi.connect();
        dashi.wait_for_text("Blog");
        dashi.relaunch().wait_for_text("Blog");
    }
}

/// Runs every test of this file in another process, to read all that the app prints.
#[test]
fn the_key_is_never_printed() {
    const INNER: &str = "DASHI_TEST_READS_THE_OUTPUT";
    if env::var_os(INNER).is_some() {
        return;
    }
    let test = env::current_exe().expect("the path of the tests");

    let output = Command::new(test)
        .args(["remembering::", "--nocapture"])
        .env(INNER, "1")
        .output()
        .expect("the tests run");

    let printed = [output.stdout, output.stderr].concat();
    let printed = String::from_utf8_lossy(&printed);
    assert!(printed.contains("Dashi cannot use the system keyring"));
    assert!(!printed.contains(Umami::API_KEY));
}
