//! The menu of Home, for what concerns the app rather than the Websites.

use gpui_kit::{
    Anchor, App, Context, IntoElement, Render, StyleRefinement, Styled as _, Window,
    assets::IconName,
    component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
    px,
};

use crate::{
    appearance,
    components::{IconButton, ask_to_confirm},
    connections::Connections,
    preferences::{Preferences, ThemeChoice},
};

const SIZE: f32 = 36.;
const THEMES: [(&str, ThemeChoice); 3] = [
    ("System", ThemeChoice::System),
    ("Light", ThemeChoice::Light),
    ("Dark", ThemeChoice::Dark),
];

/// A cached view, since its button animates.
pub struct HomeMenu;

impl HomeMenu {
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().flex_none().size(px(SIZE))
    }
}

impl Render for HomeMenu {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        IconButton::new("menu", "More", IconName::Ellipsis, SIZE).dropdown_menu_with_anchor(
            Anchor::TopRight,
            |menu, _, cx| {
                theme_choices(menu, cx).separator().item(
                    PopupMenuItem::new("Disconnect")
                        .on_click(|_, window, cx| confirm_disconnection(window, cx)),
                )
            },
        )
    }
}

/// Adds the themes to `menu`, with a check on the one chosen.
fn theme_choices(menu: PopupMenu, cx: &App) -> PopupMenu {
    let chosen = Preferences::theme(cx);
    THEMES
        .into_iter()
        .fold(menu.label("Theme"), |menu, (label, choice)| {
            menu.item(
                PopupMenuItem::new(label)
                    .checked(choice == chosen)
                    .on_click(move |_, window, cx| appearance::choose(choice, window, cx)),
            )
        })
}

/// Asks before erasing the API key, which Umami never shows again.
fn confirm_disconnection(window: &mut Window, cx: &mut App) {
    let Some(server) = Preferences::server(cx) else {
        return;
    };
    ask_to_confirm(
        format!("Disconnect from {}?", server.host()),
        "Dashi erases your API key from this computer. Umami can’t show a key again, so you will \
         need that key or a new one to reconnect.",
        "Disconnect",
        |cx| Connections::global(cx).update(cx, Connections::forget),
        window,
        cx,
    );
}
