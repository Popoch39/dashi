//! The header of Home: where the Websites come from, the menu, and what has to be known about the
//! Connection.

use gpui_kit::{
    App, AppContext as _, Entity, FontWeight, IntoElement, ParentElement as _, SharedString,
    Styled as _,
    component::{h_flex, label::Label, v_flex},
    px, rgb,
};

use super::{keyring_notice::KeyringNotice, menu::HomeMenu};
use crate::theme::{palette::Palette, typography::Typography as _};

const TITLE_SIZE: f32 = 32.;
const GAP: f32 = 12.;

pub struct Header {
    menu: Entity<HomeMenu>,
    keyring_notice: Entity<KeyringNotice>,
}

impl Header {
    pub fn new(cx: &mut App) -> Self {
        Self {
            menu: cx.new(|_| HomeMenu),
            keyring_notice: cx.new(KeyringNotice::new),
        }
    }

    /// The header, with `context` over its title.
    pub fn draw(&self, context: SharedString, cx: &App) -> impl IntoElement + use<> {
        v_flex()
            .flex_none()
            .child(
                h_flex()
                    .items_start()
                    .gap(px(GAP))
                    .child(title(context, cx).flex_1().min_w_0())
                    .child(self.menu.clone().cached(HomeMenu::layout())),
            )
            .child(self.keyring_notice.clone())
    }
}

/// The title of Home, under `context`.
pub fn title(context: SharedString, cx: &App) -> gpui_kit::Div {
    v_flex()
        .flex_none()
        .child(
            Label::new(context)
                .truncate()
                .small_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(Palette::of(cx).text_muted)),
        )
        .child(Label::new("Websites").display_text(TITLE_SIZE))
}
