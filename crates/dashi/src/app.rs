//! Starting the app: the same way in `main` and in the tests.

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Entity, Pixels, QuitMode, Size, Task,
    TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

use crate::{
    appearance, components, connections::Connections, environment::Environment,
    preferences::Preferences, refresh, root_view::RootView, screens::website,
    services::runtime_bridge::RuntimeBridge, theme, window_icon::window_icon,
};

/// Identifies the app to the desktop. The desktop entry of the Linux package bears this name.
const APP_ID: &str = "io.github.popoch39.Dashi";
const WINDOW_SIZE: Size<Pixels> = size(px(1200.), px(800.));
const MINIMUM_WINDOW_SIZE: Size<Pixels> = size(px(400.), px(480.));

/// Sets up everything but the window.
///
/// # Errors
///
/// When the network runtime or the thread of the keyring or of the preferences cannot start, or
/// the embedded fonts cannot be read.
pub fn install(environment: Environment, cx: &mut App) -> anyhow::Result<()> {
    gpui_kit::init(cx);
    cx.set_quit_mode(QuitMode::LastWindowClosed);
    cx.set_global(environment);
    components::bind_keys(cx);
    website::bind_keys(cx);
    refresh::bind_keys(cx);
    RuntimeBridge::new()?.install(cx);
    Preferences::install(cx)?;
    appearance::install(cx);
    Connections::install(cx)?;
    theme::install(cx)
}

/// Opens the window of the app. Call [`install`] first.
pub fn open(cx: &mut App) -> Task<gpui_kit::Result<(AnyWindowHandle, Entity<RootView>)>> {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            WINDOW_SIZE,
            cx,
        ))),
        window_min_size: Some(MINIMUM_WINDOW_SIZE),
        titlebar: Some(TitlebarOptions {
            title: Some("Dashi".into()),
            ..TitlebarOptions::default()
        }),
        app_id: Some(APP_ID.into()),
        icon: window_icon(),
        ..WindowOptions::default()
    };
    gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| RootView::new(window, cx))
    })
}
