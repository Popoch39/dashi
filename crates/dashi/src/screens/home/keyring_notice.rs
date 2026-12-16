//! Tells, without a system keyring, that the API key will have to be given again.

use gpui_kit::{
    App, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Subscription,
    Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label},
    div, px, rgb,
};

use crate::{
    components::{IconButton, reveal},
    connections::Connections,
    theme::{metrics::RADIUS_BUTTON, palette::Palette, typography::Typography as _},
};

const MESSAGE: &str = "Your system keyring isn’t available, so Dashi will ask for your API key \
                       again the next time it opens.";
const CLOSE_SIZE: f32 = 28.;
const ICON_SIZE: f32 = 16.;
/// Above the notice, inside its place, so that nothing is left once it closes.
const GAP: f32 = 12.;

/// Not a cached view, as its height follows its text. It redraws Home only while it comes or goes.
pub struct KeyringNotice {
    connections: Entity<Connections>,
    is_dismissed: bool,
    _keyring_changes: Subscription,
}

impl KeyringNotice {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let connections = Connections::global(cx);
        Self {
            _keyring_changes: cx.observe(&connections, |_, _, cx| cx.notify()),
            connections,
            is_dismissed: false,
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.is_dismissed = true;
        cx.notify();
    }
}

impl Render for KeyringNotice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_shown = !self.is_dismissed && !self.connections.read(cx).is_keyring_available();
        let notice = cx.entity();
        let draw = |(), cx: &mut App| {
            let close = IconButton::new("dismiss", "Dismiss", IconName::Close, CLOSE_SIZE)
                .on_click(move |_, _, cx| notice.update(cx, Self::dismiss));
            div().pt(px(GAP)).child(banner(close, cx))
        };
        div()
            .w_full()
            .children(reveal("notice", is_shown.then_some(()), draw, window, cx))
    }
}

fn banner(close: IconButton, cx: &App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    let color = rgb(palette.warning);
    h_flex()
        .w_full()
        .gap(px(8.))
        .py(px(8.))
        .pl(px(14.))
        .pr(px(8.))
        .rounded(px(RADIUS_BUTTON))
        .bg(rgb(palette.warning_tint))
        .child(
            Icon::new(IconName::TriangleAlert)
                .flex_none()
                .size(px(ICON_SIZE))
                .text_color(color),
        )
        .child(
            Label::new(MESSAGE)
                .flex_1()
                .min_w_0()
                .small_text()
                .text_color(color),
        )
        .child(close)
}
