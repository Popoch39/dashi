//! What went wrong, in a box next to what can fix it.

use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label},
    px, rgb,
};

use crate::theme::{
    metrics::RADIUS_BUTTON, motion::rise_in, palette::Palette, typography::Typography as _,
};

const ICON_SIZE: f32 = 16.;

/// Fills the width it is given, and rises in when it first appears.
#[derive(IntoElement)]
pub struct ErrorMessage {
    message: SharedString,
}

impl ErrorMessage {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl RenderOnce for ErrorMessage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = Palette::of(cx);
        let color = rgb(palette.error);
        let message = h_flex()
            .w_full()
            .items_start()
            .gap(px(8.))
            .py(px(10.))
            .px(px(12.))
            .rounded(px(RADIUS_BUTTON))
            .bg(rgb(palette.error_tint))
            .child(
                Icon::new(IconName::TriangleAlert)
                    .flex_none()
                    .size(px(ICON_SIZE))
                    .text_color(color),
            )
            .child(
                Label::new(self.message)
                    .flex_1()
                    .min_w_0()
                    .small_text()
                    .text_color(color),
            );
        rise_in(message, "error-message")
    }
}
