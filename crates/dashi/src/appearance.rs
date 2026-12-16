//! Which theme the app has: the one the user chose, else the one of the system.

use gpui_kit::{App, Context, Subscription, Window, WindowAppearance, component::ThemeMode};

use crate::{
    environment::Environment,
    preferences::{Preferences, ThemeChoice},
    theme,
};

/// Gives the frames of the windows to come the theme the user chose. Call it before one opens.
pub fn install(cx: &App) {
    dress_frames(Preferences::theme(cx), cx);
}

/// Gives the app its theme, and keeps it right for as long as the returned subscription lives. Call
/// it while `window` opens, before anything is drawn in another theme.
pub fn follow<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Subscription {
    apply(window, cx);
    cx.observe_window_appearance(window, |_, window, cx| apply(window, cx))
}

/// Takes the theme `choice` from now on, and at the next launches.
pub fn choose(choice: ThemeChoice, window: &Window, cx: &mut App) {
    Preferences::set_theme(choice, cx);
    dress_frames(choice, cx);
    apply(window, cx);
}

fn apply(window: &Window, cx: &mut App) {
    let mode = match Preferences::theme(cx) {
        ThemeChoice::System => Environment::appearance(window, cx).into(),
        ThemeChoice::Light => ThemeMode::Light,
        ThemeChoice::Dark => ThemeMode::Dark,
    };
    theme::set_mode(mode, cx);
}

/// Gives a theme to what the system draws around the windows. gpui can only do so on macOS, where
/// the windows then take it for the one of the system, until they are told of the real one again.
fn dress_frames(choice: ThemeChoice, cx: &App) {
    cx.set_window_appearance(match choice {
        ThemeChoice::System => None,
        ThemeChoice::Light => Some(WindowAppearance::Light),
        ThemeChoice::Dark => Some(WindowAppearance::Dark),
    });
}
